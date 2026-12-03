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
    #[serde(rename = "mph")]
    MilePerHour,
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
    /// A count per 1,000 sq ft of gross floor area, as an ITE trip rate; SI per m² of GFA.
    #[serde(rename = "1/(1000 ft^2 GFA)")]
    PerThousandSquareFeetGfa,
    /// A count per 1,000 sq ft of gross leasable area; SI per m² of GLA. Kept apart from GFA,
    /// since a rate per one area applied to the other is a wrong figure with no error.
    #[serde(rename = "1/(1000 ft^2 GLA)")]
    PerThousandSquareFeetGla,
    /// A count per dwelling unit, held as stated.
    #[serde(rename = "1/dwelling")]
    PerDwellingUnit,
    #[serde(rename = "ft^2")]
    SquareFoot,
    /// The international acre, 43,560 sq ft.
    #[serde(rename = "acre")]
    Acre,
    #[serde(rename = "min")]
    Minute,
    /// Hours a day, as a share of the day.
    #[serde(rename = "h/d")]
    HourPerDay,
    /// A choice coefficient per minute, as on a travel time; SI per second.
    #[serde(rename = "1/min")]
    PerMinute,
    /// A coefficient per minute per mile, as on out-of-vehicle time over distance; SI per (s/m).
    #[serde(rename = "1/(min/mi)")]
    PerMinutePerMile,
    /// A coefficient per vehicle per worker, held as stated.
    #[serde(rename = "1/(veh/worker)")]
    PerVehiclePerWorker,
    /// A coefficient per employee per acre of the zone's commercial and industrial land, as Model
    /// 26W's on work-zone employment density; SI per (employees per m² of that land). The acre is
    /// net, the land in that use and not the zone's whole area, so the unit is kept apart from any
    /// density over a whole area: no factor turns one into the other.
    #[serde(rename = "1/(employees/commercial-industrial acre)")]
    PerEmployeePerCommercialAcre,
    /// A coefficient on a cost over an income, in cents per 1,000 dollars of the same year's
    /// money, so no price year is carried; SI per unit ratio. A ratio of two years' money is not
    /// this unit.
    #[serde(rename = "1/(cents/1000 dollars)")]
    PerCentsPerThousandDollars,
    /// A coefficient per km/h, as a speed correction's slope; SI per (m/s).
    #[serde(rename = "1/(km/h)")]
    PerKilometrePerHour,
    /// A coefficient per thousand US dollars of 1990, as on an income; converted to per 1990
    /// dollar, never to another year's. The year is part of the unit: the engine holds no price
    /// index, so a dollar of another year is another unit, listed only when a corpus holds one.
    #[serde(rename = "1/(1000 USD1990)")]
    PerThousandUsd1990,
    /// A count or a coefficient per metre, as on a distance; already SI.
    #[serde(rename = "1/m")]
    PerMetre,
    /// A flow of vehicles; SI veh/s.
    #[serde(rename = "veh/h")]
    VehiclesPerHour,
    /// A rate per hour and kilometre, as lane changes per hour over a kilometre of road; SI per
    /// second and metre.
    #[serde(rename = "1/(h*km)")]
    PerHourKilometre,
    /// A rate a kilometre a year, as a water main's breaks; SI per metre and second.
    #[serde(rename = "1/(km*yr)")]
    PerKilometreYear,
    /// A potential per unit mass, as the social force model's repulsion strengths; already SI.
    #[serde(rename = "m^2/s^2")]
    SquareMetrePerSecondSquared,
    /// An area, or a potential per unit mass times a time squared, as the time-to-collision
    /// power law's interaction strength read by the engine; already SI.
    #[serde(rename = "m^2")]
    SquareMetre,
    /// 100 cubic feet, as of water an account uses; SI m³.
    #[serde(rename = "CCF")]
    HundredCubicFeet,
    /// An angle in degrees; SI radians.
    #[serde(rename = "deg")]
    Degree,
    /// The Julian month, a twelfth of the Julian year.
    #[serde(rename = "mo")]
    Month,
    /// A rate in percent a year, as a loan's interest; SI per second.
    #[serde(rename = "%/yr")]
    PercentPerYear,
    /// Money alone, in thousands of US dollars of 1990, as a household's income; converted to
    /// 1990 dollars and never to another year's, the year part of the unit as in
    /// [`PerThousandUsd1990`](Self::PerThousandUsd1990).
    #[serde(rename = "1000 USD1990")]
    ThousandUsd1990,
    /// Vehicles a worker, as a household's; held as stated, the measure
    /// [`PerVehiclePerWorker`](Self::PerVehiclePerWorker) multiplies.
    #[serde(rename = "veh/worker")]
    VehiclePerWorker,
    /// Money over a distance, in 1990 cents a mile, as a car's running cost; converted to 1990
    /// dollars a metre, never to another year's.
    #[serde(rename = "cents1990/mi")]
    Cents1990PerMile,
    /// Money a trip, in 1990 cents, as the part of a car's cost each trip pays whatever its
    /// length; converted to 1990 dollars a trip, never to another year's.
    #[serde(rename = "cents1990/trip")]
    Cents1990PerTrip,
    /// A lane-mile of street, as the lane-miles a city maintains; SI lane-metres.
    #[serde(rename = "lane-mi")]
    LaneMile,
    /// A thickness in inches, as a pavement layer's or HERS Table 4-9's thickness after
    /// improvement, the measure [`PerInch`](Self::PerInch) multiplies; SI m.
    #[serde(rename = "in")]
    Inch,
    /// A pressure or modulus in pounds-force a square inch, as a subgrade's resilient modulus the
    /// AASHTO 1993 equation takes; SI Pa.
    #[serde(rename = "psi")]
    Psi,
    /// A speed in feet a second, as the MUTCD states a pedestrian clearance walking speed; SI m/s.
    #[serde(rename = "ft/s")]
    FootPerSecond,
    /// Employees per acre of a zone's commercial and industrial land, net, the measure
    /// [`PerEmployeePerCommercialAcre`](Self::PerEmployeePerCommercialAcre) multiplies; SI
    /// employees per m² of that land.
    #[serde(rename = "employees/commercial-industrial acre")]
    EmployeePerCommercialAcre,
}

