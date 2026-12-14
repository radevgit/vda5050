//! The `factsheet` message (2.1.0).

use serde::{Deserialize, Serialize};

pub use super::common::{BoundingBoxReference, LoadDimensions};

/// Description of an AGV type series.
///
/// The specification lists `headerId` and `timestamp` as mandatory, the schema does not, so
/// they are optional here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Factsheet {
    /// Header ID, incremented per topic with each sent message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header_id: Option<u32>,
    /// Timestamp, ISO 8601 UTC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// Protocol version, `major.minor.patch`.
    pub version: String,
    /// Manufacturer of the AGV.
    pub manufacturer: String,
    /// Serial number of the AGV.
    pub serial_number: String,
    /// Class and capabilities.
    pub type_specification: TypeSpecification,
    /// Basic physical properties.
    pub physical_parameters: PhysicalParameters,
    /// Limits of the MQTT communication.
    pub protocol_limits: ProtocolLimits,
    /// Supported features of the protocol.
    pub protocol_features: ProtocolFeatures,
    /// Geometry of the AGV.
    pub agv_geometry: AgvGeometry,
    /// Load handling.
    pub load_specification: LoadSpecification,
    /// Software, hardware and network information.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vehicle_config: Option<VehicleConfig>,
}

/// General properties of the AGV type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeSpecification {
    /// Series name given by the manufacturer.
    pub series_name: String,
    /// Human-readable description of the series.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_description: Option<String>,
    /// Kinematics type.
    pub agv_kinematic: AgvKinematic,
    /// AGV class.
    pub agv_class: AgvClass,
    /// Maximum loadable mass in kg.
    pub max_load_mass: f64,
    /// Localization types, e.g. `NATURAL`, `REFLECTOR`, `RFID`, `DMC`, `SPOT`, `GRID`.
    ///
    /// A string, because the specification gives these as example values.
    pub localization_types: Vec<String>,
    /// Path planning types by priority, e.g. `PHYSICAL_LINE_GUIDED`, `VIRTUAL_LINE_GUIDED`,
    /// `AUTONOMOUS`.
    pub navigation_types: Vec<String>,
}

/// Kinematics type of an AGV.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AgvKinematic {
    /// Differential drive.
    Diff,
    /// Omni-directional.
    Omni,
    /// Three-wheel drive or similar.
    ThreeWheel,
}

/// Class of an AGV.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AgvClass {
    /// Forklift.
    Forklift,
    /// AGV with conveyors.
    Conveyor,
    /// Tugger.
    Tugger,
    /// Load carrier with or without lifting unit.
    Carrier,
}

/// Physical properties. Speeds in m/s, accelerations in m/s², sizes in m.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhysicalParameters {
    /// Minimal controlled continuous speed.
    pub speed_min: f64,
    /// Maximum speed.
    pub speed_max: f64,
    /// Minimal rotation speed in rad/s. In the specification, not in the schema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angular_speed_min: Option<f64>,
    /// Maximum rotation speed in rad/s. In the specification, not in the schema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angular_speed_max: Option<f64>,
    /// Maximum acceleration with maximum load.
    pub acceleration_max: f64,
    /// Maximum deceleration with maximum load.
    pub deceleration_max: f64,
    /// Minimum height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_min: Option<f64>,
    /// Maximum height.
    pub height_max: f64,
    /// Width.
    pub width: f64,
    /// Length.
    pub length: f64,
}

/// Protocol limitations. An absent or zero value means no explicit limit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolLimits {
    /// Maximum lengths of strings.
    pub max_string_lens: MaxStringLens,
    /// Maximum lengths of arrays.
    pub max_array_lens: MaxArrayLens,
    /// Timing information.
    pub timing: Timing,
}

/// Maximum lengths of strings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaxStringLens {
    /// Maximum MQTT message length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub msg_len: Option<u32>,
    /// Maximum length of the serial number in topics.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic_serial_len: Option<u32>,
    /// Maximum length of other topic parts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic_elem_len: Option<u32>,
    /// Maximum length of ID strings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_len: Option<u32>,
    /// `true` if ID strings must be numerical.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_numerical_only: Option<bool>,
    /// Maximum length of enum and key strings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enum_len: Option<u32>,
    /// Maximum length of `loadId`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_id_len: Option<u32>,
}

