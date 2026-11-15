//! Decodes the raw bytes of tag values into numbers and text.

use super::byte_order::ByteOrder;
use super::rational::Rational;

/// Decodes 16-bit unsigned integers. A trailing partial value is ignored.
pub(crate) fn decode_u16s(bytes: &[u8], order: ByteOrder) -> Vec<u16> {
    let (chunks, _partial) = bytes.as_chunks::<2>();
    chunks
        .iter()
        .map(|&chunk| order.decode_u16(chunk))
        .collect()
}

/// Decodes 32-bit unsigned integers. A trailing partial value is ignored.
pub(crate) fn decode_u32s(bytes: &[u8], order: ByteOrder) -> Vec<u32> {
    let (chunks, _partial) = bytes.as_chunks::<4>();
    chunks
        .iter()
        .map(|&chunk| order.decode_u32(chunk))
        .collect()
}

/// Decodes unsigned fractions, each a numerator then a denominator.
pub(crate) fn decode_rationals(bytes: &[u8], order: ByteOrder) -> Vec<Rational> {
    let (chunks, _partial) = bytes.as_chunks::<8>();
    chunks
        .iter()
        .map(|&[n0, n1, n2, n3, d0, d1, d2, d3]| Rational {
            numerator: order.decode_u32([n0, n1, n2, n3]),
            denominator: order.decode_u32([d0, d1, d2, d3]),
        })
        .collect()
}

/// Decodes an ASCII value, which ends at its first NUL byte.
///
/// Invalid UTF-8 is replaced rather than rejected, because camera strings are
/// only shown or parsed further, never written back.
pub(crate) fn decode_ascii(bytes: &[u8]) -> String {
    let end = bytes
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}
