use crate::calc::expr::{Expr, FnKind};
use crate::calc::num::Num;
use crate::calc::rational::{approximate, Rational};

const SUPERSCRIPTS: [(char, char); 10] = [
    ('0', '⁰'),
    ('1', '¹'),
    ('2', '²'),
    ('3', '³'),
    ('4', '⁴'),
    ('5', '⁵'),
    ('6', '⁶'),
    ('7', '⁷'),
    ('8', '⁸'),
    ('9', '⁹'),
];

fn superscript(text: &str) -> Option<String> {
    let mut out = String::new();
    for c in text.chars() {
        if c == '-' {
            out.push('⁻');
        } else if let Some((_, s)) = SUPERSCRIPTS.iter().find(|(d, _)| *d == c) {
            out.push(*s);
        } else {
            return None;
        }
    }
    Some(out)
}

pub fn num_literal(n: &Num) -> String {
    match n {
        Num::Rat(r) => {
            if r.den == 1 {
                r.num.to_string()
            } else {
                format!("{}/{}", r.num, r.den)
            }
        }
        Num::Real(x) => format_real(*x),
    }
}

pub fn format_real(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 {
            "∞".to_string()
        } else {
            "-∞".to_string()
        };
    }
    if x == 0.0 {
        return "0".to_string();
    }
    let abs = x.abs();
    if abs >= 1e10 || abs < 1e-9 {
        let s = format!("{x:.6e}");
        if let Some((mantissa, exp)) = s.split_once('e') {
            let m = trim_zeros(mantissa);
            let exp_val: i32 = exp.parse().unwrap_or(0);
            return format!("{m}e{exp_val}");
        }
        return s;
    }
    trim_zeros(&format!("{x:.10}"))
}

fn trim_zeros(s: &str) -> String {
    if s.contains('.') {
        let t = s.trim_end_matches('0').trim_end_matches('.');
        if t.is_empty() || t == "-" {
            "0".to_string()
        } else {
            t.to_string()
        }
    } else {
        s.to_string()
    }
}

fn precedence(e: &Expr) -> u8 {
    match e {
        Expr::Add(..) | Expr::Sub(..) => 1,
        Expr::Div(..) => 2,
        Expr::Num(Num::Rat(r)) if r.den != 1 => 2,
        Expr::Mul(..) => 2,
        Expr::Neg(..) => 3,
        Expr::Pow(..) => 4,
        _ => 5,
    }
}

fn sub(e: &Expr, min: u8) -> String {
    let s = raw(e);
    if precedence(e) < min {
        format!("({s})")
    } else {
        s
    }
}

fn raw(e: &Expr) -> String {
    match e {
        Expr::Num(n) => num_literal(n),
        Expr::Const(c) => c.symbol().to_string(),
        Expr::Var => "x".to_string(),
        Expr::Ans => "Ans".to_string(),
        Expr::Neg(u) => format!("-{}", sub(u, 3)),
        Expr::Add(a, b) => format!("{}+{}", sub(a, 1), sub(b, 2)),
        Expr::Sub(a, b) => format!("{}-{}", sub(a, 1), sub(b, 2)),
        Expr::Mul(a, b) => {
            let implicit =
                matches!(**a, Expr::Num(_) | Expr::Const(_)) && !matches!(**b, Expr::Num(_));
            if implicit {
                format!("{}{}", sub(a, 3), sub(b, 3))
            } else {
                format!("{}*{}", sub(a, 2), sub(b, 3))
            }
        }
        Expr::Div(a, b) => format!("{}/{}", sub(a, 2), sub(b, 3)),
        Expr::Pow(a, b) => {
            if let Expr::Num(Num::Rat(r)) = **b {
                if r.den == 1 && (0..=9).contains(&r.num) {
                    if let Some(sup) = superscript(&r.num.to_string()) {
                        if precedence(a) < 5 {
                            return format!("({}){}", raw(a), sup);
                        }
                        return format!("{}{}", raw(a), sup);
                    }
                }
            }
            format!("{}^{}", sub(a, 5), sub(b, 3))
        }
        Expr::Fn(kind, u) => {
            if *kind == FnKind::Sqrt {
                format!("√{}", sub(u, 5))
            } else {
                format!("{}({})", kind.name(), raw(u))
            }
        }
        Expr::Fact(u) => format!("{}!", sub(u, 4)),
        Expr::Deriv(inner, point) => match point {
            Some(p) => format!("d/dx({}, {})", raw(inner), raw(p)),
            None => format!("d/dx({})", raw(inner)),
        },
    }
}

pub fn expr_to_string(e: &Expr) -> String {
    raw(e)
}

pub fn fraction_parts(r: Rational) -> Option<(String, String)> {
    if r.den == 1 {
        None
    } else {
        Some((r.num.to_string(), r.den.to_string()))
    }
}

pub fn rational_decimal(r: Rational) -> (String, bool) {
    let (mut s, truncated) = r.decimal();
    if truncated {
        s.push('…');
    }
    (s, truncated)
}

/// Secondary "≈ p/q" hint for a real result.
pub fn approx_fraction(x: f64) -> Option<Rational> {
    if !x.is_finite() {
        return None;
    }
    let r = approximate(x, 100)?;
    if r.den == 1 {
        None
    } else {
        Some(r)
    }
}

/// Recognises simple multiples of pi (e.g. `2π`, `π/3`).
pub fn pi_multiple(x: f64) -> Option<String> {
    if !x.is_finite() || x == 0.0 {
        return None;
    }
    let r = approximate(x / std::f64::consts::PI, 12)?;
    if r.num == 0 {
        return None;
    }
    let sign = if r.num < 0 { "-" } else { "" };
    let abs = r.num.abs();
    let head = if abs == 1 {
        "π".to_string()
    } else {
        format!("{abs}π")
    };
    if r.den == 1 {
        Some(format!("{sign}{head}"))
    } else {
        Some(format!("{sign}{head}/{}", r.den))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::parser::parse;

    fn s(input: &str) -> String {
        expr_to_string(&parse(input).unwrap())
    }

    #[test]
    fn prints_fractions_and_powers() {
        assert_eq!(s("x^2"), "x²");
        assert_eq!(s("1/2+3"), "1/2+3");
        assert_eq!(s("sqrt(x)"), "√x");
    }

    #[test]
    fn decimal_formatting() {
        assert_eq!(format_real(0.5), "0.5");
        assert_eq!(format_real(1.0 / 3.0), "0.3333333333");
        assert_eq!(format_real(2.0), "2");
        assert_eq!(format_real(1.5e-12), "1.5e-12");
    }

    #[test]
    fn pi_hints() {
        assert_eq!(
            pi_multiple(std::f64::consts::PI * 2.0),
            Some("2π".to_string())
        );
        assert_eq!(
            pi_multiple(std::f64::consts::PI / 3.0),
            Some("π/3".to_string())
        );
        assert_eq!(pi_multiple(1.0), None);
    }
}
