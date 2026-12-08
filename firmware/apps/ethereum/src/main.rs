//! Boot-only Ethereum application. No signing or peripheral ownership yet.
#[cfg(target_os = "xous")] // TODO what is this for?
fn main() -> ! {
    log_server::init_wait().expect("Ethereum log service unavailable");
    log::set_max_level(log::LevelFilter::Info); // TODO lets add a global debug command? if i set it to false, would these lines not compile? and save space? is this how rust works?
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
