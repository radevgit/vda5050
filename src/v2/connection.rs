//! The `connection` message (2.1.0), also used as the MQTT last will.

use serde::{Deserialize, Serialize};

/// Connection state of an AGV, published retained on the `connection` topic.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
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
    /// The connection state.
    pub connection_state: ConnectionState,
}

/// State of the connection between AGV and broker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ConnectionState {
    /// The connection is active.
    Online,
    /// The connection went offline in a coordinated way.
    Offline,
    /// The connection ended unexpectedly. Sent as `CONNECTIONBROKEN`.
    ConnectionBroken,
}
