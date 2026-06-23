# sizeparse

`sizeparse` parses byte size literals and converts the result to a requested unit. It is a small Rust CLI with no runtime dependencies.

## Quick start

```sh
cargo run -- 10MiB --to bytes
```

Output:

```text
10485760 bytes
```

Install a local binary with:

```sh
cargo install --path .
sizeparse 1.5GiB --to MiB
```

## Usage

```text
sizeparse <size> [--to <unit>]
```

The size argument accepts an integer or decimal number followed by an optional byte unit. Whitespace between the number and unit is allowed. Units are case-insensitive.

### Options

| Flag | Argument | Default | Description |
| --- | --- | --- | --- |
| `--to` | unit | `bytes` | Target unit for the converted value. |
| `-h`, `--help` | none | | Print usage and examples. |

### Target units

| Unit | Meaning |
| --- | --- |
| `bytes`, `b` | Bytes |
| `bits` | Bits (bytes multiplied by 8) |
| `KB`, `MB`, `GB`, `TB` | Decimal units using powers of 1000 |
| `KiB`, `MiB`, `GiB`, `TiB` | Binary units using powers of 1024 |

Input literals use the same byte-unit names. A bare number is treated as bytes.

## Examples

```sh
sizeparse 1.5GiB --to MiB
# 1536 MiB

sizeparse 250MB --to KB
# 250000 KB

sizeparse 4096 --to KiB
# 4 KiB
```

Conversion to `bits` multiplies the parsed byte count by 8. Conversion to other units uses integer division and truncates any remainder.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Conversion succeeded, or help was printed. |
| `2` | Invalid size, unknown unit, or malformed arguments. |

## Tests

```sh
cargo test
```

Source and issue tracker: https://github.com/deyeaux/sizeparse
