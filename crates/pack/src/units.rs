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
    #[serde(rename = "%")]
    Percent,
    #[serde(rename = "ft")]
    Foot,
    #[serde(rename = "mi")]
    Mile,
    #[serde(rename = "d")]
    Day,
    /// The Julian year, 365.25 d.
    #[serde(rename = "yr")]
    Year,
    /// Held as °C, not kelvin: no model the engine runs needs absolute temperature, and an
    /// offset conversion would turn a temperature difference into a wrong figure.
    #[serde(rename = "degC")]
    DegreeCelsius,
    #[serde(rename = "ug/m^3")]
    MicrogramPerCubicMetre,
    /// Held as dB: a level is logarithmic and has no SI factor.
    #[serde(rename = "dB")]
    Decibel,
    #[serde(rename = "dB/degC")]
    DecibelPerDegreeCelsius,
    /// An emission per vehicle per distance; SI kg/m per vehicle.
    #[serde(rename = "g/(veh*km)")]
    GramPerVehicleKilometre,
    /// Time spent per week, as a share of the week.
    #[serde(rename = "min/week")]
    MinutePerWeek,
    #[serde(rename = "1/in")]
    PerInch,
    #[serde(rename = "1/ft")]
    PerFoot,
    #[serde(rename = "1/yr")]
    PerYear,
    #[serde(rename = "K")]
    Kelvin,
    #[serde(rename = "persons/veh")]
    PersonsPerVehicle,
    /// A natural-log ratio, held as stated: like dB, it has no SI factor.
    #[serde(rename = "ln")]
    LogRatio,
    /// An index its source defines, held as stated.
    #[serde(rename = "index")]
    Index,
    #[serde(rename = "count")]
    Count,
    /// A count in thousands.
    #[serde(rename = "thousands")]
    Thousands,
    /// A log ratio per unit of an index, as Handy's coefficient b₁ on the smart-growth factor.
    #[serde(rename = "ln/index")]
    LogRatioPerIndex,
}

impl Unit {
    fn factor(self) -> f64 {
        match self {
            Unit::KilometrePerHour => 1.0 / 3.6,
            Unit::Percent => 0.01,
            Unit::Foot => 0.3048,
            Unit::Mile => 1609.344,
            Unit::Day => 86_400.0,
            Unit::Year => 365.25 * 86_400.0,
            Unit::MicrogramPerCubicMetre => 1e-9,
            Unit::GramPerVehicleKilometre => 1e-6,
            Unit::MinutePerWeek => 60.0 / (7.0 * 86_400.0),
            Unit::PerInch => 1.0 / 0.0254,
            Unit::PerFoot => 1.0 / 0.3048,
            Unit::PerYear => 1.0 / (365.25 * 86_400.0),
            Unit::Thousands => 1000.0,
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
            Unit::Percent => "%",
            Unit::Foot => "ft",
            Unit::Mile => "mi",
            Unit::Day => "d",
            Unit::Year => "yr",
            Unit::DegreeCelsius => "°C",
            Unit::MicrogramPerCubicMetre => "µg/m³",
            Unit::Decibel => "dB",
            Unit::DecibelPerDegreeCelsius => "dB/°C",
            Unit::GramPerVehicleKilometre => "g/(veh·km)",
            Unit::MinutePerWeek => "min/week",
            Unit::PerInch => "1/in",
            Unit::PerFoot => "1/ft",
            Unit::PerYear => "1/yr",
            Unit::Kelvin => "K",
            Unit::PersonsPerVehicle => "persons/veh",
            Unit::LogRatio => "ln",
            Unit::Index => "index",
            Unit::Count => "count",
            Unit::Thousands => "thousands",
            Unit::LogRatioPerIndex => "ln/index",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_round_trip_and_hit_si() {
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-12 * b.abs().max(1.0);
        assert!(close(Unit::Percent.to_si(30.0), 0.3));
        assert!(close(Unit::Foot.to_si(1.0), 0.3048));
        assert!(close(Unit::Mile.to_si(1.0), 1609.344));
        assert!(close(Unit::Year.to_si(1.0), 31_557_600.0));
        assert!(close(Unit::MicrogramPerCubicMetre.to_si(10.0), 1e-8));
        assert!(close(Unit::DegreeCelsius.to_si(25.0), 25.0));
        assert!(close(Unit::Decibel.to_si(94.5), 94.5));
        assert!(close(Unit::GramPerVehicleKilometre.to_si(10.0), 1e-5));
        assert!(close(Unit::MinutePerWeek.to_si(10_080.0), 1.0));
        assert!(close(Unit::PerInch.to_si(0.0254), 1.0));
        assert!(close(Unit::PerFoot.to_si(0.3048), 1.0));
        assert!(close(Unit::PerYear.to_si(31_557_600.0), 1.0));
        assert!(close(Unit::Thousands.to_si(4.5), 4500.0));
        assert!(close(Unit::LogRatio.to_si(-0.12), -0.12));
        for u in [Unit::KilometrePerHour, Unit::Percent, Unit::Mile, Unit::Day, Unit::MicrogramPerCubicMetre, Unit::PerInch, Unit::PerYear]
        {
            assert!(close(u.from_si(u.to_si(7.25)), 7.25));
        }
    }

    #[test]
    fn every_schema_unit_deserializes() {
        let schema: serde_json::Value = serde_json::from_str(crate::load::SCHEMA).unwrap();
        for u in schema["$defs"]["unit"]["enum"].as_array().unwrap() {
            serde_json::from_value::<Unit>(u.clone()).unwrap_or_else(|e| panic!("{u}: {e}"));
        }
    }
}
