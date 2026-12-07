//! Welcome-side input IPC transport. Not activated until ownership cutover.
use baobab_system_api as api;
use baobab_system_core::input_events::{InputDelivery, InputEvent};

pub struct InputClient {
    cid: xous::CID,
}

impl InputClient {
    pub fn connect() -> Option<Self> {
        let names = xous_names::XousNames::new().ok()?;
        let cid = names.request_connection_blocking(api::SERVER_NAME).ok()?;
        let client = Self { cid };
        let capabilities = client.request(api::OP_DISCOVER)?;
        if capabilities & api::CAP_INPUT == 0 {
            return None;
        }
        Some(client)
    }

    pub fn next(&self, _timer: &ticktimer::Ticktimer) -> Option<InputDelivery> {
        let cancelled = Some(InputDelivery::Cancelled { overflow: false });
        let Some(value) = self.request(api::OP_INPUT_NEXT) else { return cancelled; };
        let kind = value & 0xff;
        let mask = value >> 8;
        match (kind, mask) {
            (api::INPUT_NONE, 0) => None,
            (api::INPUT_CANCELLED, 0) => cancelled,
            (api::INPUT_OVERFLOW, 0) => Some(InputDelivery::Cancelled { overflow: true }),
            (api::INPUT_PRESS | api::INPUT_RELEASE, mask)
                if mask & !0x1ff == 0 && mask.count_ones() == 1 =>
            {
                Some(InputDelivery::Button(InputEvent {
                    mask: mask as u16,
                    down: kind == api::INPUT_PRESS,
                }))
            }
            _ => cancelled,
        }
    }

    fn request(&self, op: usize) -> Option<usize> {
        match xous::try_send_message(
            self.cid,
            xous::Message::new_blocking_scalar(op, api::VERSION, 0, 0, 0),
        ) {
            Ok(xous::Result::Scalar2(status, value)) if status == api::STATUS_OK => Some(value),
            _ => None,
        }
    }
}
