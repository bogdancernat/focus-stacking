//! An unsigned fraction, the form in which TIFF stores exposure times and f-numbers.

/// An unsigned fraction from a TIFF `RATIONAL` value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub(crate) struct Rational {
    /// The number above the fraction bar.
    pub(crate) numerator: u32,
    /// The number below the fraction bar. Corrupt files can store 0 here.
    pub(crate) denominator: u32,
}

impl Rational {
    /// The value of the fraction, or `None` if the denominator is 0.
    pub(crate) fn to_f64(self) -> Option<f64> {
        (self.denominator != 0).then(|| f64::from(self.numerator) / f64::from(self.denominator))
    }
}
