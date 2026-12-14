//! VDA 5050 **2.1.0** messages.
//!
//! These types are separate from the 3.0.1 types at the crate root: the two versions differ too
//! much to share them. 2.x has six messages: there is no `zoneSet` and no `responses`.
//!
//! A field is mandatory in Rust only where both the specification and the JSON schema require it;
//! otherwise it is an `Option`. Where the two differ, the doc comment of the item says so.
//! The one exception is the trajectory `degree`, see [`common::Trajectory`].

pub mod common;
pub mod connection;
pub mod factsheet;
pub mod instant_actions;
pub mod order;
pub mod state;
pub mod visualization;
