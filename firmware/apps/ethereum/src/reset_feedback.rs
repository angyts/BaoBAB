//! Reset feedback contract. No hardware playback is implemented yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResetStage { Request, BackupWarning, FinalErase }

impl ResetStage {
    pub const fn voice(self) -> &'static str {
        match self {
            Self::Request => "Reset existing wallet?",
            Self::BackupWarning => "Without your recovery words, you will lose access to your funds.",
            Self::FinalErase => "Permanently delete this wallet? This cannot be undone.",
        }
    }
    pub const fn pulses(self) -> u8 {
        match self { Self::Request => 1, Self::BackupWarning => 2, Self::FinalErase => 3 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedbackError { NotImplemented }

pub fn speak_warning(stage: ResetStage) -> Result<(), FeedbackError> {
    let _ = stage.voice();
    // TODO: trusted local audio playback and completion acknowledgement.
    Err(FeedbackError::NotImplemented)
}

pub fn vibrate_warning(stage: ResetStage) -> Result<(), FeedbackError> {
    let _ = stage.pulses();
    // TODO: connect the existing DRV2605L driver through its trusted owner.
    Err(FeedbackError::NotImplemented)
}

/// Placeholders never authorize destructive operations. A future reset UI
/// must require successful feedback and a fresh local gesture at every stage.
pub fn feedback(stage: ResetStage) -> Result<(), FeedbackError> {
    let voice = speak_warning(stage);
    let haptic = vibrate_warning(stage);
    voice.and(haptic)
}

#[derive(Clone, Copy, Debug)]
pub enum WalletStage { Start, Generating, RecoveryPage, ConfirmBackup, BackupAccepted, Cleaning, Saving, Success, Failure }
pub fn wallet_voice(_stage: WalletStage) { /* TODO: fixed public prompts only; never speak recovery words */ }
pub fn wallet_haptic(_stage: WalletStage) { /* TODO: trusted haptic owner */ }
pub fn wallet_feedback(stage: WalletStage) {
    wallet_voice(stage);
    wallet_haptic(stage);
}

#[derive(Clone, Copy, Debug)]
pub enum SigningStage { HoldStarted, Authorized, Success, Failure, Cancelled }
pub fn signing_haptic(_stage: SigningStage) { /* TODO: nonblocking trusted haptic owner; never grants approval */ }