/// What a cost is per, in the pack's spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Per {
    /// A lane-mile of a layer an inch thick.
    LaneMileInch,
    LaneMile,
    Foot,
    Mile,
    /// One dwelling; a count, so never converted.
    Dwelling,
    /// A square foot of floor.
    SquareFoot,
}

impl Per {
    const ALL: [(Per, &'static str); 6] = [
        (Per::LaneMileInch, "lane-mi*in"),
        (Per::LaneMile, "lane-mi"),
        (Per::Foot, "ft"),
        (Per::Mile, "mi"),
        (Per::Dwelling, "dwelling"),
        (Per::SquareFoot, "ft^2"),
    ];

    /// Its SI measure in its own: lane-m·m, lane-m, m, a dwelling or m².
    fn si(self) -> f64 {
        match self {
            Per::LaneMileInch => 1609.344 * 0.0254,
            Per::LaneMile | Per::Mile => 1609.344,
            Per::Foot => 0.3048,
            Per::Dwelling => 1.0,
            Per::SquareFoot => 0.3048 * 0.3048,
        }
    }
}

/// Money in one year's US dollars over what it is per, as `USD2002/lane-mi*in` or
/// `1000 USD2008/lane-mi`. The year is never converted: the engine holds no price index, so
/// dollars of different years are different units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoneyUnit {
    pub thousands: bool,
    pub year: u16,
    pub per: Per,
}

impl MoneyUnit {
    /// The value in dollars of [`year`](Self::year) per the SI measure of its `per`: per
    /// lane-metre-metre, per lane-metre, per metre, per dwelling or per square metre.
    pub fn to_si(self, v: f64) -> f64 {
        v * if self.thousands { 1000.0 } else { 1.0 } / self.per.si()
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        let bad = || {
            format!(
                "{s:?} is not a money unit: USD and a year, optionally in thousands, over lane-mi*in, lane-mi, ft, mi, dwelling or ft^2"
            )
        };
        let (thousands, rest) = match s.strip_prefix("1000 ") {
            Some(r) => (true, r),
            None => (false, s),
        };
        let (money, per) = rest.split_once('/').ok_or_else(bad)?;
        let year = money.strip_prefix("USD").filter(|y| y.len() == 4).and_then(|y| y.parse().ok()).ok_or_else(bad)?;
        let per = Per::ALL.iter().find(|(_, p)| *p == per).map(|&(p, _)| p).ok_or_else(bad)?;
        Ok(MoneyUnit { thousands, year, per })
    }
}

