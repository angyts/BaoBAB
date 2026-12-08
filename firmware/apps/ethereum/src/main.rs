//! Boot-only Ethereum application. No signing or peripheral ownership yet.
// Conditional compilation: only include this entry point on Xous, like C #ifdef.
// The other main below is for host builds. The ! return type means never returns.
#[cfg(target_os = "xous")]
fn main() -> ! {
    log_server::init_wait().expect("Ethereum log service unavailable");
    // Runtime filtering suppresses output but may retain code and strings.
    // A Cargo feature plus #[cfg(feature = "debug-logs")] can exclude optional
    // logging at compile time. Never gate security checks on debug settings.
    log::set_max_level(log::LevelFilter::Info);
    log::info!("[BAOBAB-ETHEREUM] started PID {}", xous::process::id());
    let timer = ticktimer::Ticktimer::new().expect("Ethereum ticktimer unavailable");
    loop {
        log::info!("[BAOBAB-ETHEREUM] alive");
        timer.sleep_ms(5000).expect("Ethereum sleep failed");
    }
}

#[cfg(not(target_os = "xous"))]
fn main() {
    println!("BaoBAB Ethereum: host build only");
}
