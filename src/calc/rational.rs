//! Exact rational arithmetic used for "textbook" fraction results.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rational {
    pub num: i64,
    pub den: i64,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    if a == 0 {
        1
    } else {
        a
    }
}

impl Rational {
    pub const ZERO: Self = Self { num: 0, den: 1 };
    pub const ONE: Self = Self { num: 1, den: 1 };

    /// Builds a reduced rational, normalising the sign onto the numerator.
    /// Returns `None` on a zero denominator or when the value does not fit in i64.
    pub fn new(num: i128, den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let negative = (num < 0) != (den < 0);
        let n = num.unsigned_abs();
        let d = den.unsigned_abs();
        let g = gcd(n, d);
        let n = n / g;
        let d = d / g;
        if n > i64::MAX as u128 || d > i64::MAX as u128 {
            return None;
        }
        Some(Self {
            num: if negative { -(n as i64) } else { n as i64 },
            den: d as i64,
        })
    }

    pub fn int(n: i64) -> Self {
        Self { num: n, den: 1 }
    }

    /// Parses an unsigned decimal literal (digits, one dot, optional `e` exponent).
    pub fn from_decimal_str(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let (mantissa, exp) = match text.find(['e', 'E']) {
            Some(i) => (&text[..i], text[i + 1..].parse::<i32>().ok()?),
            None => (text, 0),
        };
        let (int_part, frac_part) = match mantissa.split_once('.') {
            Some((a, b)) => (a, b),
            None => (mantissa, ""),
        };
        if int_part.is_empty() && frac_part.is_empty() {
            return None;
        }
        if !int_part.chars().all(|c| c.is_ascii_digit())
            || !frac_part.chars().all(|c| c.is_ascii_digit())
        {
            return None;
        }
        let digits = format!(
            "{}{}",
            if int_part.is_empty() { "0" } else { int_part },
            frac_part
        );
        let int: i128 = digits.parse().ok()?;
        let den = 10i128.checked_pow(frac_part.len() as u32)?;
        let r = Self::new(int, den)?;
        if exp == 0 {
            return Some(r);
        }
        let factor = 10i128.checked_pow(exp.unsigned_abs())?;
        if exp > 0 {
            Self::new(r.num as i128 * factor, r.den as i128)
        } else {
            Self::new(r.num as i128, r.den as i128 * factor)
        }
    }

    pub fn is_integer(&self) -> bool {
        self.den == 1
    }

    pub fn is_zero(&self) -> bool {
        self.num == 0
    }

    pub fn to_f64(&self) -> f64 {
        self.num as f64 / self.den as f64
    }

    pub fn neg(self) -> Option<Self> {
        self.num
            .checked_neg()
            .and_then(|n| Self::new(n as i128, self.den as i128))
    }

    pub fn abs(self) -> Option<Self> {
        Self::new((self.num as i128).abs(), self.den as i128)
    }

    pub fn add(self, other: Self) -> Option<Self> {
        let n = self.num as i128 * other.den as i128 + other.num as i128 * self.den as i128;
        let d = self.den as i128 * other.den as i128;
        Self::new(n, d)
    }

    pub fn sub(self, other: Self) -> Option<Self> {
        let n = self.num as i128 * other.den as i128 - other.num as i128 * self.den as i128;
        let d = self.den as i128 * other.den as i128;
        Self::new(n, d)
    }

    pub fn mul(self, other: Self) -> Option<Self> {
        let n = self.num as i128 * other.num as i128;
        let d = self.den as i128 * other.den as i128;
        Self::new(n, d)
    }

    pub fn div(self, other: Self) -> Option<Self> {
        if other.num == 0 {
            return None;
        }
        let n = self.num as i128 * other.den as i128;
        let d = self.den as i128 * other.num as i128;
        Self::new(n, d)
    }

    pub fn recip(self) -> Option<Self> {
        Self::new(self.den as i128, self.num as i128)
    }

