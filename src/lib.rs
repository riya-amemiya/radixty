//! Base64 and base64url encoder and decoder without dependencies.
//!
//! The two alphabets are those of RFC 4648. [`encode`] and [`decode`] use `+`
//! and `/` and the padding `=`, and [`encode_url_safe`] and
//! [`decode_url_safe`] use `-` and `_` and no padding. All four take a slice of
//! bytes and return a new `Vec<u8>`.
//!
//! ```
//! assert_eq!(radixty::encode(b"flag"), b"ZmxhZw==");
//! assert_eq!(radixty::decode(b"ZmxhZw=="), Ok(b"flag".to_vec()));
//!
//! assert_eq!(radixty::encode_url_safe(&[0xFB, 0xFF]), b"-_8");
//! assert_eq!(radixty::decode_url_safe(b"-_8"), Ok(vec![0xFB, 0xFF]));
//! ```
//!
//! A decoder accepts a text only when it is the encoding of the bytes that it
//! returns, and [`decode`] also accepts that encoding without its padding.
//! Spaces and line breaks are refused like every other byte outside the
//! alphabet. A refused text gives an [`Error`], and no text makes a decoder
//! panic.

#[cfg(test)]
mod tests;

use std::fmt;

const STANDARD: [u8; 64] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

const URL_SAFE: [u8; 64] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

const STANDARD_PAIRS: [[u8; 2]; 4096] = pairs(&STANDARD);

const URL_SAFE_PAIRS: [[u8; 2]; 4096] = pairs(&URL_SAFE);

const STANDARD_VALUES: [u8; 256] = values(&STANDARD);

const URL_SAFE_VALUES: [u8; 256] = values(&URL_SAFE);

const fn pairs(letters: &[u8; 64]) -> [[u8; 2]; 4096] {
    let mut table = [[0; 2]; 4096];
    let mut index = 0;
    while index < 4096 {
        table[index] = [letters[index >> 6], letters[index & 63]];
        index += 1;
    }
    table
}

const fn values(letters: &[u8; 64]) -> [u8; 256] {
    let mut table = [u8::MAX; 256];
    let mut index = 0;
    while index < 64 {
        table[letters[index] as usize] = index as u8;
        index += 1;
    }
    table
}

/// The reason why [`decode`] or [`decode_url_safe`] refused a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The text holds this byte, which is outside the alphabet and is no `=`.
    /// It is the first byte of the text outside the alphabet.
    Byte(u8),
    /// The first byte outside the alphabet is an `=` that is not part of the
    /// padding of the last group. [`decode_url_safe`] gives this error for
    /// every `=`, because its texts have no padding.
    Padding,
    /// One character other than `=` is left after the groups of 4. A letter
    /// holds 6 bits, which are not enough for a byte. The text can also hold
    /// bytes outside the alphabet, because this check runs first.
    Length,
    /// The last letter holds bits that belong to no byte and are not zero, as
    /// in `Zh`, which would decode to the same byte as `Zg`.
    TrailingBits,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Byte(byte) => write!(f, "invalid Base64 character: {}", char::from(*byte)),
            Self::Padding => f.write_str("invalid Base64 padding"),
            Self::Length => f.write_str("invalid Base64 length"),
            Self::TrailingBits => f.write_str("invalid Base64 trailing bits"),
        }
    }
}

impl std::error::Error for Error {}

/// Encodes bytes as Base64 with the letters `+` and `/`, and pads the last
/// group with `=` to 4 characters.
///
/// The text has 4 characters for every 3 bytes, rounded up, and no line
/// breaks. No bytes give an empty text.
///
/// # Panics
///
/// Panics if the text would be longer than `isize::MAX` bytes. A 32-bit target
/// reaches this limit with about 1.5 GiB of bytes.
///
/// # Examples
///
/// ```
/// assert_eq!(radixty::encode(b"foo"), b"Zm9v");
/// assert_eq!(radixty::encode(b"f"), b"Zg==");
/// assert_eq!(radixty::encode(b""), b"");
/// ```
#[must_use]
pub fn encode(bytes: &[u8]) -> Vec<u8> {
    encode_with(bytes, &STANDARD, &STANDARD_PAIRS, true)
}

/// Encodes bytes as base64url with the letters `-` and `_`, without padding.
///
/// The text can stand in a URL or a file name as it is. No bytes give an empty
/// text.
///
/// # Panics
///
/// Panics under the same condition as [`encode`].
///
/// # Examples
///
/// ```
/// assert_eq!(radixty::encode_url_safe(&[0xFB, 0xFF]), b"-_8");
/// assert_eq!(radixty::encode_url_safe(b"f"), b"Zg");
/// ```
#[must_use]
pub fn encode_url_safe(bytes: &[u8]) -> Vec<u8> {
    encode_with(bytes, &URL_SAFE, &URL_SAFE_PAIRS, false)
}

