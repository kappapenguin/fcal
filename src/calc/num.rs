use crate::calc::errors::EvalError;
use crate::calc::rational::Rational;

/// A calculator number: exact rational when possible, f64 otherwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    Rat(Rational),
    Real(f64),
}

impl Num {
    pub const ZERO: Self = Num::Rat(Rational::ZERO);
    pub const ONE: Self = Num::Rat(Rational::ONE);

    pub fn real(x: f64) -> Self {
        Num::Real(x)
    }

    pub fn int(n: i64) -> Self {
        Num::Rat(Rational::int(n))
    }

    pub fn to_f64(self) -> f64 {
        match self {
            Num::Rat(r) => r.to_f64(),
            Num::Real(x) => x,
        }
    }

    pub fn as_rat(self) -> Option<Rational> {
        match self {
            Num::Rat(r) => Some(r),
            Num::Real(_) => None,
        }
    }

    pub fn is_zero(self) -> bool {
        match self {
            Num::Rat(r) => r.is_zero(),
            Num::Real(x) => x == 0.0,
        }
    }
}

pub fn add(a: Num, b: Num) -> Result<Num, EvalError> {
    match (a, b) {
        (Num::Rat(x), Num::Rat(y)) => Ok(match x.add(y) {
            Some(r) => Num::Rat(r),
            None => Num::Real(x.to_f64() + y.to_f64()),
        }),
        _ => finite(a.to_f64() + b.to_f64()).ok_or(EvalError::Overflow),
    }
}

pub fn sub(a: Num, b: Num) -> Result<Num, EvalError> {
    match (a, b) {
        (Num::Rat(x), Num::Rat(y)) => Ok(match x.sub(y) {
            Some(r) => Num::Rat(r),
            None => Num::Real(x.to_f64() - y.to_f64()),
        }),
        _ => finite(a.to_f64() - b.to_f64()).ok_or(EvalError::Overflow),
    }
}

pub fn mul(a: Num, b: Num) -> Result<Num, EvalError> {
    match (a, b) {
        (Num::Rat(x), Num::Rat(y)) => Ok(match x.mul(y) {
            Some(r) => Num::Rat(r),
            None => Num::Real(x.to_f64() * y.to_f64()),
        }),
        _ => finite(a.to_f64() * b.to_f64()).ok_or(EvalError::Overflow),
    }
}

pub fn div(a: Num, b: Num) -> Result<Num, EvalError> {
    if b.is_zero() {
        return Err(EvalError::DivideByZero);
    }
    match (a, b) {
        (Num::Rat(x), Num::Rat(y)) => Ok(match x.div(y) {
            Some(r) => Num::Rat(r),
            None => Num::Real(x.to_f64() / y.to_f64()),
        }),
        _ => finite(a.to_f64() / b.to_f64()).ok_or(EvalError::Overflow),
    }
}

pub fn neg(a: Num) -> Result<Num, EvalError> {
    match a {
        Num::Rat(r) => Ok(match r.neg() {
            Some(v) => Num::Rat(v),
            None => Num::Real(-r.to_f64()),
        }),
        Num::Real(x) => Ok(Num::Real(-x)),
    }
}

pub fn pow(a: Num, b: Num) -> Result<Num, EvalError> {
    if let (Num::Rat(base), Num::Rat(exp)) = (a, b) {
        if exp.is_integer() && exp.num.unsigned_abs() <= 512 {
            if let Some(r) = base.pow_i(exp.num as i32) {
                return Ok(Num::Rat(r));
            }
        }
        if let Some(r) = rational_pow(base, exp) {
            return Ok(Num::Rat(r));
        }
    }
    let x = a.to_f64();
    let y = b.to_f64();
    if x == 0.0 && y < 0.0 {
        return Err(EvalError::DivideByZero);
    }
    if x < 0.0 && y.fract() != 0.0 {
        return Err(EvalError::Domain);
    }
    finite(x.powf(y)).ok_or(EvalError::Domain)
}

/// `base^(p/q)` when both the q-th root and the p-th power are exact.
fn rational_pow(base: Rational, exp: Rational) -> Option<Rational> {
    if exp.den <= 1 || exp.den > 32 {
        return None;
    }
    if exp.num.unsigned_abs() > 512 {
        return None;
    }
    let q = exp.den as u32;
    let root_num = nth_root_i64(base.num, q)?;
    let root_den = nth_root_i64(base.den, q)?;
    Rational::new(root_num as i128, root_den as i128)?.pow_i(exp.num as i32)
}

