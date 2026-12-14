//! The 2.1.0 types against the vendored 2.1.0 JSON schemas (`spec/2.1.0/schemas`), and every
//! enum string of the 2.1.0 specification.

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;

fn read(path: &str) -> Value {
    let text = std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn validator(schema: &str) -> jsonschema::Validator {
    jsonschema::options()
        .should_validate_formats(true)
        .build(&read(&format!("spec/2.1.0/schemas/{schema}.schema")))
        .unwrap_or_else(|e| panic!("schema {schema}: {e}"))
}

fn assert_valid(v: &jsonschema::Validator, what: &str, instance: &Value) {
    let errors: Vec<String> = v
        .iter_errors(instance)
        .map(|e| format!("{e} at {}", e.instance_path()))
        .collect();
    assert!(
        errors.is_empty(),
        "{what} is not valid:\n{}",
        errors.join("\n")
    );
}

/// example file -> valid against schema -> typed -> JSON again -> identical and still valid.
fn check<T: Serialize + DeserializeOwned>(schema: &str, example: &str) {
    let v = validator(schema);
    let json = read(&format!("tests/examples/v2_1/{example}.json"));
    assert_valid(&v, &format!("example {example}"), &json);
    let typed: T = serde_json::from_value(json.clone()).unwrap();
    let back = serde_json::to_value(&typed).unwrap();
    assert_valid(&v, &format!("serialised {example}"), &back);
    assert_eq!(back, json, "{example} round trip differs");
}

#[test]
fn connection() {
    check::<vda5050::v2::connection::Connection>("connection", "connection");
}

#[test]
fn instant_actions() {
    check::<vda5050::v2::instant_actions::InstantActions>("instantActions", "instantActions");
}

#[test]
fn order() {
    check::<vda5050::v2::order::Order>("order", "order");
}

#[test]
fn state() {
    check::<vda5050::v2::state::State>("state", "state");
    check::<vda5050::v2::state::State>("state", "state_minimal");
}

#[test]
fn factsheet() {
    check::<vda5050::v2::factsheet::Factsheet>("factsheet", "factsheet");
    check::<vda5050::v2::factsheet::Factsheet>("factsheet", "factsheet_minimal");
}

/// `blockingTypes` follows the specification (a list). The schema rejects every list, so this
/// field cannot be part of the validated example.
#[test]
fn factsheet_blocking_types() {
    let mut json = read("tests/examples/v2_1/factsheet.json");
    json["protocolFeatures"]["agvActions"][0]["blockingTypes"] =
        serde_json::json!(["NONE", "SOFT", "HARD"]);
    let typed: vda5050::v2::factsheet::Factsheet = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&typed).unwrap(), json);
}

#[test]
fn visualization() {
    check::<vda5050::v2::visualization::Visualization>("visualization", "visualization");
}

/// Each string parses, and is written back unchanged; an unknown one is rejected.
fn strings<T: Serialize + DeserializeOwned>(all: &[&str]) {
    for s in all {
        let typed: T =
            serde_json::from_value(Value::from(*s)).unwrap_or_else(|e| panic!("{s} rejected: {e}"));
        assert_eq!(serde_json::to_value(&typed).unwrap(), Value::from(*s));
    }
    assert!(serde_json::from_value::<T>(Value::from("NO_SUCH_VALUE")).is_err());
}

#[test]
fn enum_strings() {
    use vda5050::v2::{common::*, connection::*, factsheet::*, order::*, state::*};
    strings::<BlockingType>(&["NONE", "SOFT", "HARD"]);
    strings::<ConnectionState>(&["ONLINE", "OFFLINE", "CONNECTIONBROKEN"]);
    strings::<OrientationType>(&["GLOBAL", "TANGENTIAL"]);
    strings::<CorridorRefPoint>(&["KINEMATICCENTER", "CONTOUR"]);
    strings::<MapStatus>(&["ENABLED", "DISABLED"]);
    strings::<ActionStatus>(&[
        "WAITING",
        "INITIALIZING",
        "RUNNING",
        "PAUSED",
        "FINISHED",
        "FAILED",
    ]);
    strings::<OperatingMode>(&["AUTOMATIC", "SEMIAUTOMATIC", "MANUAL", "SERVICE", "TEACHIN"]);
    strings::<ErrorLevel>(&["WARNING", "FATAL"]);
    strings::<InfoLevel>(&["INFO", "DEBUG"]);
    strings::<EStop>(&["AUTOACK", "MANUAL", "REMOTE", "NONE"]);
    strings::<AgvKinematic>(&["DIFF", "OMNI", "THREEWHEEL"]);
    strings::<AgvClass>(&["FORKLIFT", "CONVEYOR", "TUGGER", "CARRIER"]);
    strings::<Support>(&["SUPPORTED", "REQUIRED"]);
    strings::<ActionScope>(&["INSTANT", "NODE", "EDGE"]);
    strings::<ValueDataType>(&[
        "BOOL", "NUMBER", "INTEGER", "FLOAT", "STRING", "OBJECT", "ARRAY",
    ]);
    strings::<WheelType>(&["DRIVE", "CASTER", "FIXED", "MECANUM"]);
}
