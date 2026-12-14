//! The `state` message (2.1.0).

use serde::{Deserialize, Serialize};

pub use super::common::{
    AgvPosition, BoundingBoxReference, ControlPoint, LoadDimensions, NodePosition, Trajectory,
    Velocity,
};

/// The state of an AGV.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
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
    /// Maps stored on the AGV.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maps: Option<Vec<Map>>,
    /// Current or previous order; empty string if none.
    pub order_id: String,
    /// Last accepted order update; 0 if none.
    pub order_update_id: u32,
    /// Zone set the AGV uses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone_set_id: Option<String>,
    /// Last reached or current node; empty string if none.
    pub last_node_id: String,
    /// Sequence ID of that node; 0 if none.
    pub last_node_sequence_id: u32,
    /// Nodes still to be traversed; empty if idle.
    pub node_states: Vec<NodeState>,
    /// Edges still to be traversed; empty if idle.
    pub edge_states: Vec<EdgeState>,
    /// Current position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agv_position: Option<AgvPosition>,
    /// Current velocity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub velocity: Option<Velocity>,
    /// Loads carried. Absent: unknown. Empty: unloaded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loads: Option<Vec<Load>>,
    /// Whether the AGV is driving or rotating.
    pub driving: bool,
    /// Whether the AGV is paused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// The AGV is near the end of the base and asks for more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_base_request: Option<bool>,
    /// Distance driven past `last_node_id` in m (line-guided AGVs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_since_last_node: Option<f64>,
    /// States of the actions of the order and of instant actions.
    pub action_states: Vec<ActionState>,
    /// Battery information.
    pub battery_state: BatteryState,
    /// Current operating mode.
    pub operating_mode: OperatingMode,
    /// Active errors.
    pub errors: Vec<Error>,
    /// Information for visualization and debugging, not for logic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub information: Option<Vec<Info>>,
    /// Safety information.
    pub safety_state: SafetyState,
}

/// A map stored on the AGV.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Map {
    /// ID of the map.
    pub map_id: String,
    /// Version of the map.
    pub map_version: String,
    /// Additional information on the map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_description: Option<String>,
    /// Whether this version is in use.
    pub map_status: MapStatus,
}

/// Whether a map version is in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum MapStatus {
    /// In use.
    Enabled,
    /// Stored but not in use.
    Disabled,
}

/// A node still to be traversed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeState {
    /// Node identification.
    pub node_id: String,
    /// Sequence ID, to tell apart nodes with the same ID.
    pub sequence_id: u32,
    /// Additional information on the node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node_description: Option<String>,
    /// `true`: part of the base. `false`: part of the horizon.
    pub released: bool,
    /// Position of the node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node_position: Option<NodePosition>,
}

/// An edge still to be traversed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeState {
    /// Edge identification.
    pub edge_id: String,
    /// Sequence ID, to tell apart edges with the same ID.
    pub sequence_id: u32,
    /// Additional information on the edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge_description: Option<String>,
    /// `true`: part of the base. `false`: part of the horizon.
    pub released: bool,
    /// Path of the edge as a NURBS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trajectory: Option<Trajectory>,
}

/// A load carried by the AGV.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Load {
    /// Identification of the load, e.g. a barcode; empty if not yet identified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_id: Option<String>,
    /// Type of the load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_type: Option<String>,
    /// Load handling unit used, e.g. `front`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_position: Option<String>,
    /// Reference point of the bounding box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounding_box_reference: Option<BoundingBoxReference>,
    /// Dimensions of the bounding box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_dimensions: Option<LoadDimensions>,
    /// Weight in kg.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<f64>,
}

/// State of an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionState {
    /// ID of the action.
    pub action_id: String,
    /// Type of the action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_type: Option<String>,
    /// Additional information on the action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_description: Option<String>,
    /// Progress of the action.
    pub action_status: ActionStatus,
    /// Description of the result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_description: Option<String>,
}

/// Progress of an action.
///
/// `PAUSED` is in the specification but missing from the schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ActionStatus {
    /// Waiting for its trigger.
    Waiting,
    /// Preparing.
    Initializing,
    /// Running.
    Running,
    /// Paused.
    Paused,
    /// Finished successfully.
    Finished,
    /// Failed.
    Failed,
}

/// Battery information.
///
/// The number types of `battery_health` and `reach` follow the specification (`int8` 0..=100
/// and `uint32`); the schema allows any number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryState {
    /// State of charge in %.
    pub battery_charge: f64,
    /// Voltage in V.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery_voltage: Option<f64>,
    /// State of health in %.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery_health: Option<u8>,
    /// Whether the battery is charging.
    pub charging: bool,
    /// Estimated reach in m.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reach: Option<u32>,
}

/// Operating mode of the AGV.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OperatingMode {
    /// Under full control of master control.
    Automatic,
    /// Under control of master control; speed set at the AGV.
    Semiautomatic,
    /// Controlled at the AGV.
    Manual,
    /// Being reconfigured by authorized personnel.
    Service,
    /// Being taught. Sent as `TEACHIN`.
    TeachIn,
}

/// An active error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Error {
    /// Type or name of the error.
    pub error_type: String,
    /// References to what the error is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_references: Option<Vec<Reference>>,
    /// Details and possible causes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_description: Option<String>,
    /// Hint on how to solve it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_hint: Option<String>,
    /// Severity.
    pub error_level: ErrorLevel,
}

/// Severity of an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ErrorLevel {
    /// The AGV is ready to start.
    Warning,
    /// The AGV is not in running condition; user intervention is required.
    Fatal,
}

/// A key/value reference of an error or information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reference {
    /// Kind of reference, e.g. `nodeId`.
    pub reference_key: String,
    /// The referenced value.
    pub reference_value: String,
}

/// Information for visualization or debugging.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Info {
    /// Type or name of the information.
    pub info_type: String,
    /// References to what the information is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_references: Option<Vec<Reference>>,
    /// Description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_description: Option<String>,
    /// Level.
    pub info_level: InfoLevel,
}

/// Level of an information.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum InfoLevel {
    /// For visualization.
    Info,
    /// For debugging.
    Debug,
}

/// Safety information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SafetyState {
    /// How an active e-stop is acknowledged.
    pub e_stop: EStop,
    /// Whether a protective field is violated.
    pub field_violation: bool,
}

/// Acknowledge type of an e-stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum EStop {
    /// Auto-acknowledgeable e-stop is active. Sent as `AUTOACK`.
    AutoAck,
    /// Has to be acknowledged at the vehicle.
    Manual,
    /// Has to be acknowledged remotely.
    Remote,
    /// No e-stop active.
    None,
}
