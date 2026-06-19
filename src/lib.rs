//! Size literal parsing and unit conversion.
//!
//! The parser accepts an integer or decimal value followed by an optional
//! byte unit. Decimal units use powers of 1000; binary units use powers of 1024.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

/// Byte-based units accepted in size literals and CLI output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Bytes,
    Bits,
    Kilobytes,
    Megabytes,
    Gigabytes,
    Terabytes,
    Kibibytes,
    Mebibytes,
    Gibibytes,
    Tebibytes,
}

impl Unit {
    /// Number of bytes represented by one of this unit.
    pub fn factor(self) -> u64 {
        match self {
            Unit::Bytes | Unit::Bits => 1,
            Unit::Kilobytes => 1_000,
            Unit::Megabytes => 1_000_000,
            Unit::Gigabytes => 1_000_000_000,
            Unit::Terabytes => 1_000_000_000_000,
            Unit::Kibibytes => 1_024,
            Unit::Mebibytes => 1_048_576,
            Unit::Gibibytes => 1_073_741_824,
            Unit::Tebibytes => 1_099_511_627_776,
        }
    }

    /// Canonical suffix used in output.
    pub fn suffix(self) -> &'static str {
        match self {
            Unit::Bytes => "bytes",
            Unit::Bits => "bits",
            Unit::Kilobytes => "KB",
            Unit::Megabytes => "MB",
            Unit::Gigabytes => "GB",
            Unit::Terabytes => "TB",
            Unit::Kibibytes => "KiB",
            Unit::Mebibytes => "MiB",
            Unit::Gibibytes => "GiB",
            Unit::Tebibytes => "TiB",
        }
    }

    /// Parse a CLI target name. Names are case-insensitive.
    pub fn from_cli(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "b" | "byte" | "bytes" => Some(Unit::Bytes),
            "bit" | "bits" => Some(Unit::Bits),
            "kb" | "kilobyte" | "kilobytes" => Some(Unit::Kilobytes),
            "mb" | "megabyte" | "megabytes" => Some(Unit::Megabytes),
            "gb" | "gigabyte" | "gigabytes" => Some(Unit::Gigabytes),
            "tb" | "terabyte" | "terabytes" => Some(Unit::Terabytes),
            "kib" | "kibibyte" | "kibibytes" => Some(Unit::Kibibytes),
            "mib" | "mebibyte" | "mebibytes" => Some(Unit::Mebibytes),
            "gib" | "gibibyte" | "gibibytes" => Some(Unit::Gibibytes),
            "tib" | "tebibyte" | "tebibytes" => Some(Unit::Tebibytes),
            _ => None,
        }
    }

    /// Convert a byte count into this unit, using integer division.
    pub fn from_bytes(self, bytes: u64) -> u64 {
        match self {
            Unit::Bits => bytes.saturating_mul(8),
            _ => bytes / self.factor(),
        }
    }
}

/// Error returned when a size literal cannot be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    input: String,
    reason: &'static str,
}

impl ParseError {
    fn new(input: &str, reason: &'static str) -> Self {
        Self {
            input: input.to_string(),
            reason,
        }
    }

    /// Human-readable reason for the failure.
    pub fn reason(&self) -> &'static str {
        self.reason
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "cannot parse {:?}: {}", self.input, self.reason)
    }
}

impl Error for ParseError {}

fn unit_table() -> HashMap<&'static str, u64> {
    let mut table = HashMap::new();
    table.insert("b", 1);
    table.insert("byte", 1);
    table.insert("bytes", 1);
    table.insert("kb", 1_000);
    table.insert("kilobyte", 1_000);
    table.insert("kilobytes", 1_000);
    table.insert("mb", 1_000_000);
    table.insert("megabyte", 1_000_000);
    table.insert("megabytes", 1_000_000);
    table.insert("gb", 1_000_000_000);
    table.insert("gigabyte", 1_000_000_000);
    table.insert("gigabytes", 1_000_000_000);
    table.insert("tb", 1_000_000_000_000);
    table.insert("terabyte", 1_000_000_000_000);
    table.insert("terabytes", 1_000_000_000_000);
    table.insert("kib", 1_024);
    table.insert("kibibyte", 1_024);
    table.insert("kibibytes", 1_024);
    table.insert("mib", 1_048_576);
    table.insert("mebibyte", 1_048_576);
    table.insert("mebibytes", 1_048_576);
    table.insert("gib", 1_073_741_824);
    table.insert("gibibyte", 1_073_741_824);
    table.insert("gibibytes", 1_073_741_824);
    table.insert("tib", 1_099_511_627_776);
    table.insert("tebibyte", 1_099_511_627_776);
    table.insert("tebibytes", 1_099_511_627_776);
    table
}

/// Parse a size literal such as `10MiB` or `1.5 GB` into bytes.
pub fn parse_size(input: &str) -> Result<u64, ParseError> {
    let text = input.trim();
    if text.is_empty() {
        return Err(ParseError::new(input, "empty size"));
    }

    let split_at = text
        .find(|character: char| !(character.is_ascii_digit() || character == '.'))
        .unwrap_or(text.len());
    let (number, unit_text) = text.split_at(split_at);
    if number.is_empty() {
        return Err(ParseError::new(input, "missing number"));
    }
    if number.matches('.').count() > 1 {
        return Err(ParseError::new(input, "invalid number"));
    }

    let (whole_text, fraction_text) = match number.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (number, ""),
    };
    if whole_text.is_empty() && fraction_text.is_empty() {
        return Err(ParseError::new(input, "missing digits"));
    }
    if !whole_text.chars().all(|character| character.is_ascii_digit())
        || !fraction_text
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return Err(ParseError::new(input, "invalid number"));
    }
    if fraction_text.len() > 9 {
        return Err(ParseError::new(input, "too many fractional digits"));
    }

    let whole = if whole_text.is_empty() {
        0
    } else {
        whole_text
            .parse::<u128>()
            .map_err(|_| ParseError::new(input, "invalid number"))?
    };
    let fraction = if fraction_text.is_empty() {
        0
    } else {
        fraction_text
            .parse::<u128>()
            .map_err(|_| ParseError::new(input, "invalid number"))?
    };
    let scale = 10u128
        .checked_pow(fraction_text.len() as u32)
        .ok_or_else(|| ParseError::new(input, "too many fractional digits"))?;

    let factor = if unit_text.trim().is_empty() {
        1u128
    } else {
        let key = unit_text.trim().to_ascii_lowercase();
        let table = unit_table();
        *table
            .get(key.as_str())
            .ok_or_else(|| ParseError::new(input, "unknown unit"))? as u128
    };

    let scaled_fraction = fraction
        .checked_mul(factor)
        .ok_or_else(|| ParseError::new(input, "size overflow"))?
        / scale;
    let bytes = whole
        .checked_mul(factor)
        .and_then(|value| value.checked_add(scaled_fraction))
        .ok_or_else(|| ParseError::new(input, "size overflow"))?;
    if bytes > u64::MAX as u128 {
        return Err(ParseError::new(input, "size too large"));
    }
    Ok(bytes as u64)
}
