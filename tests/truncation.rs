use sizeparse::{parse_size, Unit};

#[test]
fn fractional_conversion_truncates() {
    let bytes = parse_size("1.5KiB").unwrap();
    assert_eq!(bytes, 1536);
    assert_eq!(Unit::Kilobytes.from_bytes(bytes), 1);
}
