//! Ethereum IPC probe. No signing or peripheral ownership yet.
// Conditional compilation: only include this entry point on Xous, like C #ifdef.
// The other main below is for host builds. The ! return type means never returns.
#[cfg(target_os = "xous")]
fn main() -> ! {
    log_server::init_wait().expect("Ethereum log service unavailable");
    // Runtime filtering suppresses output but may retain code and strings.
    // A Cargo feature plus #[cfg(feature = "debug-logs")] can exclude optional --> YES we should totally do this right now. and add all these like ping-pong features as debug features. so its easier at the end
    // logging at compile time. Never gate security checks on debug settings.
    log::set_max_level(log::LevelFilter::Info);
    log::info!("[BAOBAB-ETHEREUM] started PID {}", xous::process::id());
    // Register a named IPC endpoint; the console discovers it through Xous Names.
    let names = xous_names::XousNames::new().expect("Names unavailable");
    let sid = names.register_name("_BaoBAB Ethereum_", None).expect("Register Ethereum");
    log::info!("[BAOBAB-ETHEREUM] IPC ready");
    loop {
        let msg = xous::receive_message(sid).expect("Ethereum IPC receive"); // TODO what is the format of these messages? and how do these IPC work?
        // Only blocking scalar requests are allowed; never reply to a nonblocking message.
        if let xous::Message::BlockingScalar(scalar) = &msg.body { // TODO wierd, where is the ping pong running from if its not here?
            let reply = if scalar.id == 0 && scalar.arg1 == 0 && scalar.arg2 == 0 // TODO what is a scalar??
                && scalar.arg3 == 0 && scalar.arg4 == 0 { 1 } else { 0 };
            let _ = xous::return_scalar(msg.sender, reply);
        }
    }
}

#[cfg(not(target_os = "xous"))]
fn main() {
    println!("BaoBAB Ethereum: host build only");
}
