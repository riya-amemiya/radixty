#![no_main]

use libfuzzer_sys::fuzz_target;
use radixty::{decode, decode_url_safe, encode, encode_url_safe};

fuzz_target!(|bytes: &[u8]| {
    let text = encode(bytes);
    assert_eq!(text.len(), bytes.len().div_ceil(3) * 4);
    assert_eq!(decode(&text).as_deref(), Ok(bytes));
    let text = encode_url_safe(bytes);
    assert_eq!(text.len(), (bytes.len() * 4).div_ceil(3));
    assert_eq!(decode_url_safe(&text).as_deref(), Ok(bytes));
});
