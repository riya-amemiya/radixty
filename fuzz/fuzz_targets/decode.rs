#![no_main]

use libfuzzer_sys::fuzz_target;
use radixty::{decode, decode_url_safe, encode, encode_url_safe};

fn unpadded(text: &[u8]) -> &[u8] {
    text.strip_suffix(b"==")
        .or_else(|| text.strip_suffix(b"="))
        .unwrap_or(text)
}

fuzz_target!(|text: &[u8]| {
    if let Ok(bytes) = decode(text) {
        let encoded = encode(&bytes);
        assert!(text == encoded || text == unpadded(&encoded));
    }
    if let Ok(bytes) = decode_url_safe(text) {
        assert_eq!(encode_url_safe(&bytes), text);
    }
});
