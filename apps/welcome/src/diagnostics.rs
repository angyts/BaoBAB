//! Structured, bounded diagnostic result model for BaoBaB Welcome.
//!
//! This module deliberately contains no hardware access. A trusted device-side
//! adapter runs each test and records only evidence it actually obtained.
//! Host/companion messages must never be accepted as a source of PASS results.

pub const MAX_TEST_RECORDS: usize = 56;
pub const REPORT_SCHEMA_VERSION: u16 = 1;
pub const TEST_INVENTORY: [TestId; 53] = [
            TestId::CpuArithmetic, TestId::SchedulerIpc, TestId::SramScratch,
            TestId::RramReadOnly, TestId::TrngAvailability, TestId::TrngHealthStatus,
            TestId::CryptoHashKat, TestId::CryptoHmacKat, TestId::CryptoAesKat,
            TestId::CryptoPublicKeyKat, TestId::BioCore0, TestId::BioCore1,
            TestId::BioCore2, TestId::BioCore3, TestId::BioFifo0, TestId::BioFifo1,
            TestId::BioFifo2, TestId::BioFifo3, TestId::PeripheralUdma, TestId::BioBdma,
            TestId::SecurityStatusReadOnly, TestId::FirmwareIdentity, TestId::Buttons,
            TestId::Haptic, TestId::Epaper, TestId::MotionSensor, TestId::Audio,
            TestId::UsbRoundTrip, TestId::Rtc, TestId::CpuControlFlow,
            TestId::SramWalkingBits, TestId::BioResourceRelease, TestId::EpaperRamReadback,
            TestId::IoxLeaseEnforcement, TestId::I2cBusHealth, TestId::UartLoopback,
            TestId::UartConsoleStatus, TestId::DisplayBusySignal, TestId::DisplayControllerRam,
            TestId::UsbPermissionRevocation, TestId::I2cDevicePresence,
            TestId::TrngBoundedOutput, TestId::CryptoSha256Kat, TestId::CryptoHmacSha256Kat,
            TestId::CryptoEd25519Kat, TestId::CryptoModularArithmeticKat,
            TestId::SceDma, TestId::SoftwareSha256, TestId::SoftwareHmac, TestId::SoftwareAes, TestId::SoftwareKeccak, TestId::SoftwareSecp256k1, TestId::ClientAudio,
        ];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TestId {
    CpuArithmetic = 0,
    SchedulerIpc = 1,
    SramScratch = 2,
    RramReadOnly = 3,
    TrngAvailability = 4,
    TrngHealthStatus = 5,
    CryptoHashKat = 6,
    CryptoHmacKat = 7,
    CryptoAesKat = 8,
    CryptoPublicKeyKat = 9,
    BioCore0 = 10,
    BioCore1 = 11,
    BioCore2 = 12,
    BioCore3 = 13,
    BioFifo0 = 14,
    BioFifo1 = 15,
    BioFifo2 = 16,
    BioFifo3 = 17,
    PeripheralUdma = 18,
    BioBdma = 19,
    SecurityStatusReadOnly = 20,
    FirmwareIdentity = 21,
    Buttons = 22,
    Haptic = 23,
    Epaper = 24,
    MotionSensor = 25,
    Audio = 26,
    UsbRoundTrip = 27,
    Rtc = 28,
    CpuControlFlow = 29,
    SramWalkingBits = 30,
    BioResourceRelease = 31,
    EpaperRamReadback = 32,
    IoxLeaseEnforcement = 33,
    I2cBusHealth = 34,
    UartLoopback = 35,
    UartConsoleStatus = 36,
    DisplayBusySignal = 37,
    DisplayControllerRam = 38,
    UsbPermissionRevocation = 39,
    I2cDevicePresence = 40,
    TrngBoundedOutput = 41,
    CryptoSha256Kat = 42,
    CryptoHmacSha256Kat = 43,
    // CryptoAesKat is already represented by ID 8 above.
    CryptoEd25519Kat = 45,
    CryptoModularArithmeticKat = 46,
    SceDma = 47,
    SoftwareSha256 = 48,
    SoftwareHmac = 49,
    SoftwareAes = 50,
    SoftwareKeccak = 51,
    SoftwareSecp256k1 = 52,
    /// Browser-hosted audio confirmed by the user; not native speaker qualification.
    ClientAudio = 53,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TestStatus {
    NotRun = 0,
    Pending = 1,
    Pass = 2,
    Fail = 3,
    Skipped = 4,
    Unavailable = 5,
    Inconclusive = 6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EvidenceKind {
    None = 0,
    SoftwareReported = 1,
    HardwareReadback = 2,
    HardwareMeasured = 3,
    HumanConfirmed = 4,
    BuildArtifact = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TestRecord {
    pub id: TestId,
    pub status: TestStatus,
    pub evidence: EvidenceKind,
    pub test_version: u16,
    pub duration_ms: u32,
    /// Stable, non-secret error identifier. Never store raw keys, entropy,
    /// memory contents, register dumps or unrestricted peripheral output.
    pub error_code: u16,
    pub attempts: u8,
}

impl TestRecord {
    pub const fn new(id: TestId) -> Self {
        Self {
            id,
            status: TestStatus::NotRun,
            evidence: EvidenceKind::None,
            test_version: if matches!(id, TestId::CpuArithmetic | TestId::CpuControlFlow | TestId::SramScratch | TestId::SramWalkingBits | TestId::BioResourceRelease | TestId::Rtc) { 2 } else { 1 },
            duration_ms: 0,
            error_code: 0,
            attempts: 0,
        }
    }

    pub const fn is_terminal(&self) -> bool {
        !matches!(self.status, TestStatus::Pending | TestStatus::NotRun)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportError {
    Full,
    UnknownTest,
    InvalidTransition,
    MissingEvidence,
    InvalidPassEvidence,
}

/// Fixed-capacity report suitable for no_std firmware. No heap allocation.
pub struct DiagnosticReport {
    records: [Option<TestRecord>; MAX_TEST_RECORDS],
    len: usize,
    pub schema_version: u16,
    pub started_at_ms: u64,
    pub finished_at_ms: Option<u64>,
    pub firmware_hash: [u8; 32],
    pub firmware_hash_present: bool,
    /// Encoded by the trusted adapter from the documented silicon identity.
    /// Zero means unknown; do not guess a stepping.
    pub silicon_stepping: u8,
}

impl DiagnosticReport {
    pub const fn new(started_at_ms: u64) -> Self {
        Self {
            records: [None; MAX_TEST_RECORDS],
            len: 0,
            schema_version: REPORT_SCHEMA_VERSION,
            started_at_ms,
            finished_at_ms: None,
            firmware_hash: [0; 32],
            firmware_hash_present: false,
            silicon_stepping: 0,
        }
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn remaining_capacity(&self) -> usize {
        MAX_TEST_RECORDS - self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn records(&self) -> impl Iterator<Item = &TestRecord> {
        self.records[..self.len].iter().filter_map(Option::as_ref)
    }

    pub fn get(&self, id: TestId) -> Option<&TestRecord> {
        self.records().find(|record| record.id == id)
    }

    /// Populate the complete inventory without implying that any test ran.
    pub fn with_inventory(started_at_ms: u64) -> Self {
        let mut report = Self::new(started_at_ms);
        for id in TEST_INVENTORY {
            report.records[report.len] = Some(TestRecord::new(id));
            report.len += 1;
        }
        report
    }

    /// Begin a first attempt or rerun an existing terminal result.
    pub fn start_attempt(&mut self, id: TestId) -> Result<(), ReportError> {
        if self.get(id).is_none() { return self.begin(id); }
        if self.get(id).map(|r| r.status) == Some(TestStatus::NotRun) {
            let record = self.records[..self.len].iter_mut().flatten().find(|r| r.id == id).ok_or(ReportError::UnknownTest)?;
            record.status = TestStatus::Pending;
            return Ok(());
        }
        self.rerun(id)
    }

    /// Register a test before executing it. Re-registering an existing test
    /// is rejected; a rerun should explicitly replace its record.
    pub fn begin(&mut self, id: TestId) -> Result<(), ReportError> {
        if self.get(id).is_some() {
            return Err(ReportError::InvalidTransition);
        }
        if self.len == MAX_TEST_RECORDS {
            return Err(ReportError::Full);
        }
        self.records[self.len] = Some(TestRecord {
            status: TestStatus::Pending,
            ..TestRecord::new(id)
        });
        self.len += 1;
        Ok(())
    }

    /// Explicitly rerun a completed test while retaining its attempt count.
    /// Reruns are device-local; a companion cannot request or fabricate PASS.
    pub fn rerun(&mut self, id: TestId) -> Result<(), ReportError> {
        let index = self.records[..self.len]
            .iter()
            .position(|record| record.map(|r| r.id == id).unwrap_or(false))
            .ok_or(ReportError::UnknownTest)?;
        let record = self.records[index].as_mut().ok_or(ReportError::UnknownTest)?;
        if !record.is_terminal() {
            return Err(ReportError::InvalidTransition);
        }
        record.status = TestStatus::Pending;
        record.evidence = EvidenceKind::None;
        record.duration_ms = 0;
        record.error_code = 0;
        Ok(())
    }

    /// Record an outcome from the trusted local adapter. PASS requires
    /// non-empty evidence. Human confirmation can only establish a human-
    /// observable property, not an electrical measurement or silicon claim.
    pub fn finish(
        &mut self,
        id: TestId,
        status: TestStatus,
        evidence: EvidenceKind,
        duration_ms: u32,
        error_code: u16,
    ) -> Result<(), ReportError> {
        if matches!(status, TestStatus::Pending | TestStatus::NotRun) {
            return Err(ReportError::InvalidTransition);
        }
        let index = self.records[..self.len]
            .iter()
            .position(|record| record.map(|r| r.id == id).unwrap_or(false))
            .ok_or(ReportError::UnknownTest)?;
        let record = self.records[index].as_mut().ok_or(ReportError::UnknownTest)?;
        if record.status != TestStatus::Pending {
            return Err(ReportError::InvalidTransition);
        }
        if status == TestStatus::Pass && evidence == EvidenceKind::None {
            return Err(ReportError::MissingEvidence);
        }
        if status == TestStatus::Pass
            && matches!(id, TestId::Haptic | TestId::Epaper | TestId::Audio)
            && evidence != EvidenceKind::HumanConfirmed
            && evidence != EvidenceKind::HardwareMeasured
        {
            return Err(ReportError::InvalidPassEvidence);
        }
        record.status = status;
        record.evidence = evidence;
        record.duration_ms = duration_ms;
        record.error_code = error_code;
        record.attempts = record.attempts.saturating_add(1);
        Ok(())
    }

    /// Encode allowlisted result fields only. No raw memory, entropy or keys.
    /// Header: magic, schema LE, count. Each record is 12 bytes.
    /// Caller must enforce device consent before exporting this buffer.
    pub fn encode_results(&self, out: &mut [u8]) -> Option<usize> {
        let size = 7 + self.len * 12;
        if out.len() < size { return None; }
        out[..4].copy_from_slice(b"BBRP");
        out[4..6].copy_from_slice(&self.schema_version.to_le_bytes());
        out[6] = self.len as u8;
        for (i, r) in self.records().enumerate() {
            let offset = 7 + i * 12;
            let b = &mut out[offset..offset+12];
            b[0] = r.id as u8;
            b[1] = r.status as u8;
            b[2] = r.evidence as u8;
            b[3] = r.attempts;
            b[4..6].copy_from_slice(&r.test_version.to_le_bytes());
            b[6..10].copy_from_slice(&r.duration_ms.to_le_bytes());
            b[10..12].copy_from_slice(&r.error_code.to_le_bytes());
        }
        Some(size)
    }

    /// Store a firmware artifact digest only when it was computed by a
    /// trusted adapter over a known artifact. This is not device attestation.
    pub fn set_firmware_hash(&mut self, hash: [u8; 32]) {
        self.firmware_hash = hash;
        self.firmware_hash_present = true;
    }

    pub fn set_silicon_stepping(&mut self, stepping: u8) {
        self.silicon_stepping = stepping;
    }

    pub fn finish_report(&mut self, finished_at_ms: u64) {
        self.finished_at_ms = Some(core::cmp::max(finished_at_ms, self.started_at_ms));
    }

    pub fn counts(&self) -> StatusCounts {
        let mut counts = StatusCounts::default();
        for record in self.records() {
            match record.status {
                TestStatus::NotRun => counts.not_run += 1,
                TestStatus::Pending => counts.pending += 1,
                TestStatus::Pass => counts.pass += 1,
                TestStatus::Fail => counts.fail += 1,
                TestStatus::Skipped => counts.skipped += 1,
                TestStatus::Unavailable => counts.unavailable += 1,
                TestStatus::Inconclusive => counts.inconclusive += 1,
            }
        }
        counts
    }

    /// A report is complete only when every registered test has a terminal
    /// result and finish_report() has recorded its end time.
    pub fn is_complete(&self) -> bool {
        self.finished_at_ms.is_some() && self.records().all(TestRecord::is_terminal)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusCounts {
    pub not_run: u8,
    pub pending: u8,
    pub pass: u8,
    pub fail: u8,
    pub skipped: u8,
    pub unavailable: u8,
    pub inconclusive: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_report_starts_empty_and_unfinished() {
        let report = DiagnosticReport::new(123);
        assert!(report.is_empty());
        assert!(!report.is_complete());
        assert_eq!(report.schema_version, 1);
        assert_eq!(report.started_at_ms, 123);
    }

    #[test]
    fn inventory_preserves_unattempted_tests_and_reruns() {
        let mut report = DiagnosticReport::with_inventory(0);
        assert_eq!(report.counts().not_run, 53);
        report.start_attempt(TestId::Haptic).unwrap();
        report.finish(TestId::Haptic, TestStatus::Inconclusive, EvidenceKind::HardwareReadback, 100, 0).unwrap();
        assert_eq!(report.counts().not_run, TEST_INVENTORY.len() as u8 - 1);
        report.start_attempt(TestId::Haptic).unwrap();
        report.finish(TestId::Haptic, TestStatus::Pass, EvidenceKind::HumanConfirmed, 100, 0).unwrap();
        assert_eq!(report.get(TestId::Haptic).unwrap().attempts, 2);
    }

    #[test]
    fn report_encoding_is_bounded_and_explicit() {
        let report = DiagnosticReport::with_inventory(0);
        let mut short = [0xa5; 8];
        assert_eq!(report.encode_results(&mut short), None);
        assert_eq!(short, [0xa5; 8]);
        let mut buf = [0u8; 7 + MAX_TEST_RECORDS * 12];
        assert_eq!(report.encode_results(&mut buf), Some(7 + 53 * 12));
        assert_eq!(&buf[..7], b"BBRP\x01\x00\x35");
        assert_eq!(buf[8], TestStatus::NotRun as u8);
    }

    #[test]
    fn pass_requires_evidence() {
        let mut report = DiagnosticReport::new(0);
        report.begin(TestId::CpuArithmetic).unwrap();
        assert_eq!(
            report.finish(TestId::CpuArithmetic, TestStatus::Pass, EvidenceKind::None, 1, 0),
            Err(ReportError::MissingEvidence)
        );
    }

    #[test]
    fn physical_outputs_require_human_or_measured_evidence() {
        let mut report = DiagnosticReport::new(0);
        report.begin(TestId::Epaper).unwrap();
        assert_eq!(
            report.finish(TestId::Epaper, TestStatus::Pass, EvidenceKind::SoftwareReported, 100, 0),
            Err(ReportError::InvalidPassEvidence)
        );
        report.finish(TestId::Epaper, TestStatus::Pass, EvidenceKind::HumanConfirmed, 100, 0).unwrap();
    }

    #[test]
    fn failures_and_unavailable_tests_are_terminal_and_counted() {
        let mut report = DiagnosticReport::new(0);
        report.begin(TestId::TrngAvailability).unwrap();
        report.finish(TestId::TrngAvailability, TestStatus::Unavailable, EvidenceKind::None, 0, 7).unwrap();
        report.begin(TestId::SramScratch).unwrap();
        report.finish(TestId::SramScratch, TestStatus::Fail, EvidenceKind::HardwareReadback, 5, 2).unwrap();
        let counts = report.counts();
        assert_eq!(counts.unavailable, 1);
        assert_eq!(counts.fail, 1);
    }

    #[test]
    fn tests_must_be_begun_and_finished_once() {
        let mut report = DiagnosticReport::new(0);
        assert_eq!(
            report.finish(TestId::CpuArithmetic, TestStatus::Pass, EvidenceKind::SoftwareReported, 1, 0),
            Err(ReportError::UnknownTest)
        );
        report.begin(TestId::CpuArithmetic).unwrap();
        assert_eq!(report.begin(TestId::CpuArithmetic), Err(ReportError::InvalidTransition));
        report.finish(TestId::CpuArithmetic, TestStatus::Pass, EvidenceKind::SoftwareReported, 1, 0).unwrap();
        assert_eq!(
            report.finish(TestId::CpuArithmetic, TestStatus::Fail, EvidenceKind::None, 1, 2),
            Err(ReportError::InvalidTransition)
        );
    }

    #[test]
    fn reruns_preserve_attempt_count_and_require_a_new_result() {
        let mut report = DiagnosticReport::new(0);
        report.begin(TestId::CpuArithmetic).unwrap();
        report.finish(TestId::CpuArithmetic, TestStatus::Pass, EvidenceKind::SoftwareReported, 3, 0).unwrap();
        assert_eq!(report.get(TestId::CpuArithmetic).unwrap().attempts, 1);
        report.rerun(TestId::CpuArithmetic).unwrap();
        assert_eq!(report.get(TestId::CpuArithmetic).unwrap().status, TestStatus::Pending);
        assert_eq!(report.get(TestId::CpuArithmetic).unwrap().attempts, 1);
        assert!(!report.get(TestId::CpuArithmetic).unwrap().is_terminal());
        report.finish(TestId::CpuArithmetic, TestStatus::Fail, EvidenceKind::HardwareReadback, 4, 9).unwrap();
        assert_eq!(report.get(TestId::CpuArithmetic).unwrap().attempts, 2);
        assert_eq!(report.get(TestId::CpuArithmetic).unwrap().status, TestStatus::Fail);
    }

    #[test]
    fn incomplete_reports_cannot_be_marked_complete() {
        let mut report = DiagnosticReport::new(10);
        report.begin(TestId::CpuArithmetic).unwrap();
        report.finish_report(20);
        assert!(!report.is_complete());
        report.finish(TestId::CpuArithmetic, TestStatus::Pass, EvidenceKind::SoftwareReported, 2, 0).unwrap();
        assert!(report.is_complete());
    }

    #[test]
    fn end_time_never_precedes_start_time() {
        let mut report = DiagnosticReport::new(50);
        report.finish_report(10);
        assert_eq!(report.finished_at_ms, Some(50));
    }

    #[test]
    fn firmware_hash_is_explicitly_optional() {
        let mut report = DiagnosticReport::new(0);
        assert!(!report.firmware_hash_present);
        report.set_firmware_hash([0x5a; 32]);
        assert!(report.firmware_hash_present);
        assert_eq!(report.firmware_hash, [0x5a; 32]);
    }

    #[test]
    fn complete_inventory_fits_fixed_report_capacity() {
        let mut report = DiagnosticReport::new(0);
        let ids = TEST_INVENTORY;

        // Keep the explicit inventory count and ensure no identifier is
        // accidentally registered twice. The fixed report has three spare slots.
        assert_eq!(ids.len(), 53);
        for i in 0..ids.len() {
            for j in (i + 1)..ids.len() {
                assert_ne!(ids[i] as u8, ids[j] as u8, "duplicate TestId in inventory");
            }
        }

        for id in ids {
            report.begin(id).unwrap();
        }
        assert_eq!(report.len(), ids.len());
        assert_eq!(report.remaining_capacity(), MAX_TEST_RECORDS - ids.len());
        assert_eq!(report.remaining_capacity(), 3);
    }
}
