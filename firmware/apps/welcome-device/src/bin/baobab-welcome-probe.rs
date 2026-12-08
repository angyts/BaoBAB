//! Diagnostic-only third process; no peripheral ownership or Welcome IPC.
fn main() -> ! {
    log_server::init_wait().expect("probe log service unavailable");
    log::set_max_level(log::LevelFilter::Info);
    log::info!("[BAOBAB-PROBE] started PID {}", xous::process::id());
    let timer = ticktimer::Ticktimer::new().expect("probe ticktimer unavailable");
    loop {
        log::info!("[BAOBAB-PROBE] alive");
        timer.sleep_ms(5000).expect("probe sleep failed");
    }
}
