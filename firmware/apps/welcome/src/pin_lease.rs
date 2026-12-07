//! Pure policy model for the fixed BaoBaB display GPIO lease.
//!
//! This module does not touch IOX hardware. The HAL dispatcher must derive
//! sender_pid from the kernel MessageEnvelope, never from request payload data,
//! and apply this policy to every IOX/BIO path.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Port {
    A,
    B,
    C,
    D,
    E,
    F,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoOperation {
    ConfigurePin { port: Port, pin: u8 },
    SetBank { port: Port, mask: u16 },
    /// Existing GetGpioBank returns the entire bank, not a caller-selected mask.
    GetBank { port: Port },
    ConfigureIrq { port: Port, pin: u8 },
    /// ConfigureBio bitmask uses BIO bits. PB mapping is inconsistent in the
    /// inspected Xous revision, so conservatively treat PB BIO bits 0..15 as
    /// potentially affecting a display control pin while the lease is active.
    ConfigureBioMask { mask: u32 },
    /// ConfigureBio's port/pin form has a different PB mapping helper. PB is
    /// conservatively blocked; PC mapping is direct and checked precisely.
    ConfigureBioPin { port: Port, pin: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaseError {
    NotTrustedHalProcess,
    AlreadyLeased,
    NotLeased,
    WrongOwner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    DenyDisplayOwned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayPinLease {
    hal_pid: u8,
    active: bool,
}

impl DisplayPinLease {
    pub const fn new(hal_pid: u8) -> Self {
        Self { hal_pid, active: false }
    }

    pub const fn is_active(&self) -> bool {
        self.active
    }

    /// Only code executing inside the trusted HAL process may acquire the
    /// internal display lease. sender_pid must come from MessageEnvelope.sender.
    pub fn acquire(&mut self, sender_pid: u8) -> Result<(), LeaseError> {
        if sender_pid != self.hal_pid {
            return Err(LeaseError::NotTrustedHalProcess);
        }
        if self.active {
            return Err(LeaseError::AlreadyLeased);
        }
        self.active = true;
        Ok(())
    }

    pub fn release(&mut self, sender_pid: u8) -> Result<(), LeaseError> {
        if sender_pid != self.hal_pid {
            return Err(LeaseError::WrongOwner);
        }
        if !self.active {
            return Err(LeaseError::NotLeased);
        }
        self.active = false;
        Ok(())
    }

    /// Evaluate a generic IOX/BIO request. The caller identity is intentionally
    /// not accepted here: the HAL dispatcher must first authenticate the
    /// MessageEnvelope sender, then invoke this fixed pin-conflict policy.
    pub fn authorize_generic(&self, operation: IoOperation) -> Decision {
        if !self.active {
            return Decision::Allow;
        }
        if operation_conflicts_with_display(operation) {
            Decision::DenyDisplayOwned
        } else {
            Decision::Allow
        }
    }
}

pub const DISPLAY_PC_MASK: u16 = (1 << 0) | (1 << 2) | (1 << 3);
pub const DISPLAY_PB_MASK: u16 = (1 << 2) | (1 << 3) | (1 << 4);
pub const DISPLAY_BIO_PC_MASK: u32 = (1 << 16) | (1 << 18) | (1 << 19);
const BIO_PB_CONSERVATIVE_MASK: u32 = 0x0000_ffff;

fn operation_conflicts_with_display(operation: IoOperation) -> bool {
    match operation {
        IoOperation::ConfigurePin { port, pin }
        | IoOperation::ConfigureIrq { port, pin } => pin_conflicts(port, pin),

        IoOperation::SetBank { port: Port::B, mask } => mask & DISPLAY_PB_MASK != 0,
        IoOperation::SetBank { port: Port::C, mask } => mask & DISPLAY_PC_MASK != 0,
        IoOperation::SetBank { .. } => false,

        // The current API reads the whole bank, so it cannot safely mask out
        // display pins. Deny full PB/PC reads while display owns any pin there.
        IoOperation::GetBank { port: Port::B | Port::C } => true,
        IoOperation::GetBank { .. } => false,

        IoOperation::ConfigureBioMask { mask } => {
            mask & (DISPLAY_BIO_PC_MASK | BIO_PB_CONSERVATIVE_MASK) != 0
        }
        IoOperation::ConfigureBioPin { port: Port::B, .. } => true,
        IoOperation::ConfigureBioPin { port: Port::C, pin } => {
            pin == 0 || pin == 2 || pin == 3
        }
        IoOperation::ConfigureBioPin { .. } => false,
    }
}

fn pin_conflicts(port: Port, pin: u8) -> bool {
    match port {
        Port::B => pin < 16 && DISPLAY_PB_MASK & (1 << pin) != 0,
        Port::C => pin < 16 && DISPLAY_PC_MASK & (1 << pin) != 0,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lease_can_only_be_acquired_by_the_hal_process() {
        let mut lease = DisplayPinLease::new(7);
        assert_eq!(lease.acquire(8), Err(LeaseError::NotTrustedHalProcess));
        assert!(!lease.is_active());
        assert_eq!(lease.acquire(7), Ok(()));
        assert!(lease.is_active());
    }

    #[test]
    fn lease_rejects_double_acquire_and_wrong_release() {
        let mut lease = DisplayPinLease::new(7);
        lease.acquire(7).unwrap();
        assert_eq!(lease.acquire(7), Err(LeaseError::AlreadyLeased));
        assert_eq!(lease.release(8), Err(LeaseError::WrongOwner));
        assert!(lease.is_active());
        assert_eq!(lease.release(7), Ok(()));
        assert!(!lease.is_active());
    }

    #[test]
    fn generic_io_is_allowed_before_lease() {
        let lease = DisplayPinLease::new(7);
        assert_eq!(
            lease.authorize_generic(IoOperation::ConfigurePin { port: Port::C, pin: 2 }),
            Decision::Allow
        );
        assert_eq!(
            lease.authorize_generic(IoOperation::SetBank { port: Port::B, mask: DISPLAY_PB_MASK }),
            Decision::Allow
        );
    }

    #[test]
    fn configure_and_irq_requests_cannot_touch_display_pins() {
        let mut lease = DisplayPinLease::new(7);
        lease.acquire(7).unwrap();
        for (port, pin) in [
            (Port::C, 0), (Port::C, 2), (Port::C, 3),
            (Port::B, 2), (Port::B, 3), (Port::B, 4),
        ] {
            assert_eq!(
                lease.authorize_generic(IoOperation::ConfigurePin { port, pin }),
                Decision::DenyDisplayOwned
            );
            assert_eq!(
                lease.authorize_generic(IoOperation::ConfigureIrq { port, pin }),
                Decision::DenyDisplayOwned
            );
        }
    }

    #[test]
    fn unrelated_pin_configuration_remains_available() {
        let mut lease = DisplayPinLease::new(7);
        lease.acquire(7).unwrap();
        for (port, pin) in [
            (Port::B, 1), (Port::B, 5), (Port::C, 1), (Port::C, 8), (Port::C, 10),
            (Port::A, 0), (Port::D, 4),
        ] {
            assert_eq!(
                lease.authorize_generic(IoOperation::ConfigurePin { port, pin }),
                Decision::Allow
            );
        }
    }

    #[test]
    fn bank_writes_are_checked_by_mask_intersection() {
        let mut lease = DisplayPinLease::new(7);
        lease.acquire(7).unwrap();
        assert_eq!(
            lease.authorize_generic(IoOperation::SetBank { port: Port::C, mask: 1 << 2 }),
            Decision::DenyDisplayOwned
        );
        assert_eq!(
            lease.authorize_generic(IoOperation::SetBank { port: Port::B, mask: 1 << 4 }),
            Decision::DenyDisplayOwned
        );
        assert_eq!(
            lease.authorize_generic(IoOperation::SetBank { port: Port::C, mask: 1 << 8 }),
            Decision::Allow
        );
        assert_eq!(
            lease.authorize_generic(IoOperation::SetBank { port: Port::B, mask: 1 << 8 }),
            Decision::Allow
        );
    }

    #[test]
    fn whole_bank_reads_are_denied_for_pb_and_pc() {
        let mut lease = DisplayPinLease::new(7);
        lease.acquire(7).unwrap();
        assert_eq!(lease.authorize_generic(IoOperation::GetBank { port: Port::B }), Decision::DenyDisplayOwned);
        assert_eq!(lease.authorize_generic(IoOperation::GetBank { port: Port::C }), Decision::DenyDisplayOwned);
        assert_eq!(lease.authorize_generic(IoOperation::GetBank { port: Port::A }), Decision::Allow);
    }

    #[test]
    fn bio_mask_blocks_display_pc_and_conservatively_all_pb() {
        let mut lease = DisplayPinLease::new(7);
        lease.acquire(7).unwrap();
        assert_eq!(
            lease.authorize_generic(IoOperation::ConfigureBioMask { mask: 1 << 18 }),
            Decision::DenyDisplayOwned
        );
        assert_eq!(
            lease.authorize_generic(IoOperation::ConfigureBioMask { mask: 1 << 3 }),
            Decision::DenyDisplayOwned
        );
        // Audio's PC8/PC10/PC11 are BIO24/26/27 and remain available.
        assert_eq!(
            lease.authorize_generic(IoOperation::ConfigureBioMask {
                mask: (1 << 24) | (1 << 26) | (1 << 27)
            }),
            Decision::Allow
        );
    }

    #[test]
    fn bio_pin_api_uses_conservative_pb_and_precise_pc_rules() {
        let mut lease = DisplayPinLease::new(7);
        lease.acquire(7).unwrap();
        assert_eq!(
            lease.authorize_generic(IoOperation::ConfigureBioPin { port: Port::B, pin: 8 }),
            Decision::DenyDisplayOwned
        );
        assert_eq!(
            lease.authorize_generic(IoOperation::ConfigureBioPin { port: Port::C, pin: 2 }),
            Decision::DenyDisplayOwned
        );
        assert_eq!(
            lease.authorize_generic(IoOperation::ConfigureBioPin { port: Port::C, pin: 10 }),
            Decision::Allow
        );
    }

    #[test]
    fn lease_release_restores_generic_access_policy() {
        let mut lease = DisplayPinLease::new(7);
        lease.acquire(7).unwrap();
        assert_eq!(
            lease.authorize_generic(IoOperation::SetBank { port: Port::C, mask: 1 << 0 }),
            Decision::DenyDisplayOwned
        );
        lease.release(7).unwrap();
        assert_eq!(
            lease.authorize_generic(IoOperation::SetBank { port: Port::C, mask: 1 << 0 }),
            Decision::Allow
        );
    }
}
