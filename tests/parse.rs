use sizeparse::{parse_size, Unit};

#[test]
fn parses_binary_units() {
    assert_eq!(parse_size("10MiB").unwrap(), 10 * 1024 * 1024);
    assert_eq!(parse_size("1GiB").unwrap(), 1_073_741_824);
}

#[test]
fn parses_decimal_units() {
    assert_eq!(parse_size("250MB").unwrap(), 250_000_000);
    assert_eq!(parse_size("2TB").unwrap(), 2_000_000_000_000);
}

#[test]
fn accepts_whitespace_and_case() {
    assert_eq!(parse_size(" 3 mib ").unwrap(), 3 * 1024 * 1024);
}

#[test]
fn parses_fractional_values() {
    assert_eq!(parse_size("1.5GiB").unwrap(), 1_610_612_736);
    assert_eq!(parse_size("0.5KiB").unwrap(), 512);
}

#[test]
fn treats_bare_number_as_bytes() {
    assert_eq!(parse_size("4096").unwrap(), 4096);
}

#[test]
fn rejects_unknown_units() {
    let error = parse_size("4XiB").unwrap_err();
    assert_eq!(error.reason(), "unknown unit");
}

#[test]
fn rejects_malformed_numbers() {
    assert!(parse_size("").is_err());
    assert!(parse_size("MiB").is_err());
    assert!(parse_size("1.2.3MiB").is_err());
}

#[test]
fn converts_between_output_units() {
    assert_eq!(Unit::Mebibytes.from_bytes(10_485_760), 10);
    assert_eq!(Unit::Kilobytes.from_bytes(1_500), 1);
    assert_eq!(Unit::Bits.from_bytes(1), 8);
}

#[test]
fn parses_cli_unit_names() {
    assert_eq!(Unit::from_cli("MIB"), Some(Unit::Mebibytes));
    assert_eq!(Unit::from_cli("bytes"), Some(Unit::Bytes));
    assert_eq!(Unit::from_cli("nope"), None);
}
