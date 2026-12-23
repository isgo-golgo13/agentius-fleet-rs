//! Goods, lanes, shipments and purchase orders.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// A stock-keeping unit code: 1 to 32 upper-case letters, digits or hyphens.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Sku(String);

impl Sku {
    /// Validate `value` and wrap it.
    pub fn parse(value: impl Into<String>) -> Result<Self, DomainError> {
        let value = value.into();
        let valid = !value.is_empty()
            && value.len() <= 32
            && value
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-');
        if valid {
            Ok(Self(value))
        } else {
            Err(DomainError::Sku(value))
        }
    }

    /// The code text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Sku {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for Sku {
    type Error = DomainError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl From<Sku> for String {
    fn from(value: Sku) -> Self {
        value.0
    }
}

fn is_locode(value: &str) -> bool {
    value.len() == 5 && value.bytes().all(|b| b.is_ascii_uppercase())
}

/// A route between two places, each a 5-letter UN/LOCODE.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Lane {
    origin: String,
    destination: String,
}

impl Lane {
    /// Validate both codes and build the lane.
    pub fn new(
        origin: impl Into<String>,
        destination: impl Into<String>,
    ) -> Result<Self, DomainError> {
        let origin = origin.into();
        let destination = destination.into();
        if !is_locode(&origin) {
            return Err(DomainError::Location(origin));
        }
        if !is_locode(&destination) {
            return Err(DomainError::Location(destination));
        }
        if origin == destination {
            return Err(DomainError::SameLocation(origin));
        }
        Ok(Self {
            origin,
            destination,
        })
    }

    /// Where the lane starts.
    #[must_use]
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Where the lane ends.
    #[must_use]
    pub fn destination(&self) -> &str {
        &self.destination
    }
}

/// Where a shipment is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShipmentStatus {
    /// Booked, not yet moving.
    Planned,
    /// Moving.
    InTransit,
    /// Held at a border.
    CustomsHold,
    /// Behind schedule.
    Delayed,
    /// Arrived.
    Delivered,
}

/// Goods moving along a lane.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shipment {
    /// The shipment's reference.
    pub id: String,
    /// What is being shipped.
    pub sku: Sku,
    /// How many units.
    pub quantity: u32,
    /// The route.
    pub lane: Lane,
    /// Current status.
    pub status: ShipmentStatus,
}

/// Where a purchase order is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PurchaseOrderStatus {
    /// Drafted by an agent, waiting for a human.
    AwaitingApproval,
    /// Approved and sent to the supplier.
    Placed,
    /// Rejected by a human.
    Rejected,
}

/// An order for more stock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurchaseOrder {
    /// The order's reference.
    pub id: String,
    /// What is being ordered.
    pub sku: Sku,
    /// How many units.
    pub quantity: u32,
    /// Price per unit, in the currency's minor unit (cents).
    pub unit_cost_minor: u64,
    /// ISO 4217 currency code.
    pub currency: String,
    /// Current status.
    pub status: PurchaseOrderStatus,
}

impl PurchaseOrder {
    /// The order total in minor units; `None` on overflow.
    #[must_use]
    pub fn total_minor(&self) -> Option<u64> {
        self.unit_cost_minor.checked_mul(u64::from(self.quantity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sku_rules() {
        assert!(Sku::parse("PUMP-204").is_ok());
        assert!(Sku::parse("pump").is_err());
        assert!(Sku::parse("").is_err());
        let bad: Result<Sku, _> = serde_json::from_str("\"has space\"");
        assert!(bad.is_err());
    }

    #[test]
    fn lane_rules() {
        assert!(Lane::new("ESVLC", "USLAX").is_ok());
        assert_eq!(
            Lane::new("ESVLC", "ESVLC"),
            Err(DomainError::SameLocation("ESVLC".to_owned()))
        );
        assert!(matches!(
            Lane::new("valencia", "USLAX"),
            Err(DomainError::Location(_))
        ));
    }

    #[test]
    fn order_total_checks_overflow() -> Result<(), DomainError> {
        let mut order = PurchaseOrder {
            id: "PO-1".to_owned(),
            sku: Sku::parse("PUMP-204")?,
            quantity: 40,
            unit_cost_minor: 1_250,
            currency: "USD".to_owned(),
            status: PurchaseOrderStatus::AwaitingApproval,
        };
        assert_eq!(order.total_minor(), Some(50_000));
        order.unit_cost_minor = u64::MAX;
        assert_eq!(order.total_minor(), None);
        Ok(())
    }
}
