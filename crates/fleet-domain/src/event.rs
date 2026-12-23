//! Things that happen in the supply chain and start work in the fleet.

use serde::{Deserialize, Serialize};

use crate::goods::Sku;

/// A signal from the outside world.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FleetEvent {
    /// A shipment is behind schedule.
    ShipmentDelayed {
        /// The shipment's reference.
        shipment: String,
        /// How many days late.
        days: u32,
    },
    /// Stock of an item fell below its reorder point.
    StockLow {
        /// The item.
        sku: Sku,
        /// Units on hand.
        on_hand: u32,
    },
    /// Demand for an item jumped.
    DemandSpike {
        /// The item.
        sku: Sku,
        /// New demand as a multiple of the forecast.
        factor: f32,
    },
    /// A shipment is held at a border.
    CustomsHold {
        /// The shipment's reference.
        shipment: String,
    },
}

impl FleetEvent {
    /// A one-line description for task lists and logs.
    #[must_use]
    pub fn summary(&self) -> String {
        match self {
            Self::ShipmentDelayed { shipment, days } => {
                format!("shipment {shipment} is {days} days late")
            }
            Self::StockLow { sku, on_hand } => format!("{sku} is low: {on_hand} on hand"),
            Self::DemandSpike { sku, factor } => {
                format!("demand for {sku} is {factor:.1}x forecast")
            }
            Self::CustomsHold { shipment } => format!("shipment {shipment} is held at customs"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_use_a_kind_tag() -> Result<(), serde_json::Error> {
        let event: FleetEvent =
            serde_json::from_str(r#"{"kind":"stock_low","sku":"PUMP-204","on_hand":3}"#)?;
        assert_eq!(event.summary(), "PUMP-204 is low: 3 on hand");
        let bad: Result<FleetEvent, _> =
            serde_json::from_str(r#"{"kind":"stock_low","sku":"bad sku","on_hand":3}"#);
        assert!(bad.is_err());
        Ok(())
    }
}
