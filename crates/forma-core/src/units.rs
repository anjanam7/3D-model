//! Length unit used to *label* model coordinates (blueprints and other human-facing output).
//!
//! Forma geometry is unit-agnostic: a coordinate of `85` is `85` whatever the unit. The unit is
//! metadata that says how to read the numbers. It defaults to metres, which matches the
//! documented "Z-up meters" convention and the unit the `.3mf` / `.step` writers declare.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LengthUnit {
    Millimeter,
    Centimeter,
    #[default]
    Meter,
    Inch,
    Foot,
}

impl LengthUnit {
    /// Parse a unit name such as `mm`, `millimetres`, `cm`, `m`, `meter`, `in`, `inch`, `ft`.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_lowercase().as_str() {
            "mm" | "millimeter" | "millimeters" | "millimetre" | "millimetres" => Ok(Self::Millimeter),
            "cm" | "centimeter" | "centimeters" | "centimetre" | "centimetres" => Ok(Self::Centimeter),
            "m" | "meter" | "meters" | "metre" | "metres" => Ok(Self::Meter),
            "in" | "inch" | "inches" | "\"" => Ok(Self::Inch),
            "ft" | "foot" | "feet" | "'" => Ok(Self::Foot),
            other => Err(format!("unknown unit '{other}' (use mm, cm, m, in or ft)")),
        }
    }

    /// Short label printed after a length, e.g. `mm`.
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Millimeter => "mm",
            Self::Centimeter => "cm",
            Self::Meter => "m",
            Self::Inch => "in",
            Self::Foot => "ft",
        }
    }

    /// Decimal places that are meaningful for a length in this unit (0.01 mm, 0.001 cm, ...).
    fn length_decimals(self) -> usize {
        match self {
            Self::Millimeter => 2,
            Self::Centimeter | Self::Inch => 3,
            Self::Meter | Self::Foot => 4,
        }
    }

    fn volume_decimals(self) -> usize {
        match self {
            Self::Millimeter => 1,
            Self::Centimeter | Self::Inch => 2,
            Self::Meter | Self::Foot => 4,
        }
    }

    /// Format a length without the unit suffix, with trailing zeros trimmed (`85`, `56.5`, `2.75`).
    pub fn fmt_len(self, v: f64) -> String {
        trim_decimals(v, self.length_decimals())
    }

    /// Format a length with the unit suffix (`85 mm`).
    pub fn fmt_len_unit(self, v: f64) -> String {
        format!("{} {}", self.fmt_len(v), self.suffix())
    }

    /// Format a volume with the cubed unit suffix (`21350.5 mm^3`).
    pub fn fmt_volume_unit(self, v: f64) -> String {
        format!("{} {}^3", trim_decimals(v, self.volume_decimals()), self.suffix())
    }
}

impl fmt::Display for LengthUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.suffix())
    }
}

fn trim_decimals(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" { "0".into() } else { s }
}
