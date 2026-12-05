//! Passive, read-only system information for the Welcome screen.
//!
//! This module has no hardware access and cannot run diagnostics. A Xous-side
//! adapter may populate fields from supported metadata APIs. Missing data must
//! remain Unknown or Unavailable; it must never be guessed from a board name.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InfoValue<T> {
    Known(T),
    Unknown,
    Unavailable,
}

impl<T> InfoValue<T> {
    pub const fn is_known(&self) -> bool {
        matches!(self, Self::Known(_))
    }

    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> InfoValue<U> {
        match self {
            Self::Known(value) => InfoValue::Known(f(value)),
            Self::Unknown => InfoValue::Unknown,
            Self::Unavailable => InfoValue::Unavailable,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provenance {
    /// Value came from the running device/service and has not been independently verified.
    DeviceReported,
    /// Build-system metadata embedded in the firmware image.
    BuildMetadata,
    /// Cryptographic signature was checked against a separately established trust root.
    IndependentlyVerified,
    /// No supported source is available.
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InfoField<T> {
    pub value: InfoValue<T>,
    pub provenance: Provenance,
}

impl<T> InfoField<T> {
    pub const fn unknown() -> Self {
        Self {
            value: InfoValue::Unknown,
            provenance: Provenance::Unavailable,
        }
    }

    pub const fn unavailable() -> Self {
        Self {
            value: InfoValue::Unavailable,
            provenance: Provenance::Unavailable,
        }
    }

    pub const fn reported(value: T) -> Self {
        Self {
            value: InfoValue::Known(value),
            provenance: Provenance::DeviceReported,
        }
    }

    pub const fn build_metadata(value: T) -> Self {
        Self {
            value: InfoValue::Known(value),
            provenance: Provenance::BuildMetadata,
        }
    }

    pub const fn independently_verified(value: T) -> Self {
        Self {
            value: InfoValue::Known(value),
            provenance: Provenance::IndependentlyVerified,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryInfo<'a> {
    /// Only populate when the source defines what memory region is counted.
    pub total_bytes: InfoField<u32>,
    /// Only populate when the source defines whether this is free, available,
    /// or process-local memory. Do not substitute current process heap size
    /// for system-wide free memory.
    pub available_bytes: InfoField<u32>,
    /// Human-readable description of the exact region/accounting source.
    pub source: InfoField<&'a str>,
}

impl<'a> MemoryInfo<'a> {
    pub const fn unknown() -> Self {
        Self {
            total_bytes: InfoField::unknown(),
            available_bytes: InfoField::unknown(),
            source: InfoField::unknown(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemInfoSnapshot<'a> {
    pub device_name: InfoField<&'static str>,
    pub board_name: InfoField<&'static str>,
    pub board_revision: InfoField<&'static str>,
    pub silicon_revision: InfoField<&'static str>,
    pub processor: InfoField<&'static str>,
    pub xous_version: InfoField<&'static str>,
    pub boot1_version: InfoField<&'static str>,
    pub firmware_build: InfoField<&'static str>,
    pub welcome_version: InfoField<&'static str>,
    pub memory: MemoryInfo<'a>,
    /// A displayed hash is build metadata unless a separate verifier establishes
    /// an independent trust root. Never call this field "attestation" by default.
    pub firmware_hash: InfoField<&'static str>,
    pub signature_status: InfoField<&'static str>,
}

impl<'a> SystemInfoSnapshot<'a> {
    /// Create an empty snapshot. All fields remain Unknown until populated
    /// from a supported device/build metadata source.
    pub const fn empty() -> Self {
        Self {
            device_name: InfoField::unknown(),
            board_name: InfoField::unknown(),
            board_revision: InfoField::unknown(),
            silicon_revision: InfoField::unknown(),
            processor: InfoField::unknown(),
            xous_version: InfoField::unknown(),
            boot1_version: InfoField::unknown(),
            firmware_build: InfoField::unknown(),
            welcome_version: InfoField::unknown(),
            memory: MemoryInfo::unknown(),
            firmware_hash: InfoField::unknown(),
            signature_status: InfoField::unknown(),
        }
    }
    pub fn set_xous_version(&mut self, version: &'a str) {
        self.xous_version = InfoField::build_metadata(version);
    }

    pub fn set_welcome_version(&mut self, version: &'a str) {
        self.welcome_version = InfoField::build_metadata(version);
    }


}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemInfoPage {
    Device,
    Software,
    MemoryAndProvenance,
}

impl SystemInfoPage {
    pub const fn next(self) -> Self {
        match self {
            Self::Device => Self::Software,
            Self::Software => Self::MemoryAndProvenance,
            Self::MemoryAndProvenance => Self::Device,
        }
    }

    pub const fn previous(self) -> Self {
        match self {
            Self::Device => Self::MemoryAndProvenance,
            Self::Software => Self::Device,
            Self::MemoryAndProvenance => Self::Software,
        }
    }
}

/// Format a value for a compact UI without inventing a fallback value.
pub const fn display_state<T>(value: &InfoValue<T>) -> &'static str {
    match value {
        InfoValue::Known(_) => "Known",
        InfoValue::Unknown => "Unknown",
        InfoValue::Unavailable => "Unavailable",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_snapshot_contains_no_guessed_information() {
        let info = SystemInfoSnapshot::empty();
        assert_eq!(info.board_name.value, InfoValue::Unknown);
        assert_eq!(info.silicon_revision.value, InfoValue::Unknown);
        assert_eq!(info.xous_version.value, InfoValue::Unknown);
        assert_eq!(info.memory.total_bytes.value, InfoValue::Unknown);
        assert_eq!(info.firmware_hash.value, InfoValue::Unknown);
        assert_eq!(info.signature_status.value, InfoValue::Unknown);
    }

    #[test]
    fn board_identity_can_be_reported_without_claiming_independent_verification() {
        let field = InfoField::reported("Dabao");
        assert_eq!(field.value, InfoValue::Known("Dabao"));
        assert_eq!(field.provenance, Provenance::DeviceReported);
    }

    #[test]
    fn build_hash_is_not_implicitly_attestation() {
        let hash = InfoField::build_metadata("0123456789abcdef");
        assert_eq!(hash.provenance, Provenance::BuildMetadata);
        assert_ne!(hash.provenance, Provenance::IndependentlyVerified);
    }

    #[test]
    fn unavailable_and_unknown_remain_distinct() {
        assert_eq!(display_state(&InfoValue::<u32>::Unknown), "Unknown");
        assert_eq!(display_state(&InfoValue::<u32>::Unavailable), "Unavailable");
    }

    #[test]
    fn system_information_pages_wrap_in_both_directions() {
        assert_eq!(SystemInfoPage::Device.previous(), SystemInfoPage::MemoryAndProvenance);
        assert_eq!(SystemInfoPage::Device.next(), SystemInfoPage::Software);
        assert_eq!(SystemInfoPage::Software.next(), SystemInfoPage::MemoryAndProvenance);
        assert_eq!(SystemInfoPage::MemoryAndProvenance.next(), SystemInfoPage::Device);
    }

    #[test]
    fn runtime_version_string_can_be_borrowed_and_is_build_metadata() {
        let runtime_version = std::string::String::from("v0.9.0-test");
        let mut info = SystemInfoSnapshot::empty();
        info.set_xous_version(runtime_version.as_str());
        assert_eq!(info.xous_version.value, InfoValue::Known("v0.9.0-test"));
        assert_eq!(info.xous_version.provenance, Provenance::BuildMetadata);
    }

    #[test]
    fn memory_fields_require_explicit_source() {
        let memory = MemoryInfo::unknown();
        assert_eq!(memory.total_bytes.value, InfoValue::Unknown);
        assert_eq!(memory.available_bytes.value, InfoValue::Unknown);
        assert_eq!(memory.source.value, InfoValue::Unknown);
    }
}
