//! Objects shared by several 2.1.0 messages.

use serde::{Deserialize, Serialize};

/// An action the AGV can perform, on a node, on an edge or as an instant action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Action {
    /// Name of the action, e.g. `pick`. Identifies its function.
    pub action_type: String,
    /// Unique ID of the action, used to map it to an `actionState` in the state.
    pub action_id: String,
    /// Additional information on the action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_description: Option<String>,
    /// Whether the action may run in parallel with other actions and driving.
    pub blocking_type: BlockingType,
    /// Parameters of the action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_parameters: Option<Vec<ActionParameter>>,
}

/// Blocking type of an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum BlockingType {
    /// Allows driving and other actions.
    None,
    /// Allows other actions but not driving.
    Soft,
    /// The only allowed action at that time.
    Hard,
}

/// A key/value parameter of an action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionParameter {
    /// The key of the parameter, e.g. `duration`.
    pub key: String,
    /// The value: any JSON value.
    pub value: serde_json::Value,
}

/// Position of a node on a map, in the project-specific world coordinate system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NodePosition {
    /// X-position in m.
    pub x: f64,
    /// Y-position in m.
    pub y: f64,
    /// Orientation of the AGV on the node in rad (`-π..=π`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theta: Option<f64>,
    /// Allowed deviation radius in m (at least 0) for the node to count as traversed.
    #[serde(
        rename = "allowedDeviationXY",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allowed_deviation_xy: Option<f64>,
    /// Allowed deviation from `theta` in rad.
    #[serde(
        rename = "allowedDeviationTheta",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub allowed_deviation_theta: Option<f64>,
    /// Unique identification of the map.
    #[serde(rename = "mapId")]
    pub map_id: String,
    /// Additional information on the map.
    #[serde(
        rename = "mapDescription",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub map_description: Option<String>,
}

/// A NURBS trajectory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trajectory {
    /// Degree of the curve (at least 1). Default if absent: 1.
    ///
    /// The specification says `float64` and gives the default; the schema says integer and
    /// requires the field. This type follows the schema's integer and allows it to be absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degree: Option<u32>,
    /// Knot vector: control points + degree + 1 values, each in `0.0..=1.0`.
    pub knot_vector: Vec<f64>,
    /// Control points, including the start and end point.
    pub control_points: Vec<ControlPoint>,
}

/// A control point of a NURBS.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControlPoint {
    /// X-coordinate in m.
    pub x: f64,
    /// Y-coordinate in m.
    pub y: f64,
    /// Weight of the point on the curve (at least 0). Default if absent: 1.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<f64>,
}

/// Position of the AGV on a map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgvPosition {
    /// `true` if the position is initialized.
    pub position_initialized: bool,
    /// Localization quality, `0.0` to `1.0`. For logging and visualization only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub localization_score: Option<f64>,
    /// Position deviation range in m. For logging and visualization only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deviation_range: Option<f64>,
    /// X-position in m.
    pub x: f64,
    /// Y-position in m.
    pub y: f64,
    /// Orientation in rad (`-π..=π`).
    pub theta: f64,
    /// Unique identification of the map.
    pub map_id: String,
    /// Additional information on the map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_description: Option<String>,
}

/// Velocity of the AGV in its own coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Velocity {
    /// Velocity in the AGV's X-direction in m/s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vx: Option<f64>,
    /// Velocity in the AGV's Y-direction in m/s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vy: Option<f64>,
    /// Turning speed around the AGV's Z-axis in rad/s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omega: Option<f64>,
}

/// Reference point of a load's bounding box: the center of its bottom surface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoundingBoxReference {
    /// X in m.
    pub x: f64,
    /// Y in m.
    pub y: f64,
    /// Z in m.
    pub z: f64,
    /// Orientation of the bounding box (important for tuggers, trains).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theta: Option<f64>,
}

/// Dimensions of a load's bounding box in m.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoadDimensions {
    /// Length.
    pub length: f64,
    /// Width.
    pub width: f64,
    /// Height, only if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
}
