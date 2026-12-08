//! Shared scalar IPC protocol constants.

pub const SERVER_NAME: &str = "_BaoBaB System Services_";
pub const VERSION: usize = 1;
pub const OP_DISCOVER: usize = 1;

// Input operations implemented by the resident system service.
// Interesting bitwise operations
// TODO what do they actually define though :sweat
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
pub const CAPABILITIES: usize = CAP_INPUT;
pub const INPUT_NONE: usize = 0;
pub const INPUT_PRESS: usize = 1;
pub const INPUT_RELEASE: usize = 2;
pub const INPUT_CANCELLED: usize = 3;
pub const INPUT_OVERFLOW: usize = 4;
