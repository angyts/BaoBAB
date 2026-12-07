#![no_std]

//! Versioned discovery protocol. No peripheral or signing authority is granted
//! by discovery. Input capability describes the resident service interface.
mod protocol;
pub use protocol::*;

pub fn dispatch(op: usize, version: usize, reserved: [usize; 3]) -> (usize, usize) {
    if op != OP_DISCOVER { return (STATUS_UNSUPPORTED, 0); }
    if version != VERSION || reserved != [0; 3] { return (STATUS_INVALID, VERSION); }
    (STATUS_OK, CAPABILITIES)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovery_reports_input_capability() {
        assert_eq!(dispatch(OP_DISCOVER, VERSION, [0; 3]), (STATUS_OK, CAP_INPUT));
        assert_eq!(dispatch(OP_DISCOVER, VERSION + 1, [0; 3]), (STATUS_INVALID, VERSION));
        assert_eq!(dispatch(OP_DISCOVER, VERSION, [1, 0, 0]), (STATUS_INVALID, VERSION));
        assert_eq!(dispatch(99, VERSION, [0; 3]), (STATUS_UNSUPPORTED, 0));
    }
}
