use weifmt::{format_wei, format_wei_str, parse_wei, split_wei, WeiError, WEI_PER_ETHER};

#[test]
fn parses_plain_digits() {
    assert_eq!(parse_wei("1234500000000000000").unwrap(), 1_234_500_000_000_000_000);
}

#[test]
fn parses_trimmed_input() {
    assert_eq!(parse_wei("  42  ").unwrap(), 42);
}

#[test]
fn rejects_empty_input() {
    assert_eq!(parse_wei("   "), Err(WeiError::Empty));
}

#[test]
fn rejects_non_digits() {
    assert_eq!(parse_wei("12x"), Err(WeiError::InvalidDigit('x')));
}

#[test]
fn rejects_overflow() {
    let too_big = "340282366920938463463374607431768211456";
    assert_eq!(parse_wei(too_big), Err(WeiError::Overflow));
}

#[test]
fn splits_whole_and_fraction() {
    assert_eq!(split_wei(1_234_500_000_000_000_001), (1, 234_500_000_000_000_001));
}

#[test]
fn formats_whole_ether() {
    assert_eq!(format_wei(WEI_PER_ETHER), "1");
    assert_eq!(format_wei(5 * WEI_PER_ETHER), "5");
}

#[test]
fn formats_fractional_ether() {
    assert_eq!(format_wei(1_234_500_000_000_000_000), "1.2345");
}

#[test]
fn keeps_small_fractions() {
    assert_eq!(format_wei(1_000_000_000_000_000_001), "1.000000000000000001");
}

#[test]
fn formats_zero() {
    assert_eq!(format_wei(0), "0");
}

#[test]
fn formats_one_wei() {
    assert_eq!(format_wei(1), "0.000000000000000001");
}

#[test]
fn formats_leading_zeroes() {
    assert_eq!(format_wei_str("0001").unwrap(), "0.000000000000000001");
}