    /// Exact integer power. Exponents beyond +/-512 are refused to bound work.
    pub fn pow_i(self, exp: i32) -> Option<Self> {
        if exp == 0 {
            return Some(Self::ONE);
        }
        if exp.unsigned_abs() > 512 {
            return None;
        }
        let mut base = self;
        let mut e = exp;
        if e < 0 {
            base = base.recip()?;
            e = -e;
        }
        let mut acc = Self::ONE;
        for _ in 0..e {
            acc = acc.mul(base)?;
        }
        Some(acc)
    }

    /// Decimal expansion: up to 12 fractional digits. Second value is true when
    /// the expansion was truncated (i.e. an approximation is being shown).
    pub fn decimal(&self) -> (String, bool) {
        let negative = self.num < 0;
        let n = self.num.unsigned_abs() as u128;
        let d = self.den as u128;
        let int = n / d;
        let mut rem = n % d;
        let mut out = int.to_string();
        let mut approx = false;
        if rem != 0 {
            out.push('.');
            let mut digits = 0;
            while rem != 0 && digits < 12 {
                rem *= 10;
                out.push(char::from(b'0' + (rem / d) as u8));
                rem %= d;
                digits += 1;
            }
            approx = rem != 0;
        }
        if negative {
            out.insert(0, '-');
        }
        (out, approx)
    }

    pub fn cmp_value(&self, other: &Self) -> std::cmp::Ordering {
        (self.num as i128 * other.den as i128).cmp(&(other.num as i128 * self.den as i128))
    }
}

/// Best small-denominator rational approximation of `x` (continued fractions).
pub fn approximate(x: f64, max_den: i64) -> Option<Rational> {
    if !x.is_finite() {
        return None;
    }
    let (mut p0, mut q0) = (0i128, 1i128);
    let (mut p1, mut q1) = (1i128, 0i128);
    let mut value = x;
    for _ in 0..32 {
        let a = value.floor();
        if !a.is_finite() || a.abs() > 1e15 {
            break;
        }
        let ai = a as i128;
        let p2 = ai.checked_mul(p1)?.checked_add(p0)?;
        let q2 = ai.checked_mul(q1)?.checked_add(q0)?;
        if q2 == 0 {
            break;
        }
        if q2.abs() > max_den as i128 {
            break;
        }
        p0 = p1;
        q0 = q1;
        p1 = p2;
        q1 = q2;
        let frac = value - a;
        if frac.abs() < 1e-15 {
            break;
        }
        value = 1.0 / frac;
    }
    if q1 == 0 {
        return None;
    }
    let r = Rational::new(p1, q1)?;
    let tol = 1e-9 * x.abs().max(1.0);
    if (r.to_f64() - x).abs() <= tol {
        Some(r)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduces_and_normalises_sign() {
        assert_eq!(Rational::new(2, 4), Some(Rational { num: 1, den: 2 }));
        assert_eq!(Rational::new(2, -4), Some(Rational { num: -1, den: 2 }));
        assert_eq!(Rational::new(0, -4), Some(Rational { num: 0, den: 1 }));
        assert_eq!(Rational::new(1, 0), None);
    }

    #[test]
    fn parses_decimal_exactly() {
        assert_eq!(
            Rational::from_decimal_str("0.1"),
            Some(Rational { num: 1, den: 10 })
        );
        assert_eq!(
            Rational::from_decimal_str("12.34"),
            Some(Rational { num: 617, den: 50 })
        );
        assert_eq!(
            Rational::from_decimal_str("1.5e2"),
            Some(Rational { num: 150, den: 1 })
        );
        assert_eq!(
            Rational::from_decimal_str("2e-3"),
            Some(Rational { num: 1, den: 500 })
        );
    }

    #[test]
    fn decimal_expansion_flags_repeats() {
        assert_eq!(Rational::int(3).decimal(), ("3".to_string(), false));
        assert_eq!(
            Rational::new(1, 8).unwrap().decimal(),
            ("0.125".to_string(), false)
        );
        let (s, approx) = Rational::new(1, 3).unwrap().decimal();
        assert!(s.starts_with("0.333"));
        assert!(approx);
    }

    #[test]
    fn approximation_finds_simple_fractions() {
        assert_eq!(approximate(0.5, 100), Some(Rational::new(1, 2).unwrap()));
        assert_eq!(approximate(-1.25, 100), Some(Rational::new(-5, 4).unwrap()));
    }
}