impl std::fmt::Display for MoneyUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let per = Per::ALL.iter().find(|(p, _)| *p == self.per).map_or("", |&(_, s)| s);
        write!(f, "{}USD{}/{per}", if self.thousands { "1000 " } else { "" }, self.year)
    }
}

impl Serialize for MoneyUnit {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for MoneyUnit {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        MoneyUnit::parse(&String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// A stock of money in one year's US dollars, optionally in thousands, per nothing: `USD2025`,
/// `1000 USD2025`. A balance as it stands at a date, as a debt outstanding, read in that year's
/// dollars. The year is never converted, as [`MoneyUnit`]'s is not; a sum a contract fixes for a
/// later year has no price year and is not one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoneyStock {
    pub thousands: bool,
    pub year: u16,
}

impl MoneyStock {
    /// The value in dollars of [`year`](Self::year).
    pub fn to_si(self, v: f64) -> f64 {
        v * if self.thousands { 1000.0 } else { 1.0 }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        let (thousands, rest) = match s.strip_prefix("1000 ") {
            Some(r) => (true, r),
            None => (false, s),
        };
        let year = rest
            .strip_prefix("USD")
            .filter(|y| y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|y| y.parse().ok())
            .ok_or_else(|| format!("{s:?} is not a stock of money: USD and a year, optionally in thousands"))?;
        Ok(MoneyStock { thousands, year })
    }
}

impl std::fmt::Display for MoneyStock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}USD{}", if self.thousands { "1000 " } else { "" }, self.year)
    }
}

/// What a revenue rate is per, in the pack's spelling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatePer {
    /// One account a month; no SI measure, so never converted.
    AccountMonth,
    /// 100 cubic feet of water.
    Ccf,
    /// 100 dollars of assessed value: an ad-valorem rate, a ratio.
    HundredDollars,
}

/// A revenue rate in the unit the source prints, as `USD2025/account*month`, `USD2025/CCF` or
/// `USD/100 USD`. A dated rate's year is never converted; an ad-valorem rate has none, being a
/// ratio of dollars to dollars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevenueUnit {
    pub year: Option<u16>,
    pub per: RatePer,
}

/// 100 ft³ in m³, exact.
const CCF: f64 = 100.0 * 0.3048 * 0.3048 * 0.3048;

impl RevenueUnit {
    /// The rate in dollars of [`year`](Self::year) per account a month, per m³, or, for an
    /// ad-valorem rate, dollars per dollar.
    pub fn to_si(self, v: f64) -> f64 {
        match self.per {
            RatePer::AccountMonth => v,
            RatePer::Ccf => v / CCF,
            RatePer::HundredDollars => v / 100.0,
        }
    }

    /// A quantity of what the rate is per, as a block's bound, in SI: accounts a month, m³ or
    /// dollars.
    pub fn quantity_to_si(self, q: f64) -> f64 {
        match self.per {
            RatePer::AccountMonth => q,
            RatePer::Ccf => q * CCF,
            RatePer::HundredDollars => q * 100.0,
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        if s == "USD/100 USD" {
            return Ok(RevenueUnit { year: None, per: RatePer::HundredDollars });
        }
        let bad = || format!("{s:?} is not a revenue unit: USD and a year over account*month or CCF, or USD/100 USD");
        let (money, per) = s.split_once('/').ok_or_else(bad)?;
        let year = money.strip_prefix("USD").filter(|y| y.len() == 4).and_then(|y| y.parse().ok()).ok_or_else(bad)?;
        let per = match per {
            "account*month" => RatePer::AccountMonth,
            "CCF" => RatePer::Ccf,
            _ => return Err(bad()),
        };
        Ok(RevenueUnit { year: Some(year), per })
    }
}

impl std::fmt::Display for RevenueUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.year, self.per) {
            (_, RatePer::HundredDollars) => write!(f, "USD/100 USD"),
            (y, RatePer::AccountMonth) => write!(f, "USD{}/account*month", y.unwrap_or(0)),
            (y, RatePer::Ccf) => write!(f, "USD{}/CCF", y.unwrap_or(0)),
        }
    }
}

