//! Ethereum IPC and hardware diagnostics. No signing yet.
// Conditional compilation: only include this entry point on Xous, like C #ifdef.
// The other main below is for host builds. The ! return type means never returns.
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
#[path = "../../../drivers/buttons/matrix.rs"]
mod button_matrix;

// The canonical GPIO adapter still uses the historical crate name.
// Alias the shared core, not the Welcome application.
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
extern crate baobab_system_core as baobab_welcome;
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
#[path = "../../../drivers/display/gpio_spi.rs"]
mod gpio_spi;
#[cfg(all(target_os = "xous", feature = "debug-tools"))]
mod screen;

#[cfg(target_os = "xous")]
fn main() -> ! {
    log_server::init_wait().expect("Ethereum log service unavailable");
    // Runtime filtering suppresses output but may retain code and strings.
    // A Cargo feature plus #[cfg(feature = "debug-logs")] can exclude optional
    // logging at compile time. Owner requested debug-only ping and logging;
    // see ROAD_TO_HACKATHON.md for coordinated client/server build changes.
    // Never gate security checks on debug settings.
    #[cfg(feature = "debug-tools")]
    log::set_max_level(log::LevelFilter::Info);
    #[cfg(not(feature = "debug-tools"))]
    log::set_max_level(log::LevelFilter::Warn);
    #[cfg(feature = "debug-tools")]
    log::info!("[BAOBAB-ETHEREUM] started PID {}", xous::process::id());
    // Register a named IPC endpoint; the console discovers it through Xous Names.
    let names = xous_names::XousNames::new().expect("Names unavailable");
    let sid = names.register_name("_BaoBAB Ethereum_", None).expect("Register Ethereum");
    #[cfg(feature = "debug-tools")]
    log::info!("[BAOBAB-ETHEREUM] IPC ready");
    #[cfg(feature = "debug-tools")]
    let mut matrix: Option<button_matrix::ButtonMatrix> = None;
    #[cfg(feature = "debug-tools")]
    let timer = ticktimer::Ticktimer::new().expect("Ticktimer unavailable");
    #[cfg(feature = "debug-tools")]
    let mut display = None;
    loop {
        let msg = xous::receive_message(sid).expect("Ethereum IPC receive");
        // IPC is inter-process communication: the kernel delivers an envelope
        // with a sender token and message body. Scalar messages carry an opcode
        // and four machine-word arguments (32 bits each on this target).
        // Memory messages carry mapped buffers with different ownership rules.
        // A blocking caller waits for a reply; nonblocking scalar callers do not.
        // Only blocking scalar requests are allowed; never reply to a nonblocking message.
        if let xous::Message::BlockingScalar(scalar) = &msg.body {
            // console-ping.py patches the separate upstream console: it parses
            // "eth ping", sends opcode 0 with four zero arguments, and prints
            // "pong" when the numeric reply is 1. This process never sees text.
            // A scalar is a single numeric value, not a string or buffer.
            #[cfg(feature = "debug-tools")]
            let reply = if scalar.id == 0 && scalar.arg1 == 0 && scalar.arg2 == 0
                && scalar.arg3 == 0 && scalar.arg4 == 0 { 1 }
            else if scalar.id == 1 && scalar.arg1 == 0 && scalar.arg2 == 0
                && scalar.arg3 == 0 && scalar.arg4 == 0 {
                // Explicit diagnostic only: initialize once, no boot-time scan.
                let raw = matrix.get_or_insert_with(button_matrix::ButtonMatrix::new).scan_raw(&timer);
                0x1000 | raw as usize
            } else if scalar.id == 2 && scalar.arg1 == 0 && scalar.arg2 == 0
                && scalar.arg3 == 0 && scalar.arg4 == 0 {
                if screen::show(&mut display) { 2 } else { 0 }
            } else { 0 };
            #[cfg(not(feature = "debug-tools"))]
            let reply = 0;
            // sender identifies the pending call; return_scalar wakes its caller.
            // let _ deliberately discards the Result; improve error handling later.
            let _ = xous::return_scalar(msg.sender, reply);
        }
    }
}

#[cfg(not(target_os = "xous"))]
fn main() {
    println!("BaoBAB Ethereum: host build only");
}
