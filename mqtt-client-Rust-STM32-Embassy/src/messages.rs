//! The two messages this example exchanges with the broker.

use aimdb_data_contracts::{Linkable, SchemaType};
use alloc::{string::String, vec::Vec};
use serde::{Deserialize, Serialize};

/// Board to broker, as JSON: `{"celsius":31.4}`.
#[derive(Clone, Debug, Serialize, Deserialize, Linkable)]
pub struct Temperature {
    pub celsius: f32,
}

impl SchemaType for Temperature {
    const NAME: &'static str = "stm32_example.temperature";
}

/// Broker to board, as plain text: `on` or `off`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LedCommand {
    On,
    Off,
}

impl SchemaType for LedCommand {
    const NAME: &'static str = "stm32_example.led_command";
}

impl Linkable for LedCommand {
    fn from_bytes(payload: &[u8]) -> Result<Self, String> {
        match payload.trim_ascii() {
            b"on" => Ok(Self::On),
            b"off" => Ok(Self::Off),
            _ => Err("expected `on` or `off`".into()),
        }
    }

    fn to_bytes(&self) -> Result<Vec<u8>, String> {
        Ok(match self {
            Self::On => b"on".to_vec(),
            Self::Off => b"off".to_vec(),
        })
    }
}