impl Serialize for RevenueUnit {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for RevenueUnit {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        RevenueUnit::parse(&String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// 0.3048² m², exact.
const SQUARE_FOOT: f64 = 0.092_903_04;

/// The pound-force a square inch in pascals: 4.448 221 615 260 5 N over 0.0254² m², exact.
const PSI: f64 = 4.448_221_615_260_5 / (0.0254 * 0.0254);

impl Unit {
    fn factor(self) -> f64 {
        match self {
            Unit::KilometrePerHour => 1.0 / 3.6,
            Unit::Percent => 0.01,
            Unit::Foot => 0.3048,
            Unit::Mile | Unit::LaneMile => 1609.344,
            Unit::MilePerHour => 1609.344 / 3600.0,
            Unit::Day => 86_400.0,
            Unit::Year => 365.25 * 86_400.0,
            Unit::MicrogramPerCubicMetre => 1e-9,
            Unit::GramPerVehicleKilometre => 1e-6,
            Unit::MinutePerWeek => 60.0 / (7.0 * 86_400.0),
            Unit::PerInch => 1.0 / 0.0254,
            Unit::PerFoot => 1.0 / 0.3048,
            Unit::PerYear => 1.0 / (365.25 * 86_400.0),
            Unit::Thousands => 1000.0,
            Unit::PerThousandSquareFeetGfa | Unit::PerThousandSquareFeetGla => 1.0 / (1000.0 * SQUARE_FOOT),
            Unit::SquareFoot => SQUARE_FOOT,
            Unit::Acre => 43_560.0 * SQUARE_FOOT,
            Unit::Minute => 60.0,
            Unit::HourPerDay => 1.0 / 24.0,
            Unit::PerMinute => 1.0 / 60.0,
            Unit::PerMinutePerMile => 1609.344 / 60.0,
            Unit::PerEmployeePerCommercialAcre => 43_560.0 * SQUARE_FOOT,
            Unit::EmployeePerCommercialAcre => 1.0 / (43_560.0 * SQUARE_FOOT),
            Unit::PerCentsPerThousandDollars => 1e5,
            Unit::PerKilometrePerHour => 3.6,
            Unit::PerThousandUsd1990 => 1e-3,
            Unit::ThousandUsd1990 => 1000.0,
            Unit::Cents1990PerMile => 0.01 / 1609.344,
            Unit::Cents1990PerTrip => 0.01,
            Unit::VehiclesPerHour => 1.0 / 3600.0,
            Unit::PerHourKilometre => 1.0 / 3.6e6,
            Unit::PerKilometreYear => 1.0 / (1000.0 * 365.25 * 86_400.0),
            Unit::Degree => std::f64::consts::PI / 180.0,
            Unit::Month => 365.25 * 86_400.0 / 12.0,
            Unit::PercentPerYear => 0.01 / (365.25 * 86_400.0),
            Unit::HundredCubicFeet => CCF,
            Unit::Inch => 0.0254,
            Unit::Psi => PSI,
            Unit::FootPerSecond => 0.3048,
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
            Unit::MilePerHour => "mph",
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
            Unit::PerThousandSquareFeetGfa => "1/(1000 ft² GFA)",
            Unit::PerThousandSquareFeetGla => "1/(1000 ft² GLA)",
            Unit::PerDwellingUnit => "1/dwelling",
            Unit::SquareFoot => "ft²",
            Unit::Acre => "acre",
            Unit::Minute => "min",
            Unit::HourPerDay => "h/d",
            Unit::PerMinute => "1/min",
            Unit::PerMinutePerMile => "1/(min/mi)",
            Unit::PerVehiclePerWorker => "1/(veh/worker)",
            Unit::PerEmployeePerCommercialAcre => "1/(employees/commercial-industrial acre)",
            Unit::PerCentsPerThousandDollars => "1/(¢/1000 $)",
            Unit::PerKilometrePerHour => "1/(km/h)",
            Unit::PerThousandUsd1990 => "1/(1000 1990 US$)",
            Unit::PerMetre => "1/m",
            Unit::VehiclesPerHour => "veh/h",
            Unit::PerHourKilometre => "1/(h·km)",
            Unit::PerKilometreYear => "1/(km·yr)",
            Unit::SquareMetrePerSecondSquared => "m²/s²",
            Unit::SquareMetre => "m²",
            Unit::HundredCubicFeet => "CCF",
            Unit::Degree => "°",
            Unit::Month => "mo",
            Unit::PercentPerYear => "%/yr",
            Unit::ThousandUsd1990 => "1000 1990 US$",
            Unit::VehiclePerWorker => "veh/worker",
            Unit::Cents1990PerMile => "1990 ¢/mi",
            Unit::Cents1990PerTrip => "1990 ¢/trip",
            Unit::LaneMile => "lane-mi",
            Unit::Inch => "in",
            Unit::Psi => "psi",
            Unit::FootPerSecond => "ft/s",
            Unit::EmployeePerCommercialAcre => "employees/commercial-industrial acre",
        }
    }
}

/// The unit of a design point a rate's source prints beside the rate: the line's own rate unit
/// (a part of the rate, a portion earmarked, a cap), a listed [`Unit`] (a use in CCF, a share in
/// %, a stock in lane-mi), dated money per what it is per (a ceiling in `USD2025/lane-mi`) or a
/// dated stock of money (a debt outstanding in `USD2025`). Spelled as the source spells it; a
/// unit none of the four parse is a pack error. A listed unit is tried before a stock, so
/// `1000 USD1990`, a household's income on the list, stays the listed unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PointUnit {
    Rate(RevenueUnit),
    Quantity(Unit),
    Money(MoneyUnit),
    Stock(MoneyStock),
}

impl PointUnit {
    pub fn parse(s: &str) -> Result<Self, String> {
        if let Ok(u) = RevenueUnit::parse(s) {
            return Ok(PointUnit::Rate(u));
        }
        if let Ok(u) = MoneyUnit::parse(s) {
            return Ok(PointUnit::Money(u));
        }
        if let Ok(u) = serde_json::from_value::<Unit>(serde_json::Value::String(s.to_owned())) {
            return Ok(PointUnit::Quantity(u));
        }
        MoneyStock::parse(s).map(PointUnit::Stock).map_err(|_| {
            format!("{s:?} is not a design point's unit: a revenue unit, a money unit, a unit on the schema's list or a stock of money")
        })
    }

