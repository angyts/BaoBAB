#![no_std]

//! Versioned discovery protocol. No peripheral or signing authority is granted
//! by discovery. Hardware operations remain disabled until ownership migration.
pub const SERVER_NAME: &str = "_BaoBaB System Services_";
pub const VERSION: usize = 1;
pub const OP_DISCOVER: usize = 1;

// Reserved input operations; not dispatched until the ownership cutover.
pub const OP_INPUT_SCAN_RAW: usize = 0x100;
pub const OP_INPUT_NEXT: usize = 0x101;
pub const OP_INPUT_RESET: usize = 0x102;
pub const OP_INPUT_RAW_BEGIN: usize = 0x103;
pub const OP_INPUT_RAW_END: usize = 0x104;
pub const OP_INPUT_DIAGNOSTIC_COMPLETED: usize = 0x105;
pub const CAP_INPUT: usize = 1 << 0;
pub const STATUS_OK: usize = 0;
pub const STATUS_UNSUPPORTED: usize = 1;
pub const STATUS_INVALID: usize = 2;
pub const CAPABILITIES: usize = 0;
pub const INPUT_NONE: usize = 0;
pub const INPUT_PRESS: usize = 1;
pub const INPUT_RELEASE: usize = 2;
pub const INPUT_CANCELLED: usize = 3;
pub const INPUT_OVERFLOW: usize = 4;

pub fn dispatch(op: usize, version: usize, reserved: [usize; 3]) -> (usize, usize) {
    if op != OP_DISCOVER { return (STATUS_UNSUPPORTED, 0); }
    if version != VERSION || reserved != [0; 3] { return (STATUS_INVALID, VERSION); }
    (STATUS_OK, CAPABILITIES)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovery_grants_no_authority() {
        assert_eq!(dispatch(OP_DISCOVER, VERSION, [0; 3]), (STATUS_OK, 0));
        assert_eq!(dispatch(OP_DISCOVER, VERSION + 1, [0; 3]), (STATUS_INVALID, VERSION));
        assert_eq!(dispatch(OP_DISCOVER, VERSION, [1, 0, 0]), (STATUS_INVALID, VERSION));
        assert_eq!(dispatch(99, VERSION, [0; 3]), (STATUS_UNSUPPORTED, 0));
    }
}
