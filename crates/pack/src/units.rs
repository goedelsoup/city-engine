//! The units a pack may use, and their conversion to SI. An unlisted unit is a pack error.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Unit {
    #[serde(rename = "1")]
    Dimensionless,
    #[serde(rename = "m")]
    Metre,
    #[serde(rename = "s")]
    Second,
    #[serde(rename = "m/s")]
    MetrePerSecond,
    #[serde(rename = "km/h")]
    KilometrePerHour,
    #[serde(rename = "m/s^2")]
    MetrePerSecondSquared,
    #[serde(rename = "1/m^2")]
    PerSquareMetre,
    #[serde(rename = "1/(m*s)")]
    PerMetreSecond,
    #[serde(rename = "1/s")]
    PerSecond,
    #[serde(rename = "veh")]
    Vehicles,
    #[serde(rename = "persons")]
    Persons,
}

impl Unit {
    fn factor(self) -> f64 {
        match self {
            Unit::KilometrePerHour => 1.0 / 3.6,
            _ => 1.0,
        }
    }

    pub fn to_si(self, v: f64) -> f64 {
        v * self.factor()
    }

    pub fn from_si(self, v: f64) -> f64 {
        v / self.factor()
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Unit::Dimensionless => "",
            Unit::Metre => "m",
            Unit::Second => "s",
            Unit::MetrePerSecond => "m/s",
            Unit::KilometrePerHour => "km/h",
            Unit::MetrePerSecondSquared => "m/s²",
            Unit::PerSquareMetre => "1/m²",
            Unit::PerMetreSecond => "1/(m·s)",
            Unit::PerSecond => "1/s",
            Unit::Vehicles => "veh",
            Unit::Persons => "persons",
        }
    }
}
