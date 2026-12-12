//! Nonblocking haptic feedback requests for the existing peripheral owner.
#[derive(Clone, Copy, Debug)]
pub enum WalletStage { Start, Generating, RecoveryPage, ConfirmBackup, BackupAccepted, Cleaning, Saving, Success, Failure }
pub fn wallet_haptic(_stage: WalletStage) {
    #[cfg(target_os = "xous")]
    { match _stage { WalletStage::Success => enqueue(1), WalletStage::Failure => enqueue(2), _ => {} } }
}
pub fn wallet_feedback(stage: WalletStage) {
    wallet_haptic(stage);
}

#[derive(Clone, Copy, Debug)]
pub enum SigningStage { HoldStarted, Authorized, Success, Failure, Cancelled }
pub fn signing_haptic(_stage: SigningStage) {
    // Never perform blocking I2C inside authorization timing.
    #[cfg(target_os = "xous")]
    { match _stage { SigningStage::Success => enqueue(1), SigningStage::Failure | SigningStage::Cancelled => enqueue(2), _ => {} } }
}

 // Coalescing mailbox: feedback producers never perform I2C or wait.
 // A later trusted peripheral owner may consume the highest pending priority.
 #[cfg(target_os = "xous")]
 static PENDING: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
 #[cfg(target_os = "xous")]
 pub fn enqueue(priority: u32) {
     PENDING.fetch_max(priority, core::sync::atomic::Ordering::Relaxed);
 }
 #[cfg(target_os = "xous")]
 pub fn take_pending() -> u32 {
     PENDING.swap(0, core::sync::atomic::Ordering::Relaxed)
 }
