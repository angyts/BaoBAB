//! Minimal direct client for the pinned Xous USB serial IPC.
use rkyv::{Archive, Deserialize, Serialize};
use xous_ipc::Buffer;

const USB_SERVER_NAME: &str = "_Xous USB device driver_";
const SERIAL_HOOK_ASCII: u32 = 512;
const SERIAL_SEND_DATA: u32 = 519;

#[derive(Debug, Archive, Serialize, Deserialize)]
struct UsbSerialAscii {
    s: String,
    delimiter: Option<char>,
}

#[derive(Debug, Archive, Serialize, Deserialize)]
struct UsbSerialBinary {
    d: Vec<u8>,
}

fn send_serial(conn: xous::CID, bytes: &[u8]) {
    let request = UsbSerialBinary { d: bytes.to_vec() };
    let buffer = Buffer::into_buf(request).expect("USB serial send buffer");
    // The Xous USB service accepts this as a one-way message, as in its
    // upstream usb-bao1x::UsbHid::serial_send implementation.
    let _ = buffer.send(conn, SERIAL_SEND_DATA);
}

fn wait_line(conn: xous::CID) -> String {
    let request = UsbSerialAscii { s: String::new(), delimiter: Some('\n') };
    let mut buffer = Buffer::into_buf(request).expect("USB serial receive buffer");
    buffer.lend_mut(conn, SERIAL_HOOK_ASCII).expect("USB serial receive IPC");
    buffer.to_original::<UsbSerialAscii, _>().expect("USB serial receive response").s
}

#[cfg(target_os = "xous")]
fn main() -> ! {
    log_server::init_wait().expect("Ethereum log service unavailable");
    log::set_max_level(log::LevelFilter::Info);
    log::info!("[BAOBAB-ETHEREUM] starting PID {}", xous::process::id());

    let names = xous_names::XousNames::new().expect("Xous names service unavailable");
    let conn = names.request_connection_blocking(USB_SERVER_NAME)
        .expect("USB device service unavailable");
    send_serial(conn, b"BaoBAB Ethereum v0.1.0\r\nReady.\r\n");

    loop {
        let line = wait_line(conn);
        if line.len() <= 16 && line.trim() == "ping" {
            send_serial(conn, b"pong\r\n");
        } else {
            send_serial(conn, b"ERR expected ping\r\n");
        }
    }
}

#[cfg(not(target_os = "xous"))]
fn main() {
    println!("BaoBAB Ethereum: host build only");
}
