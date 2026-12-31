# radixty

Base64 and base64url encoder and decoder. It encodes bytes into the letters of RFC 4648 and decodes them back, and it refuses text that is not a valid encoding. The crate has no dependencies and no `unsafe`.

## Installation

```bash
cargo add radixty
```

## Usage

```rust
fn main() {
    assert_eq!(radixty::encode(b"flag{b64}"), b"ZmxhZ3tiNjR9");
    assert_eq!(radixty::decode(b"ZmxhZ3tiNjR9"), Ok(b"flag{b64}".to_vec()));
    assert_eq!(radixty::decode(b"Zg"), Ok(b"f".to_vec()));
    assert_eq!(radixty::decode(b"Zm9!"), Err(radixty::Error::Byte(b'!')));

    assert_eq!(radixty::encode_url_safe(&[0xFB, 0xFF]), b"-_8");
    assert_eq!(radixty::decode_url_safe(b"-_8"), Ok(vec![0xFB, 0xFF]));
}
```

## Contents

| Item              | Contents                                                                                       |
| ----------------- | ---------------------------------------------------------------------------------------------- |
| `encode`          | Encodes bytes with `+` and `/`, and pads the last group with `=` to 4 characters               |
| `decode`          | Decodes text with `+` and `/`, with or without the `=` of the last group                       |
| `encode_url_safe` | Encodes bytes with `-` and `_`, without padding                                                |
| `decode_url_safe` | Decodes text with `-` and `_`, without padding                                                 |
| `Error`           | `Byte` for a character outside the alphabet, `Padding` for an `=` that is not part of the padding of the last group, `Length` for 1 character after the groups of 4, and `TrailingBits` for bits after the last byte that are not zero |

Both decoders refuse bits after the last byte that are not zero, and they report the first character outside the alphabet. [docs/architecture.md](https://github.com/riya-amemiya/radixty/blob/main/docs/architecture.md) explains the tables and the checks.

## Benchmark

```bash
cargo bench
```

It prints the rates of this crate next to those of the `STANDARD` and `Simd` engines of the [`base64`](https://crates.io/crates/base64) crate.

## Fuzzing

```bash
cargo +nightly install cargo-fuzz --locked
cargo +nightly fuzz run decode
cargo +nightly fuzz run encode
```

## License

[MIT](LICENSE)