    /// The value in SI, as the unit it is converts: dollars per SI measure of a rate or of
    /// money, or the listed unit's SI.
    pub fn to_si(self, v: f64) -> f64 {
        match self {
            PointUnit::Rate(u) => u.to_si(v),
            PointUnit::Quantity(u) => u.to_si(v),
            PointUnit::Money(u) => u.to_si(v),
            PointUnit::Stock(u) => u.to_si(v),
        }
    }

    /// The year the unit carries, if its money is dated.
    pub fn year(self) -> Option<u16> {
        match self {
            PointUnit::Rate(u) => u.year,
            PointUnit::Money(u) => Some(u.year),
            PointUnit::Stock(u) => Some(u.year),
            PointUnit::Quantity(_) => None,
        }
    }
}

impl std::fmt::Display for PointUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PointUnit::Rate(u) => u.fmt(f),
            PointUnit::Money(u) => u.fmt(f),
            PointUnit::Stock(u) => u.fmt(f),
            PointUnit::Quantity(u) => {
                let s = serde_json::to_value(u).map_err(|_| std::fmt::Error)?;
                f.write_str(s.as_str().unwrap_or_default())
            }
        }
    }
}

impl Serialize for PointUnit {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for PointUnit {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        PointUnit::parse(&String::deserialize(d)?).map_err(serde::de::Error::custom)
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
        assert!(close(Unit::MilePerHour.to_si(1.0), 0.447_04));
        assert!(close(Unit::Year.to_si(1.0), 31_557_600.0));
        assert!(close(Unit::MicrogramPerCubicMetre.to_si(10.0), 1e-8));
        assert!(close(Unit::DegreeCelsius.to_si(25.0), 25.0));
        assert!(close(Unit::Decibel.to_si(94.5), 94.5));
        assert!(close(Unit::GramPerVehicleKilometre.to_si(10.0), 1e-5));
        assert!(close(Unit::MinutePerWeek.to_si(10_080.0), 1.0));
        assert!(close(Unit::PerInch.to_si(0.0254), 1.0));
        // Eq. 4.1's 0.75 an inch over Table 4-9's 4 inches is 3 in either unit system.
        assert!(close(Unit::Inch.to_si(1.5), 0.0381));
        assert!(close(Unit::Psi.to_si(1.0), 6_894.757_293_168_362));
        assert!(close(Unit::Psi.from_si(Unit::Psi.to_si(3800.0)), 3800.0));
        // The MUTCD's 3.5 ft/s clearance speed, "about 1.07 m/s" in its node, is 1.0668 exactly.
        assert!(close(Unit::FootPerSecond.to_si(3.5), 1.0668));
        assert!(close(Unit::FootPerSecond.from_si(Unit::MilePerHour.to_si(15.0)), 22.0));
        assert!(close(Unit::PerInch.to_si(0.75) * Unit::Inch.to_si(4.0), 0.75 * 4.0));
        assert!(close(Unit::PerFoot.to_si(0.3048), 1.0));
        assert!(close(Unit::PerYear.to_si(31_557_600.0), 1.0));
        assert!(close(Unit::Thousands.to_si(4.5), 4500.0));
        assert!(close(Unit::LogRatio.to_si(-0.12), -0.12));
        assert!(close(Unit::PerThousandSquareFeetGfa.to_si(92.903_04), 1.0));
        assert!(close(Unit::PerThousandSquareFeetGla.to_si(92.903_04), 1.0));
        assert!(close(Unit::PerDwellingUnit.to_si(9.43), 9.43));
        assert!(close(Unit::SquareFoot.to_si(100_000.0), 9290.304));
        assert!(close(Unit::Acre.to_si(1.0), 4_046.856_422_4));
        assert!(close(Unit::Minute.to_si(15.0), 900.0));
        assert!(close(Unit::HourPerDay.to_si(6.0), 0.25));
        // A coefficient times its measure is the same utility in either unit system.
        assert!(close(Unit::PerMinute.to_si(-0.0149) * Unit::Minute.to_si(20.0), -0.0149 * 20.0));
        let min_per_mi_si = 60.0 / 1609.344;
        assert!(close(Unit::PerMinutePerMile.to_si(-0.113) * 4.0 * min_per_mi_si, -0.113 * 4.0));
        // Model 26W's transit term at the estimation data's median, 24 employees an acre of
        // commercial and industrial land, is the same utility in either unit system.
        assert!(close(Unit::PerEmployeePerCommercialAcre.to_si(0.0023) * Unit::EmployeePerCommercialAcre.to_si(24.0), 0.0023 * 24.0));
        assert!(close(Unit::EmployeePerCommercialAcre.to_si(1.0) * Unit::Acre.to_si(1.0), 1.0));
        assert!(close(Unit::PerCentsPerThousandDollars.to_si(-0.0336) * 50.0 * 1e-5, -0.0336 * 50.0));
        assert!(close(Unit::PerKilometrePerHour.to_si(-0.027) * Unit::KilometrePerHour.to_si(72.0), -0.027 * 72.0));
        assert!(close(Unit::PerVehiclePerWorker.to_si(-0.7), -0.7));
        assert!(close(Unit::PerThousandUsd1990.to_si(-0.004) * 60_000.0, -0.004 * 60.0));
        // Money alone and money over a distance or a trip keep 1990 and convert the rest.
        assert!(close(Unit::ThousandUsd1990.to_si(55.0), 55_000.0));
        assert!(close(Unit::PerThousandUsd1990.to_si(-0.004) * Unit::ThousandUsd1990.to_si(55.0), -0.004 * 55.0));
        assert!(close(Unit::VehiclePerWorker.to_si(1.0), 1.0));
        assert!(close(Unit::PerVehiclePerWorker.to_si(-0.7) * Unit::VehiclePerWorker.to_si(1.33), -0.7 * 1.33));
        assert!(close(Unit::Cents1990PerMile.to_si(9.19) * Unit::Mile.to_si(7.67), 0.0919 * 7.67));
        assert!(close(Unit::Cents1990PerTrip.to_si(6.2), 0.062));
        assert!(close(Unit::PerMetre.to_si(0.057) * Unit::Metre.to_si(30.0), 0.057 * 30.0));
        assert!(close(Unit::VehiclesPerHour.to_si(1800.0), 0.5));
        // 1,100 lane changes an hour over a kilometre is the same count over 1,000 m in 3,600 s.
        assert!(close(Unit::PerHourKilometre.to_si(1100.0) * 3600.0 * 1000.0, 1100.0));
        assert!(close(Unit::PerKilometreYear.to_si(0.02) * 1000.0 * 31_557_600.0, 0.02));
        assert!(close(Unit::SquareMetrePerSecondSquared.to_si(2.1), 2.1));
        assert!(close(Unit::Degree.to_si(180.0), std::f64::consts::PI));
        assert!(close(Unit::Month.to_si(12.0), Unit::Year.to_si(1.0)));
        assert!(close(Unit::PercentPerYear.to_si(8.0), Unit::PerYear.to_si(0.08)));
        // A debt outstanding is dollars of its year, in thousands or not, and per nothing.
        assert_eq!(PointUnit::parse("USD2025"), Ok(PointUnit::Stock(MoneyStock { thousands: false, year: 2025 })));
        assert!(close(PointUnit::parse("1000 USD2025").unwrap().to_si(826_890.0), 826_890_000.0));
        assert_eq!(PointUnit::parse("1000 USD2025").unwrap().year(), Some(2025));
        assert_eq!(PointUnit::parse("1000 USD1990"), Ok(PointUnit::Quantity(Unit::ThousandUsd1990)));
        assert_eq!(PointUnit::parse("USD2025").unwrap().to_string(), "USD2025");
        assert!(PointUnit::parse("USD").is_err() && PointUnit::parse("USD25").is_err() && PointUnit::parse("USD2025/yr").is_err());
        for u in [
            Unit::KilometrePerHour,
            Unit::Percent,
            Unit::Mile,
            Unit::MilePerHour,
            Unit::Day,
            Unit::MicrogramPerCubicMetre,
            Unit::PerInch,
            Unit::Psi,
            Unit::FootPerSecond,
            Unit::PerYear,
            Unit::PerThousandSquareFeetGfa,
            Unit::Acre,
            Unit::HourPerDay,
            Unit::PerMinute,
            Unit::PerMinutePerMile,
            Unit::Degree,
            Unit::PerEmployeePerCommercialAcre,
            Unit::EmployeePerCommercialAcre,
            Unit::PerCentsPerThousandDollars,
            Unit::PerKilometrePerHour,
            Unit::PerThousandUsd1990,
            Unit::VehiclesPerHour,
            Unit::PerHourKilometre,
            Unit::PerKilometreYear,
            Unit::Month,
            Unit::PercentPerYear,
            Unit::ThousandUsd1990,
            Unit::VehiclePerWorker,
            Unit::Cents1990PerMile,
            Unit::Cents1990PerTrip,
            Unit::Inch,
        ] {
            assert!(close(u.from_si(u.to_si(7.25)), 7.25));
        }
    }

