//! An unsigned fraction, the form in which TIFF stores exposure times and f-numbers.

/// An unsigned fraction from a TIFF `RATIONAL` value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct Rational {
    /// The number above the fraction bar.
    pub(crate) numerator: u32,
    /// The number below the fraction bar. Corrupt files can store 0 here.
    pub(crate) denominator: u32,
}