/// Maximum lengths of arrays. The JSON keys contain dots, e.g. `order.nodes`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaxArrayLens {
    /// Nodes per order.
    #[serde(
        rename = "order.nodes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub order_nodes: Option<u32>,
    /// Edges per order.
    #[serde(
        rename = "order.edges",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub order_edges: Option<u32>,
    /// Actions per node.
    #[serde(
        rename = "node.actions",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub node_actions: Option<u32>,
    /// Actions per edge.
    #[serde(
        rename = "edge.actions",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub edge_actions: Option<u32>,
    /// Parameters per action.
    #[serde(
        rename = "actions.actionsParameters",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub actions_actions_parameters: Option<u32>,
    /// Instant actions per message.
    #[serde(
        rename = "instantActions",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub instant_actions: Option<u32>,
    /// Knots per trajectory.
    #[serde(
        rename = "trajectory.knotVector",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trajectory_knot_vector: Option<u32>,
    /// Control points per trajectory.
    #[serde(
        rename = "trajectory.controlPoints",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub trajectory_control_points: Option<u32>,
    /// Node states, and nodes in the base.
    #[serde(
        rename = "state.nodeStates",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub state_node_states: Option<u32>,
    /// Edge states, and edges in the base.
    #[serde(
        rename = "state.edgeStates",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub state_edge_states: Option<u32>,
    /// Loads per state.
    #[serde(
        rename = "state.loads",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub state_loads: Option<u32>,
    /// Action states per state.
    #[serde(
        rename = "state.actionStates",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub state_action_states: Option<u32>,
    /// Errors per state.
    #[serde(
        rename = "state.errors",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub state_errors: Option<u32>,
    /// Information entries per state.
    #[serde(
        rename = "state.information",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub state_information: Option<u32>,
    /// References per error.
    #[serde(
        rename = "error.errorReferences",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub error_error_references: Option<u32>,
    /// References per information entry.
    #[serde(
        rename = "information.infoReferences",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub information_info_references: Option<u32>,
}

/// Timing information, in seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Timing {
    /// Minimum interval between orders to the AGV.
    pub min_order_interval: f64,
    /// Minimum interval between state messages.
    pub min_state_interval: f64,
    /// Default interval between state messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_state_interval: Option<f64>,
    /// Default interval of visualization messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visualization_interval: Option<f64>,
}

/// Actions and optional parameters the AGV supports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolFeatures {
    /// Supported or required optional parameters; unlisted ones are not supported.
    pub optional_parameters: Vec<OptionalParameter>,
    /// All actions the AGV supports.
    pub agv_actions: Vec<AgvAction>,
}

/// An optional parameter of the protocol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionalParameter {
    /// Full name, e.g. `order.nodes.nodePosition.allowedDeviationTheta`.
    pub parameter: String,
    /// Kind of support.
    pub support: Support,
    /// Free-form description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Kind of support for an optional parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Support {
    /// Supported.
    Supported,
    /// Needed for proper operation.
    Required,
}

/// An action the AGV supports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgvAction {
    /// Type of the action, as in `Action::action_type`.
    pub action_type: String,
    /// Free-form description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_description: Option<String>,
    /// Where the action may be used.
    pub action_scopes: Vec<ActionScope>,
    /// Parameters of the action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_parameters: Option<Vec<ActionParameterSpec>>,
    /// Description of the result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_description: Option<String>,
    /// Possible blocking types.
    ///
    /// A list as in the specification. The 2.1.0 schema puts the `enum` on the list itself, so
    /// a factsheet with this field fails validation against that schema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocking_types: Option<Vec<super::common::BlockingType>>,
}

/// Where an action may be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ActionScope {
    /// As an instant action.
    Instant,
    /// On nodes.
    Node,
    /// On edges.
    Edge,
}

/// Description of one parameter of a supported action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionParameterSpec {
    /// Key of the parameter.
    pub key: String,
    /// Data type of the value.
    pub value_data_type: ValueDataType,
    /// Free-form description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `true` if the parameter is optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_optional: Option<bool>,
}

/// Data type of an action parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ValueDataType {
    /// Boolean.
    Bool,
    /// Number.
    Number,
    /// Integer.
    Integer,
    /// Float.
    Float,
    /// String.
    String,
    /// Object.
    Object,
    /// Array.
    Array,
}