    #[test]
    fn money_keeps_its_year_and_converts_what_it_is_per() {
        let u = MoneyUnit::parse("USD2002/lane-mi*in").unwrap();
        assert_eq!((u.thousands, u.year, u.per), (false, 2002, Per::LaneMileInch));
        assert!((u.to_si(14_250.0) - 14_250.0 / (1609.344 * 0.0254)).abs() < 1e-9);
        let k = MoneyUnit::parse("1000 USD2008/lane-mi").unwrap();
        assert!((k.to_si(1.609_344) - 1.0).abs() < 1e-12);
        assert!((MoneyUnit::parse("USD2023/ft").unwrap().to_si(0.3048) - 1.0).abs() < 1e-12);
        assert!((MoneyUnit::parse("USD2024/ft^2").unwrap().to_si(0.3048 * 0.3048) - 1.0).abs() < 1e-12);
        assert_eq!(MoneyUnit::parse("USD2024/dwelling").unwrap().to_si(305_370.0), 305_370.0);
        for s in ["USD2002/lane-mi*in", "1000 USD2008/lane-mi", "USD1982/ft", "USD2018/mi", "USD2024/dwelling", "USD2024/ft^2"] {
            assert_eq!(MoneyUnit::parse(s).unwrap().to_string(), s);
        }
        for s in ["USD2002", "EUR2002/ft", "USD02/ft", "100 USD2002/ft", "USD2002/km", "USD2024/ft2", "USD2024/m^2"] {
            assert!(MoneyUnit::parse(s).is_err(), "{s}");
        }
    }

