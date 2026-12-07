#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

use baobab_system_api as api;

// Compile the relocated input implementation without acquiring GPIO ownership.
#[path = "../../../drivers/buttons/matrix.rs"]
mod button_matrix;
mod input_worker;

fn main() -> ! {
    log_server::init_wait().expect("log service unavailable");
    let names = xous_names::XousNames::new().expect("names unavailable");
    let sid = names.register_name(api::SERVER_NAME, None).expect("system endpoint unavailable");
    log::info!("[BAOBAB-SYSTEM] discovery ready; no peripheral ownership");
    loop {
        match xous::receive_message(sid) {
            Ok(message) => {
                if let Some(scalar) = message.body.scalar_message() {
                    let (status, value) = api::dispatch(message.body.id(), scalar.arg1, [scalar.arg2, scalar.arg3, scalar.arg4]);
                    if let Err(error) = xous::return_scalar2(message.sender, status, value) {
                        log::warn!("[BAOBAB-SYSTEM] reply failed: {:?}", error);
                    }
                }
            }
            Err(error) => {
                log::error!("[BAOBAB-SYSTEM] receive failed: {:?}", error);
                xous::yield_slice();
            }
        }
    }
}
