//! Welcome-side input IPC transport. Not activated until ownership cutover.
use baobab_system_api as api;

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
