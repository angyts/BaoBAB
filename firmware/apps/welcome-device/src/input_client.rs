//! Welcome-side input IPC transport. Not activated until ownership cutover.
use baobab_system_api as api;
use baobab_system_core::input_events::{InputDelivery, InputEvent};

// TODO, is this a process id given by xous? so this is some kind of pub-sub model, is it one to one?
pub struct InputClient {
    cid: xous::CID,
}

// Compatibility constructor for the eventual Welcome worker replacement.
impl InputClient {
    pub fn start() -> Self {
        Self::connect().expect("bg svc conn fail") // TODO does this save bytes lol
    }

    pub fn connect() -> Option<Self> { // TODO interesting, is this the xous way to connect?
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

    pub fn scan_raw(&self, _timer: &ticktimer::Ticktimer) -> u16 {
        match self.request(api::OP_INPUT_SCAN_RAW) {
            Some(value) if value <= 0x3ff => value as u16,
            _ => 0x200,
        }
    }

    pub fn reset(&self) {
        let _ = self.request(api::OP_INPUT_RESET);
    }

    pub fn diagnostic_completed(&self) -> u16 {
        match self.request(api::OP_INPUT_DIAGNOSTIC_COMPLETED) {
            Some(value) if value <= 0x1ff => value as u16,
            _ => 0,
        }
    }

    pub fn try_raw_only(&self) -> Option<RawInputGuard<'_>> {
        if self.request(api::OP_INPUT_RAW_BEGIN) == Some(0) {
            Some(RawInputGuard { client: self })
        } else {
            None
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

pub struct RawInputGuard<'a> {
    client: &'a InputClient,
}

impl Drop for RawInputGuard<'_> {
    fn drop(&mut self) {
        let _ = self.client.request(api::OP_INPUT_RAW_END);
    }
}
