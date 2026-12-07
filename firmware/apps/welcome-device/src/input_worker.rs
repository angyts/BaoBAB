//! Welcome input interface backed exclusively by the resident system IPC client.
//! No physical scanner is constructed in this application.
pub use crate::input_client::InputClient as InputWorker;