fn nth_root_i64(value: i64, q: u32) -> Option<i64> {
    if q == 0 || q > 32 {
        return None;
    }
    if value == 0 {
        return Some(0);
    }
    let negative = value < 0;
    if negative && q % 2 == 0 {
        return None;
    }
    let n = value.unsigned_abs();
    let mut lo = 0u64;
    let mut hi = 1u64;
    while hi.saturating_pow(q) < n {
        hi = hi.checked_mul(2)?;
        if hi > 4_000_000_000 {
            return None;
        }
    }
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if mid.saturating_pow(q) < n {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if hi.saturating_pow(q) != n {
        return None;
    }
    Some(if negative { -(hi as i64) } else { hi as i64 })
}

pub fn factorial(a: Num) -> Result<Num, EvalError> {
    let r = match a {
        Num::Rat(r) if r.is_integer() && r.num >= 0 => r,
        _ => return Err(EvalError::Domain),
    };
    let n = r.num as u32;
    if n > 170 {
        return Err(EvalError::Overflow);
    }
    if n <= 20 {
        let mut acc: i128 = 1;
        for i in 1..=n {
            acc *= i as i128;
        }
        return Ok(Num::Rat(Rational::new(acc, 1).ok_or(EvalError::Overflow)?));
    }
    let mut acc = 1.0f64;
    for i in 1..=n {
        acc *= i as f64;
    }
    finite(acc).ok_or(EvalError::Overflow)
}

pub fn sqrt(a: Num) -> Result<Num, EvalError> {
    if let Num::Rat(r) = a {
        if r.num < 0 {
            return Err(EvalError::Domain);
        }
        if let (Some(n), Some(d)) = (nth_root_i64(r.num, 2), nth_root_i64(r.den, 2)) {
            if let Some(v) = Rational::new(n as i128, d as i128) {
                return Ok(Num::Rat(v));
            }
        }
    }
    let x = a.to_f64();
    if x < 0.0 {
        return Err(EvalError::Domain);
    }
    Ok(Num::Real(x.sqrt()))
}

pub fn abs(a: Num) -> Result<Num, EvalError> {
    match a {
        Num::Rat(r) => Ok(match r.abs() {
            Some(v) => Num::Rat(v),
            None => Num::Real(r.to_f64().abs()),
        }),
        Num::Real(x) => Ok(Num::Real(x.abs())),
    }
}

pub fn floor(a: Num) -> Result<Num, EvalError> {
    match a {
        Num::Rat(r) => {
            let q = r.num.div_euclid(r.den);
            Ok(Num::int(q))
        }
        Num::Real(x) => finite(x.floor()).ok_or(EvalError::Domain),
    }
}

pub fn ceil(a: Num) -> Result<Num, EvalError> {
    match a {
        Num::Rat(r) => {
            let q = -((-r.num).div_euclid(r.den));
            Ok(Num::int(q))
        }
        Num::Real(x) => finite(x.ceil()).ok_or(EvalError::Domain),
    }
}

fn finite(x: f64) -> Option<Num> {
    if x.is_finite() {
        Some(Num::Real(x))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rat(n: i64, d: i64) -> Num {
        Num::Rat(Rational::new(n as i128, d as i128).unwrap())
    }

    #[test]
    fn exact_arithmetic_stays_rational() {
        assert_eq!(
            add(rat(1, 10), rat(2, 10)).unwrap(),
            Num::Rat(Rational::new(3, 10).unwrap())
        );
        assert_eq!(
            pow(rat(2, 3), Num::int(2)).unwrap(),
            Num::Rat(Rational::new(4, 9).unwrap())
        );
    }

    #[test]
    fn exact_roots() {
        assert_eq!(sqrt(rat(9, 4)).unwrap(), rat(3, 2));
        assert_eq!(pow(rat(8, 1), rat(1, 3)).unwrap(), rat(2, 1));
    }

    #[test]
    fn factorial_limits() {
        assert_eq!(factorial(Num::int(5)).unwrap(), Num::int(120));
        assert!(factorial(Num::int(171)).is_err());
        assert!(factorial(rat(1, 2)).is_err());
    }

    #[test]
    fn division_by_zero_is_an_error() {
        assert_eq!(div(Num::ONE, Num::ZERO), Err(EvalError::DivideByZero));
    }
}
