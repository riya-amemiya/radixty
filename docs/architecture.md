# Architecture

`radixty` encodes bytes as Base64 and base64url, the two alphabets of RFC 4648, and decodes them back. The whole crate is `src/lib.rs`, with its tests in `src/tests.rs`. It works on byte slices, depends on no crate, and has no `unsafe`.

The two alphabets differ in their last two letters, `+` and `/` in Base64 and `-` and `_` in base64url. The four public functions choose the tables of one alphabet and hand the work to two private functions.

```mermaid
flowchart LR
    encode["encode"] -- "Base64 tables, padded" --> encodeWith["encode_with"]
    encodeUrl["encode_url_safe"] -- "base64url tables, unpadded" --> encodeWith
    decode["decode"] -- "Base64 table, padding of the last group dropped" --> decodeWith["decode_with"]
    decodeUrl["decode_url_safe"] -- "base64url table" --> decodeWith
    encodeWith --> text["Vec of letters"]
    decodeWith --> bytes["Vec of bytes"]
    decodeWith --> error["Error"]
```

## Tables

Each alphabet has two tables, which `const fn` build at compile time.

| Tables                                  | Entries | Type       | Contents                                                                   |
| --------------------------------------- | ------- | ---------- | -------------------------------------------------------------------------- |
| `STANDARD_PAIRS` and `URL_SAFE_PAIRS`   | 4096    | `[u8; 2]`  | The two letters of each 12-bit value                                       |
| `STANDARD_VALUES` and `URL_SAFE_VALUES` | 256     | `u8`       | The 6-bit value of each letter, and 255 for a byte outside of the alphabet |

## Encoding

`encode_with` reserves the length of the padded text once and appends to it. It reads each group of 3 bytes as 24 bits and looks both halves up in the table of pairs, so 4 letters take 2 lookups. A last group of 1 or 2 bytes is filled with zero bits and becomes 2 or 3 letters. `encode` writes `==` or `=` after them, and `encode_url_safe` writes nothing.

## Decoding

`decode` drops one `=` or two at the end of a text whose length is a multiple of 4, where they are the padding of the last group. A last group of 2 or 3 letters is so accepted with its whole padding or with none. Every other `=` stays in the text and is refused, as in `Zg=` and `Zm9v=`. `decode_url_safe` drops nothing, so it refuses every `=`.

`decode_with` looks the letters up in the table of values and packs each group of 4 into 3 bytes. It ORs all values together and compares the result with 63 once after the loop. A value of the alphabet has 6 bits and the entry of any other byte is 255, so the result is above 63 exactly when the text holds a byte outside of the alphabet. A valid text takes no branch per group.

The checks run in this order, and the first one that fails gives the error.

1. `Length` refuses 1 letter after the groups of 4, before anything is decoded. An `=` in that place goes to the next check instead.
2. `Byte` and `Padding` refuse a byte outside of the alphabet. `invalid` looks for the first one in the text, and reports an `=` as `Padding` and any other byte as `Byte`.
3. `TrailingBits` refuses a last group whose bits after its last byte are not zero, such as `Zh`. A sequence of bytes so has one encoding in each alphabet, apart from the padding that `decode` leaves open.

## Tests, benchmark, and fuzzing

`src/tests.rs` checks each error and a round trip of every length from 0 to 511 bytes in both alphabets. `benches/speed.rs` prints the rates next to those of two engines of the `base64` crate, and first compares the encoded text with the text of that crate.

`fuzz/` is a workspace of its own, so its dependency stays out of the lock file of the crate. The target `encode` checks the length of the text and the round trip, and the target `decode` checks that every accepted text is the encoding of the bytes it decodes to, with its whole padding or with none. ClusterFuzzLite runs both through `.clusterfuzzlite/build.sh`.
