//! The `order` message (2.1.0).

use serde::{Deserialize, Serialize};

pub use super::common::{
    Action, ActionParameter, BlockingType, ControlPoint, NodePosition, Trajectory,
};

/// An order or order update from master control.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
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
    /// Identifies the order across its updates.
    pub order_id: String,
    /// Number of the update, unique per `order_id`.
    pub order_update_id: u32,
    /// Zone set the AGV has to use for navigation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone_set_id: Option<String>,
    /// Nodes to be traversed.
    pub nodes: Vec<Node>,
    /// Edges to be traversed; empty for an order with one node.
    pub edges: Vec<Edge>,
}

/// A node of an order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    /// Unique node identification.
    pub node_id: String,
    /// Position of the node in the sequence of nodes and edges.
    pub sequence_id: u32,
    /// Additional information on the node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node_description: Option<String>,
    /// `true`: part of the base. `false`: part of the horizon.
    pub released: bool,
    /// Position of the node; optional for e.g. line-guided AGVs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node_position: Option<NodePosition>,
    /// Actions to execute on the node.
    pub actions: Vec<Action>,
}

/// A directed connection between two nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Edge {
    /// Unique edge identification.
    pub edge_id: String,
    /// Position of the edge in the sequence of nodes and edges.
    pub sequence_id: u32,
    /// Additional information on the edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge_description: Option<String>,
    /// `true`: part of the base. `false`: part of the horizon.
    pub released: bool,
    /// `nodeId` of the start node.
    pub start_node_id: String,
    /// `nodeId` of the end node.
    pub end_node_id: String,
    /// Permitted maximum speed in m/s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_speed: Option<f64>,
    /// Permitted maximum height of AGV and load in m.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<f64>,
    /// Permitted minimal height of the load handling device in m.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_height: Option<f64>,
    /// Orientation of the AGV on the edge in rad.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<f64>,
    /// How `orientation` is to be read. Default if absent: tangential.
    ///
    /// The specification lists two values; the schema allows any string.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation_type: Option<OrientationType>,
    /// Direction at junctions for line- or wire-guided AGVs, e.g. `left`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// Whether the AGV may rotate on the edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation_allowed: Option<bool>,
    /// Maximum rotation speed in rad/s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_rotation_speed: Option<f64>,
    /// Path of the edge as a NURBS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trajectory: Option<Trajectory>,
    /// Length of the path in m.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<f64>,
    /// Boundaries in which the AGV may deviate from its trajectory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corridor: Option<Corridor>,
    /// Actions that are active while the edge is traversed.
    pub actions: Vec<Action>,
}

/// Reference for the orientation on an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrientationType {
    /// Relative to the global map coordinate system.
    Global,
    /// Tangential to the edge.
    Tangential,
}

/// Corridor around the trajectory of an edge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Corridor {
    /// Width to the left of the trajectory in m.
    pub left_width: f64,
    /// Width to the right of the trajectory in m.
    pub right_width: f64,
    /// What the boundaries apply to. Default if absent: the kinematic center.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corridor_ref_point: Option<CorridorRefPoint>,
}

/// What the corridor boundaries apply to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum CorridorRefPoint {
    /// The kinematic center of the AGV. Sent as `KINEMATICCENTER`.
    KinematicCenter,
    /// The contour of the AGV.
    Contour,
}
