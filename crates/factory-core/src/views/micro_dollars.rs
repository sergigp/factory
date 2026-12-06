//! Micro-dollars written and read as a number of dollars.

use serde::{Deserialize, Deserializer, Serializer};

const MICROS_PER_DOLLAR: f64 = 1_000_000.0;

pub fn serialize<S: Serializer>(micros: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_f64(*micros as f64 / MICROS_PER_DOLLAR)
}

pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    let dollars = f64::deserialize(deserializer)?;
    Ok((dollars * MICROS_PER_DOLLAR).round() as u64)
}

/// "$31.20".
pub fn dollars_text(micros: u64) -> String {
    format!("${:.2}", micros as f64 / MICROS_PER_DOLLAR)
}

/// The same for `Option<u64>`, None as null.
pub mod option {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        micros: &Option<u64>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match micros {
            Some(micros) => super::serialize(micros, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<u64>, D::Error> {
        let dollars = Option::<f64>::deserialize(deserializer)?;
        Ok(dollars.map(|dollars| (dollars * super::MICROS_PER_DOLLAR).round() as u64))
    }
}
