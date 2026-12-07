#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

use baobab_system_api as api;

// Compile the relocated input implementation without acquiring GPIO ownership.
#[path = "../../../drivers/buttons/matrix.rs"]
mod button_matrix;
mod input_worker;

// Input requests use the discovery protocol version and reserved zero arguments.
// An absent worker must never be reported as a successful physical sample.
fn dispatch_input(
    op: usize,
    version: usize,
    reserved: [usize; 3],
    worker: Option<&input_worker::InputWorker>,
    timer: &ticktimer::Ticktimer,
    sender: xous::MessageSender,
    session: &mut RawSession,
) -> (usize, usize) {
    if version != api::VERSION || reserved != [0; 3] {
        return (api::STATUS_INVALID, 0);
    }
    if sender.pid().is_none() {
        return (api::STATUS_INVALID, 0);
    }
    let now = timer.elapsed_ms();
    if session.expired(now) {
        if let Some(input) = worker { input.end_raw(); }
        session.clear();
    }
    if session.owner.is_some() && !session.owns(sender) {
        return (api::STATUS_INVALID, 0);
    }
    match (op, worker) {
        (api::OP_INPUT_SCAN_RAW, Some(input)) =>
            {
                if session.owns(sender) { session.touch(now); }
                (api::STATUS_OK, input.scan_raw(timer) as usize)
            },
        (api::OP_INPUT_NEXT, Some(input)) if session.owner.is_none() => {
            use baobab_system_core::input_events::InputDelivery;
            // Scalar2(status, value): low byte is event kind, upper bits
            // contain the button mask. Cancellation never carries a mask.
            let value = match input.next(timer) {
                None => api::INPUT_NONE,
                Some(InputDelivery::Cancelled { overflow: true }) => api::INPUT_OVERFLOW,
                Some(InputDelivery::Cancelled { overflow: false }) => api::INPUT_CANCELLED,
                Some(InputDelivery::Button(event)) => {
                    let mask = event.mask as usize;
                    if mask & !0x1ff != 0 || mask.count_ones() != 1 {
                        api::INPUT_CANCELLED
                    } else {
                        let kind = if event.down { api::INPUT_PRESS } else { api::INPUT_RELEASE };
                        kind | (mask << 8)
                    }
                }
            };
            (api::STATUS_OK, value)
        }
        (api::OP_INPUT_RESET, Some(input)) if session.owner.is_none() => {
            input.reset();
            (api::STATUS_OK, 0)
        }
        (api::OP_INPUT_RAW_BEGIN, Some(input)) => {
            if !session.begin(sender) { return (api::STATUS_INVALID, 0); }
            input.begin_raw();
            session.touch(now);
            (api::STATUS_OK, 0)
        }
        (api::OP_INPUT_RAW_END, Some(input)) if session.owns(sender) => {
            input.end_raw();
            session.clear();
            (api::STATUS_OK, 0)
        }
        (api::OP_INPUT_DIAGNOSTIC_COMPLETED, Some(input)) if session.owns(sender) => {
            session.touch(now);
            (api::STATUS_OK, input.diagnostic_completed() as usize)
        }
        _ => (api::STATUS_UNSUPPORTED, 0),
    }
}

// Development-only diagnostic ownership. Identity comes from the Xous
// message envelope, never from scalar arguments.
#[derive(Default)]
struct RawSession {
    owner: Option<xous::PID>,
    last_activity_ms: u64,
}

impl RawSession {
    fn begin(&mut self, sender: xous::MessageSender) -> bool {
        match (self.owner, sender.pid()) {
            (None, Some(pid)) => {
                self.owner = Some(pid);
                true
            }
            _ => false,
        }
    }

    fn owns(&self, sender: xous::MessageSender) -> bool {
        matches!((self.owner, sender.pid()), (Some(owner), Some(pid)) if owner == pid)
    }

    // Inactivity lease; the receive loop must check this even when idle.
    const LEASE_MS: u64 = 5_000;

    fn touch(&mut self, now_ms: u64) {
        self.last_activity_ms = now_ms;
    }

    fn expired(&self, now_ms: u64) -> bool {
        self.owner.is_some()
            && now_ms.saturating_sub(self.last_activity_ms) >= Self::LEASE_MS
    }

    fn clear(&mut self) {
        self.owner = None;
        self.last_activity_ms = 0;
    }
}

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
