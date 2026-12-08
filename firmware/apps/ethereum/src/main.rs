//! USB transport probe only. No signing or peripheral ownership.
#[cfg(target_os = "xous")]
fn main() -> ! {
    log_server::init_wait().expect("Ethereum log service unavailable");
    log::set_max_level(log::LevelFilter::Info);
    log::info!("[BAOBAB-ETHEREUM] started PID {}", xous::process::id());
    let usb = usb_bao1x::UsbHid::new();
    let _ = usb.serial_send(b"BaoBAB Ethereum v0.1.0\r\nReady.\r\n");
    loop {
        let line = usb.serial_wait_ascii(Some('\n'));
        let reply: &[u8] = if line.len() <= 16 && line.trim() == "ping" {
            b"pong\r\n"
        } else {
            b"ERR expected ping\r\n"
        };
        let _ = usb.serial_send(reply);
    }
}

#[cfg(not(target_os = "xous"))]
fn main() {
    println!("BaoBAB Ethereum: host build only");
}
