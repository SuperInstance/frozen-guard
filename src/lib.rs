//! Frozen Boolean predicate with an exhaustive vector check.
//!
//! Bit 0 is the least significant bit of the encoding.
//!
//! ```
//! use frozen_guard::{check, Expr};
//!
//! let expr = Expr::and(Expr::bit(0), Expr::negate(Expr::bit(1)));
//! let result = check(&expr, 2, |encoding| encoding & 1 != 0 && encoding & 2 == 0).unwrap();
//! assert!(result.passed);
//! assert_eq!(result.vectors, 4);
//! ```

#![forbid(unsafe_code)]

/// Boolean expression over input bits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Bit(u8),
    Not(Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
}

impl Expr {
    pub fn bit(index: u8) -> Self {
        Expr::Bit(index)
    }

    pub fn negate(inner: Expr) -> Self {
        Expr::Not(Box::new(inner))
    }

    pub fn and(left: Expr, right: Expr) -> Self {
        Expr::And(Box::new(left), Box::new(right))
    }

    pub fn or(left: Expr, right: Expr) -> Self {
        Expr::Or(Box::new(left), Box::new(right))
    }
}

/// Result of comparing a predicate with an oracle on every encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub passed: bool,
    pub bits: u8,
    pub vectors: u32,
    pub counterexample: Option<u32>,
    pub predicate_value: Option<bool>,
    pub oracle_value: Option<bool>,
}

/// Evaluate `expr` on one encoding.
///
/// A bit index of 32 or more is outside a `u32` encoding and reads as false.
pub fn eval(expr: &Expr, encoding: u32) -> bool {
    match expr {
        Expr::Bit(index) if *index >= 32 => false,
        Expr::Bit(index) => (encoding >> index) & 1 == 1,
        Expr::Not(inner) => !eval(inner, encoding),
        Expr::And(left, right) => eval(left, encoding) && eval(right, encoding),
        Expr::Or(left, right) => eval(left, encoding) || eval(right, encoding),
    }
}

/// Highest bit index named by `expr`, if any.
pub fn max_bit(expr: &Expr) -> Option<u8> {
    match expr {
        Expr::Bit(index) => Some(*index),
        Expr::Not(inner) => max_bit(inner),
        Expr::And(left, right) | Expr::Or(left, right) => match (max_bit(left), max_bit(right)) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        },
    }
}

/// Check every encoding. `bits` must be in 1..=16.
/// Every named bit must be below `bits`.
pub fn check(expr: &Expr, bits: u8, oracle: impl Fn(u32) -> bool) -> Result<Check, String> {
    if bits == 0 || bits > 16 {
        return Err("bits must be in 1..=16".into());
    }
    if let Some(index) = max_bit(expr) {
        if index >= bits {
            return Err(format!("bit {index} is outside width {bits}"));
        }
    }
    let vectors = 1u32 << bits;
    for encoding in 0..vectors {
        let got = eval(expr, encoding);
        let expect = oracle(encoding);
        if got != expect {
            return Ok(Check {
                passed: false,
                bits,
                vectors,
                counterexample: Some(encoding),
                predicate_value: Some(got),
                oracle_value: Some(expect),
            });
        }
    }
    Ok(Check {
        passed: true,
        bits,
        vectors,
        counterexample: None,
        predicate_value: None,
        oracle_value: None,
    })
}

/// Read one named bit from an encoding. Names are low bit first.
pub fn bit_named(encoding: u32, names: &[&str], name: &str) -> Option<bool> {
    let index = names.iter().position(|item| *item == name)?;
    Some((encoding >> index) & 1 == 1)
}

/// Build an encoding from named Booleans. Names are low bit first.
///
/// Bit `i` is set from `values[i]` when `names` and `values` have the same
/// length and that length is in `1..=16`. Bit 0 is the least significant bit,
/// matching [`bit_named`] and [`eval`].
///
/// `pack_named` builds the encoding. It does not check the predicate.
pub fn pack_named(names: &[&str], values: &[bool]) -> Result<u32, String> {
    if names.len() != values.len() {
        return Err(format!(
            "names length {} does not match values length {}",
            names.len(),
            values.len()
        ));
    }
    let len = names.len();
    if len == 0 || len > 16 {
        return Err("names length must be in 1..=16".into());
    }
    for (i, name) in names.iter().enumerate() {
        if name.is_empty() {
            return Err("empty name".into());
        }
        if names[..i].contains(name) {
            return Err(format!("duplicate name: {name}"));
        }
    }
    let mut encoding = 0u32;
    for (i, value) in values.iter().enumerate() {
        if *value {
            encoding |= 1u32 << i;
        }
    }
    Ok(encoding)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allow_expr() -> Expr {
        // bit0 request, bit1 fix_ok, bit2 depth_ok, bit3 fault
        Expr::and(
            Expr::and(Expr::bit(0), Expr::bit(1)),
            Expr::and(Expr::bit(2), Expr::negate(Expr::bit(3))),
        )
    }

    fn oracle(encoding: u32) -> bool {
        let request = encoding & 1 != 0;
        let fix_ok = encoding & 2 != 0;
        let depth_ok = encoding & 4 != 0;
        let fault = encoding & 8 != 0;
        request && fix_ok && depth_ok && !fault
    }

    #[test]
    fn matching_predicate_passes_all_sixteen_vectors() {
        let result = check(&allow_expr(), 4, oracle).unwrap();
        assert!(result.passed);
        assert_eq!(result.vectors, 16);
    }

    #[test]
    fn missing_fault_term_yields_a_counterexample() {
        let loose = Expr::and(Expr::and(Expr::bit(0), Expr::bit(1)), Expr::bit(2));
        let result = check(&loose, 4, oracle).unwrap();
        assert!(!result.passed);
        let encoding = result.counterexample.unwrap();
        assert_eq!(result.predicate_value, Some(true));
        assert_eq!(result.oracle_value, Some(false));
        assert!(!oracle(encoding) && eval(&loose, encoding));
    }
}