/// Geometry of the AGV.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgvGeometry {
    /// Wheels and their arrangement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wheel_definitions: Option<Vec<WheelDefinition>>,
    /// 2D envelope curves.
    #[serde(
        rename = "envelopes2d",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub envelopes_2d: Option<Vec<Envelope2d>>,
    /// 3D envelope curves.
    #[serde(
        rename = "envelopes3d",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub envelopes_3d: Option<Vec<Envelope3d>>,
}

/// A wheel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WheelDefinition {
    /// Wheel type.
    #[serde(rename = "type")]
    pub wheel_type: WheelType,
    /// Actively driven.
    pub is_active_driven: bool,
    /// Actively steered.
    pub is_active_steered: bool,
    /// Position in AGV coordinates.
    pub position: WheelPosition,
    /// Nominal diameter in m.
    pub diameter: f64,
    /// Nominal width in m.
    pub width: f64,
    /// Displacement of the wheel center from the rotation point in m. Default: 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center_displacement: Option<f64>,
    /// Manufacturer's constraints, free text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constraints: Option<String>,
}

/// Type of a wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum WheelType {
    /// Drive wheel.
    Drive,
    /// Caster wheel.
    Caster,
    /// Fixed wheel.
    Fixed,
    /// Mecanum wheel.
    Mecanum,
}

/// Position of a wheel in AGV coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WheelPosition {
    /// X in m.
    pub x: f64,
    /// Y in m.
    pub y: f64,
    /// Orientation in rad; needed for fixed wheels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theta: Option<f64>,
}

/// A 2D envelope curve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Envelope2d {
    /// Name of the set.
    pub set: String,
    /// Closed, non-self-intersecting polygon.
    pub polygon_points: Vec<PolygonPoint>,
    /// Free-form description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A point of a 2D envelope polygon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PolygonPoint {
    /// X in m.
    pub x: f64,
    /// Y in m.
    pub y: f64,
}

/// A 3D envelope curve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope3d {
    /// Name of the set.
    pub set: String,
    /// Format of the data, e.g. `DXF`.
    pub format: String,
    /// Envelope data in that format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    /// Where to download the data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Free-form description. A string as in the specification; the schema says integer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Load handling.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadSpecification {
    /// Load positions; absent or empty: no load handling device.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_positions: Option<Vec<String>>,
    /// Load sets the AGV can handle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_sets: Option<Vec<LoadSet>>,
}

/// A load type and the limits for handling it. Heights and depths in m, tilt in rad.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadSet {
    /// Unique name of the set.
    pub set_name: String,
    /// Type of load, e.g. `EPAL`.
    pub load_type: String,
    /// Load positions the set is valid for; absent or empty: all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_positions: Option<Vec<String>>,
    /// Reference point of the bounding box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounding_box_reference: Option<BoundingBoxReference>,
    /// Dimensions of the bounding box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_dimensions: Option<LoadDimensions>,
    /// Maximum weight in kg.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_weight: Option<f64>,
    /// Minimum handling height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_loadhandling_height: Option<f64>,
    /// Maximum handling height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_loadhandling_height: Option<f64>,
    /// Minimum handling depth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_loadhandling_depth: Option<f64>,
    /// Maximum handling depth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_loadhandling_depth: Option<f64>,
    /// Minimum handling tilt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_loadhandling_tilt: Option<f64>,
    /// Maximum handling tilt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_loadhandling_tilt: Option<f64>,
    /// Maximum speed with this load in m/s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agv_speed_limit: Option<f64>,
    /// Maximum acceleration with this load in m/s².
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agv_acceleration_limit: Option<f64>,
    /// Maximum deceleration with this load in m/s².
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agv_deceleration_limit: Option<f64>,
    /// Approximate time to pick up the load in s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick_time: Option<f64>,
    /// Approximate time to drop the load in s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drop_time: Option<f64>,
    /// Free-form description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Versions and network information of the vehicle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VehicleConfig {
    /// Software and hardware versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub versions: Option<Vec<VersionInfo>>,
    /// Network connection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<Network>,
}

/// One version entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VersionInfo {
    /// E.g. `softwareVersion`.
    pub key: String,
    /// E.g. `v1.12.4-beta`.
    pub value: String,
}

/// Network connection of the vehicle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Network {
    /// DNS servers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dns_servers: Option<Vec<String>>,
    /// IP address used to reach the broker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_ip_address: Option<String>,
    /// NTP servers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ntp_servers: Option<Vec<String>>,
    /// Subnet mask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub netmask: Option<String>,
    /// Default gateway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_gateway: Option<String>,
}
