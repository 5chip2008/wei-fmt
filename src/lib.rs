//! Integer-only wei formatting.
//!
//! The public surface is small: parse a decimal wei string, split it into
//! ether and remainder units, then render the result without floating point.

use std::fmt;

/// Number of wei in one ether.
pub const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

/// Parse errors for decimal wei input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeiError {
    /// Input contained no digits after trimming whitespace.
    Empty,
    /// Input contained a character that is not an ASCII digit.
    InvalidDigit(char),
    /// Input did not fit in a `u128`.
    Overflow,
}

impl fmt::Display for WeiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WeiError::Empty => write!(f, "empty wei value"),
            WeiError::InvalidDigit(ch) => write!(f, "invalid digit: {ch}"),
            WeiError::Overflow => write!(f, "wei value overflows u128"),
        }
    }
}

impl std::error::Error for WeiError {}

/// Parse an unsigned decimal wei amount.
pub fn parse_wei(raw: &str) -> Result<u128, WeiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(WeiError::Empty);
    }

    let mut value: u128 = 0;
    for ch in trimmed.chars() {
        if !ch.is_ascii_digit() {
            return Err(WeiError::InvalidDigit(ch));
        }
        let digit = ch.to_digit(10).expect("ascii digit") as u128;
        value = value.checked_mul(10).ok_or(WeiError::Overflow)?;
        value = value.checked_add(digit).ok_or(WeiError::Overflow)?;
    }
    Ok(value)
}

/// Split wei into whole ether and remainder wei.
pub fn split_wei(wei: u128) -> (u128, u128) {
    (wei / WEI_PER_ETHER, wei % WEI_PER_ETHER)
}

/// Render a wei amount as an exact decimal ether string.
pub fn format_wei(wei: u128) -> String {
    let (whole, frac) = split_wei(wei);
    if frac == 0 {
        return whole.to_string();
    }

    let mut frac_text = format!("{frac:018}");
    while frac_text.ends_with('0') {
        frac_text.pop();
    }
    format!("{whole}.{frac_text}")
}

/// Parse and format in one step.
pub fn format_wei_str(raw: &str) -> Result<String, WeiError> {
    parse_wei(raw).map(format_wei)
}