/// Decodes Base64 text with the letters `+` and `/`, with or without the
/// padding of the last group.
///
/// The padding is either complete or absent, so `Zg==` and `Zg` both decode to
/// `f`, and `Zg=` is refused. An empty text gives no bytes.
///
/// # Errors
///
/// - [`Error::Length`] if 1 character other than `=` is left after the groups
///   of 4.
/// - [`Error::Byte`] or [`Error::Padding`] for the first byte outside the
///   alphabet, where [`Error::Padding`] stands for an `=` that is not part of
///   the padding of the last group.
/// - [`Error::TrailingBits`] if the bits after the last byte are not zero.
///
/// The checks run in this order, and the first one that fails gives the error.
///
/// # Examples
///
/// ```
/// use radixty::{Error, decode};
///
/// assert_eq!(decode(b"Zg=="), Ok(b"f".to_vec()));
/// assert_eq!(decode(b"Zg"), Ok(b"f".to_vec()));
///
/// assert_eq!(decode(b"Zg="), Err(Error::Padding));
/// assert_eq!(decode(b"Zm9!"), Err(Error::Byte(b'!')));
/// assert_eq!(decode(b"Zm9vY"), Err(Error::Length));
/// assert_eq!(decode(b"Zh"), Err(Error::TrailingBits));
/// ```
pub fn decode(text: &[u8]) -> Result<Vec<u8>, Error> {
    let text = match text {
        [rest @ .., b'=', b'='] | [rest @ .., b'='] if text.len().is_multiple_of(4) => rest,
        _ => text,
    };
    decode_with(text, &STANDARD_VALUES)
}

/// Decodes base64url text with the letters `-` and `_`, without padding.
///
/// An empty text gives no bytes.
///
/// # Errors
///
/// The errors are those of [`decode`] in the same order, but every `=` is
/// refused with [`Error::Padding`], also where it would fill the last group.
///
/// # Examples
///
/// ```
/// use radixty::{Error, decode_url_safe};
///
/// assert_eq!(decode_url_safe(b"-_8"), Ok(vec![0xFB, 0xFF]));
///
/// assert_eq!(decode_url_safe(b"-_8="), Err(Error::Padding));
/// assert_eq!(decode_url_safe(b"+/8"), Err(Error::Byte(b'+')));
/// ```
pub fn decode_url_safe(text: &[u8]) -> Result<Vec<u8>, Error> {
    decode_with(text, &URL_SAFE_VALUES)
}

fn letters(value: u32, alphabet: &[u8; 64]) -> [u8; 4] {
    [18, 12, 6, 0].map(|shift| alphabet[(value >> shift & 63) as usize])
}

fn encode_with(
    bytes: &[u8],
    alphabet: &[u8; 64],
    pairs: &[[u8; 2]; 4096],
    padded: bool,
) -> Vec<u8> {
    let (triples, rest) = bytes.as_chunks::<3>();
    let mut text = Vec::with_capacity(bytes.len().div_ceil(3) * 4);
    text.extend(triples.iter().flat_map(|&[first, second, third]| {
        let value = u32::from_be_bytes([0, first, second, third]);
        let [a, b] = pairs[(value >> 12) as usize];
        let [c, d] = pairs[(value & 4095) as usize];
        [a, b, c, d]
    }));
    match *rest {
        [first] => {
            let [a, b, ..] = letters(u32::from(first) << 16, alphabet);
            text.extend_from_slice(&[a, b]);
            if padded {
                text.extend_from_slice(b"==");
            }
        }
        [first, second] => {
            let [a, b, c, _] = letters(u32::from_be_bytes([0, first, second, 0]), alphabet);
            text.extend_from_slice(&[a, b, c]);
            if padded {
                text.push(b'=');
            }
        }
        _ => {}
    }
    text
}

fn decode_with(text: &[u8], values: &[u8; 256]) -> Result<Vec<u8>, Error> {
    let (quads, rest) = text.as_chunks::<4>();
    match *rest {
        [b'='] => return Err(invalid(text, values)),
        [_] => return Err(Error::Length),
        _ => {}
    }
    let mut bytes = Vec::with_capacity(quads.len() * 3 + 2);
    let mut seen = 0;
    bytes.extend(quads.iter().flat_map(|quad| {
        let [a, b, c, d] = quad.map(|letter| values[usize::from(letter)]);
        seen |= a | b | c | d;
        let value = u32::from(a) << 18 | u32::from(b) << 12 | u32::from(c) << 6 | u32::from(d);
        let [_, first, second, third] = value.to_be_bytes();
        [first, second, third]
    }));
    let trailing = match *rest {
        [a, b] => {
            let [a, b] = [a, b].map(|letter| values[usize::from(letter)]);
            seen |= a | b;
            bytes.push(a << 2 | b >> 4);
            b & 15
        }
        [a, b, c] => {
            let [a, b, c] = [a, b, c].map(|letter| values[usize::from(letter)]);
            seen |= a | b | c;
            bytes.extend_from_slice(&[a << 2 | b >> 4, b << 4 | c >> 2]);
            c & 3
        }
        _ => 0,
    };
    if seen > 63 {
        return Err(invalid(text, values));
    }
    if trailing != 0 {
        return Err(Error::TrailingBits);
    }
    Ok(bytes)
}

fn invalid(text: &[u8], values: &[u8; 256]) -> Error {
    match text
        .iter()
        .find(|&&letter| values[usize::from(letter)] == u8::MAX)
    {
        Some(&byte) if byte != b'=' => Error::Byte(byte),
        _ => Error::Padding,
    }
}
