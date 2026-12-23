//! The supply-chain domain and the messages agents exchange.
//!
//! This crate performs no I/O, so it builds for `wasm32-unknown-unknown`:
//! the deck compiles the same types the server does. Agents never depend on
//! each other; they share only these types.

pub mod event;
pub mod goods;
pub mod task;
pub mod wire;

pub use event::FleetEvent;
pub use goods::{Lane, PurchaseOrder, PurchaseOrderStatus, Shipment, ShipmentStatus, Sku};
pub use task::{Capability, TaskId, TaskOutcome, TaskRequest, TaskState};

use thiserror::Error;

/// A domain value failed validation.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    /// A stock-keeping unit code is malformed.
    #[error("invalid SKU `{0}`: use 1 to 32 upper-case letters, digits or hyphens")]
    Sku(String),
    /// A location code is malformed.
    #[error("invalid location `{0}`: use a 5-letter UN/LOCODE such as `ESVLC`")]
    Location(String),
    /// A lane's origin and destination are the same place.
    #[error("a lane needs two different locations, got `{0}` twice")]
    SameLocation(String),
}