    #[test]
    fn a_revenue_rate_keeps_its_year_and_converts_only_what_it_is_per() {
        let u = RevenueUnit::parse("USD2025/CCF").unwrap();
        assert_eq!((u.year, u.per), (Some(2025), RatePer::Ccf));
        assert!((u.to_si(2.28) * u.quantity_to_si(1.0) - 2.28).abs() < 1e-12);
        assert!((u.quantity_to_si(1.0) - 2.8316846592).abs() < 1e-12);
        let t = RevenueUnit::parse("USD/100 USD").unwrap();
        assert_eq!(t.year, None);
        assert!((t.to_si(0.6725) - 0.006725).abs() < 1e-15);
        assert_eq!(RevenueUnit::parse("USD2025/account*month").unwrap().to_si(13.75), 13.75);
        for s in ["USD2025/CCF", "USD2025/account*month", "USD/100 USD"] {
            assert_eq!(RevenueUnit::parse(s).unwrap().to_string(), s);
        }
        for s in ["USD/CCF", "USD2025/kgal", "USD2025/100 USD", "EUR2025/CCF"] {
            assert!(RevenueUnit::parse(s).is_err(), "{s}");
        }
    }

    #[test]
    fn a_design_point_s_unit_is_a_rate_s_a_listed_one_dated_money_or_a_dated_stock_and_a_lane_mile_is_1609_344_lane_metres() {
        assert_eq!(PointUnit::parse("USD/100 USD").unwrap(), PointUnit::Rate(RevenueUnit::parse("USD/100 USD").unwrap()));
        assert_eq!(PointUnit::parse("CCF").unwrap(), PointUnit::Quantity(Unit::HundredCubicFeet));
        assert_eq!(PointUnit::parse("lane-mi").unwrap(), PointUnit::Quantity(Unit::LaneMile));
        assert_eq!(PointUnit::parse("USD2025/lane-mi").unwrap(), PointUnit::Money(MoneyUnit::parse("USD2025/lane-mi").unwrap()));
        for s in ["USD/100 USD", "%", "CCF", "lane-mi", "USD2025/lane-mi", "1000 USD2025/lane-mi", "USD2025/CCF", "USD2025", "1000 USD2025"]
        {
            assert_eq!(PointUnit::parse(s).unwrap().to_string(), s);
        }
        // Dollars alone, dated, are a stock of money; undated, they are no unit.
        for s in ["USD", "lane-miles", "USD25", "percent"] {
            assert!(PointUnit::parse(s).is_err(), "{s}");
        }
        assert_eq!(PointUnit::parse("lane-mi").unwrap().year(), None);
        assert_eq!(PointUnit::parse("USD2025/lane-mi").unwrap().year(), Some(2025));
        assert_eq!(PointUnit::parse("USD/100 USD").unwrap().year(), None);
        assert!((Unit::LaneMile.to_si(8622.0) - 8622.0 * 1609.344).abs() < 1e-6);
        assert!((PointUnit::parse("USD/100 USD").unwrap().to_si(1.90) - 0.019).abs() < 1e-15);
        assert!((PointUnit::parse("USD2025/lane-mi").unwrap().to_si(10_000.0) * 1609.344 - 10_000.0).abs() < 1e-9);
    }

    #[test]
    fn every_schema_unit_deserializes() {
        let schema: serde_json::Value = serde_json::from_str(crate::load::SCHEMA).unwrap();
        for u in schema["$defs"]["unit"]["enum"].as_array().unwrap() {
            serde_json::from_value::<Unit>(u.clone()).unwrap_or_else(|e| panic!("{u}: {e}"));
        }
    }
}
