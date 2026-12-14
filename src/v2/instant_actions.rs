//! The `instantActions` message (2.1.0).

use serde::{Deserialize, Serialize};

pub use super::common::{Action, ActionParameter, BlockingType};

/// Actions the AGV is to perform as soon as they arrive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstantActions {
    /// Header ID, incremented per topic with each sent message.
    pub header_id: u32,
    /// Timestamp, ISO 8601 UTC.
    pub timestamp: String,
    /// Protocol version, `major.minor.patch`.
    pub version: String,
    /// Manufacturer of the AGV.
    pub manufacturer: String,
    /// Serial number of the AGV.
    pub serial_number: String,
    /// The actions to perform.
    pub actions: Vec<Action>,
}
