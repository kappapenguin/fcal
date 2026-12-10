use crate::calc::expr::{Expr, FnKind};
use crate::calc::num::{self, Num};

/// Symbolic derivative with light algebraic simplification.
pub fn derivative(expr: &Expr) -> Expr {
    simplify(derive(expr))
}

fn derive(expr: &Expr) -> Expr {
    match expr {
        Expr::Num(_) | Expr::Const(_) | Expr::Ans => Expr::int(0),
        Expr::Var => Expr::int(1),
        Expr::Neg(u) => Expr::Neg(Box::new(derivative(u))),
        Expr::Add(a, b) => Expr::Add(Box::new(derivative(a)), Box::new(derivative(b))),
        Expr::Sub(a, b) => Expr::Sub(Box::new(derivative(a)), Box::new(derivative(b))),
        Expr::Mul(a, b) => Expr::Add(
            Box::new(Expr::Mul(Box::new(derivative(a)), Box::new((**b).clone()))),
            Box::new(Expr::Mul(Box::new((**a).clone()), Box::new(derivative(b)))),
        ),
        Expr::Div(a, b) => Expr::Div(
            Box::new(Expr::Sub(
                Box::new(Expr::Mul(Box::new(derivative(a)), Box::new((**b).clone()))),
                Box::new(Expr::Mul(Box::new((**a).clone()), Box::new(derivative(b)))),
            )),
            Box::new(Expr::Pow(Box::new((**b).clone()), Box::new(Expr::int(2)))),
        ),
        Expr::Pow(base, exp) => {
            if !exp.contains_var() {
                // d/dx u^n = n * u^(n-1) * u'
                Expr::Mul(
                    Box::new(Expr::Mul(
                        Box::new((**exp).clone()),
                        Box::new(Expr::Pow(
                            Box::new((**base).clone()),
                            Box::new(Expr::Sub(Box::new((**exp).clone()), Box::new(Expr::int(1)))),
                        )),
                    )),
                    Box::new(derivative(base)),
                )
            } else {
                // d/dx u^v = u^v * (v' ln u + v u' / u)
                Expr::Mul(
                    Box::new(Expr::Pow(
                        Box::new((**base).clone()),
                        Box::new((**exp).clone()),
                    )),
                    Box::new(Expr::Add(
                        Box::new(Expr::Mul(
                            Box::new(derivative(exp)),
                            Box::new(Expr::Fn(FnKind::Ln, Box::new((**base).clone()))),
                        )),
                        Box::new(Expr::Mul(
                            Box::new((**exp).clone()),
                            Box::new(Expr::Div(
                                Box::new(derivative(base)),
                                Box::new((**base).clone()),
                            )),
                        )),
                    )),
                )
            }
        }
        Expr::Fn(kind, u) => {
            let du = derivative(u);
            let outer = match kind {
                FnKind::Sin => Expr::Fn(FnKind::Cos, u.clone()),
                FnKind::Cos => Expr::Neg(Box::new(Expr::Fn(FnKind::Sin, u.clone()))),
                FnKind::Tan => Expr::Div(
                    Box::new(Expr::int(1)),
                    Box::new(Expr::Pow(
                        Box::new(Expr::Fn(FnKind::Cos, u.clone())),
                        Box::new(Expr::int(2)),
                    )),
                ),
                FnKind::Asin => Expr::Div(
                    Box::new(Expr::int(1)),
                    Box::new(Expr::Fn(
                        FnKind::Sqrt,
                        Box::new(Expr::Sub(
                            Box::new(Expr::int(1)),
                            Box::new(Expr::Pow(Box::new((**u).clone()), Box::new(Expr::int(2)))),
                        )),
                    )),
                ),
                FnKind::Acos => Expr::Neg(Box::new(Expr::Div(
                    Box::new(Expr::int(1)),
                    Box::new(Expr::Fn(
                        FnKind::Sqrt,
                        Box::new(Expr::Sub(
                            Box::new(Expr::int(1)),
                            Box::new(Expr::Pow(Box::new((**u).clone()), Box::new(Expr::int(2)))),
                        )),
                    )),
                ))),
                FnKind::Atan => Expr::Div(
                    Box::new(Expr::int(1)),
                    Box::new(Expr::Add(
                        Box::new(Expr::int(1)),
                        Box::new(Expr::Pow(Box::new((**u).clone()), Box::new(Expr::int(2)))),
                    )),
                ),
                FnKind::Sinh => Expr::Fn(FnKind::Cosh, u.clone()),
                FnKind::Cosh => Expr::Fn(FnKind::Sinh, u.clone()),
                FnKind::Tanh => Expr::Div(
                    Box::new(Expr::int(1)),
                    Box::new(Expr::Pow(
                        Box::new(Expr::Fn(FnKind::Cosh, u.clone())),
                        Box::new(Expr::int(2)),
                    )),
                ),
                FnKind::Log10 => Expr::Div(
                    Box::new(Expr::int(1)),
                    Box::new(Expr::Mul(
                        Box::new((**u).clone()),
                        Box::new(Expr::Fn(FnKind::Ln, Box::new(Expr::int(10)))),
                    )),
                ),
                FnKind::Ln => Expr::Div(Box::new(Expr::int(1)), Box::new((**u).clone())),
                FnKind::Sqrt => Expr::Div(
                    Box::new(Expr::int(1)),
                    Box::new(Expr::Mul(
                        Box::new(Expr::int(2)),
                        Box::new(Expr::Fn(FnKind::Sqrt, u.clone())),
                    )),
                ),
                FnKind::Abs => Expr::Div(
                    Box::new((**u).clone()),
                    Box::new(Expr::Fn(FnKind::Abs, u.clone())),
                ),
                FnKind::Exp => Expr::Fn(FnKind::Exp, u.clone()),
                FnKind::Floor | FnKind::Ceil => Expr::int(0),
            };
            Expr::Mul(Box::new(outer), Box::new(du))
        }
        Expr::Fact(u) => {
            // Factorials are only defined for constants here; keep the request
            // visible instead of claiming a wrong value.
            Expr::Deriv(Box::new(Expr::Fact(u.clone())), None)
        }
        Expr::Deriv(..) => Expr::Deriv(Box::new(expr.clone()), None),
    }
}

fn starts_with_number(e: &Expr) -> bool {
    match e {
        Expr::Num(_) => true,
        Expr::Mul(a, _) => matches!(**a, Expr::Num(_)),
        _ => false,
    }
}

pub fn simplify(expr: Expr) -> Expr {
    match expr {
        Expr::Neg(u) => {
            let u = simplify(*u);
            match u {
                Expr::Num(Num::Rat(r)) => num::neg(Num::Rat(r))
                    .map(Expr::Num)
                    .unwrap_or(Expr::Neg(Box::new(Expr::Num(Num::Rat(r))))),
                Expr::Neg(inner) => *inner,
                other => Expr::Neg(Box::new(other)),
            }
        }
        Expr::Add(a, b) => {
            let a = simplify(*a);
            let b = simplify(*b);
            if a.is_zero() {
                return b;
            }
            if b.is_zero() {
                return a;
            }
            if let (Expr::Num(Num::Rat(x)), Expr::Num(Num::Rat(y))) = (&a, &b) {
                if let Ok(Num::Rat(r)) = num::add(Num::Rat(*x), Num::Rat(*y)) {
                    return Expr::Num(Num::Rat(r));
                }
            }
            Expr::Add(Box::new(a), Box::new(b))
        }
        Expr::Sub(a, b) => {
            let a = simplify(*a);
            let b = simplify(*b);
            if b.is_zero() {
                return a;
            }
            if a.is_zero() {
                return Expr::Neg(Box::new(b));
            }
            if let (Expr::Num(Num::Rat(x)), Expr::Num(Num::Rat(y))) = (&a, &b) {
                if let Ok(Num::Rat(r)) = num::sub(Num::Rat(*x), Num::Rat(*y)) {
                    return Expr::Num(Num::Rat(r));
                }
            }
            Expr::Sub(Box::new(a), Box::new(b))
        }
        Expr::Mul(a, b) => {
            let a = simplify(*a);
            let b = simplify(*b);
            if a.is_zero() || b.is_zero() {
                return Expr::int(0);
            }
            if a.is_one() {
                return b;
            }
            if b.is_one() {
                return a;
            }
            if let Expr::Num(Num::Rat(r)) = &a {
                if r.num == -1 && r.den == 1 {
                    return Expr::Neg(Box::new(b));
                }
            }
            // Pull a numeric factor to the front and fold adjacent constants:
            // 3*(2*x) -> 6x, cos(x)*(2*x) -> 2x*cos(x).
            if let (Expr::Num(Num::Rat(x)), Expr::Mul(inner_a, inner_b)) = (&a, &b) {
                if let Expr::Num(Num::Rat(y)) = **inner_a {
                    if let Ok(Num::Rat(r)) = num::mul(Num::Rat(*x), Num::Rat(y)) {
                        return simplify(Expr::Mul(
                            Box::new(Expr::Num(Num::Rat(r))),
                            Box::new((**inner_b).clone()),
                        ));
                    }
                }
            }
            if !matches!(a, Expr::Num(_)) && !starts_with_number(&a) && starts_with_number(&b) {
                return simplify(Expr::Mul(Box::new(b), Box::new(a)));
            }
            if let (Expr::Num(Num::Rat(x)), Expr::Num(Num::Rat(y))) = (&a, &b) {
                if let Ok(Num::Rat(r)) = num::mul(Num::Rat(*x), Num::Rat(*y)) {
                    return Expr::Num(Num::Rat(r));
                }
            }
            Expr::Mul(Box::new(a), Box::new(b))
        }
        Expr::Div(a, b) => {
            let a = simplify(*a);
            let b = simplify(*b);
            if a.is_zero() {
                return Expr::int(0);
            }
            if b.is_one() {
                return a;
            }
            if let (Expr::Num(Num::Rat(x)), Expr::Num(Num::Rat(y))) = (&a, &b) {
                if let Ok(Num::Rat(r)) = num::div(Num::Rat(*x), Num::Rat(*y)) {
                    return Expr::Num(Num::Rat(r));
                }
            }
            Expr::Div(Box::new(a), Box::new(b))
        }
        Expr::Pow(a, b) => {
            let a = simplify(*a);
            let b = simplify(*b);
            if b.is_zero() {
                return Expr::int(1);
            }
            if b.is_one() {
                return a;
            }
            if a.is_one() {
                return Expr::int(1);
            }
            if let (Expr::Num(Num::Rat(x)), Expr::Num(Num::Rat(y))) = (&a, &b) {
                if let Ok(Num::Rat(r)) = num::pow(Num::Rat(*x), Num::Rat(*y)) {
                    return Expr::Num(Num::Rat(r));
                }
            }
            Expr::Pow(Box::new(a), Box::new(b))
        }
        Expr::Fn(kind, u) => Expr::Fn(kind, Box::new(simplify(*u))),
        Expr::Fact(u) => {
            let u = simplify(*u);
            if let Expr::Num(n) = u {
                if let Ok(v) = num::factorial(n) {
                    return Expr::Num(v);
                }
            }
            Expr::Fact(Box::new(u))
        }
        Expr::Deriv(a, b) => Expr::Deriv(Box::new(simplify(*a)), b.map(|p| Box::new(simplify(*p)))),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::format::expr_to_string;
    use crate::calc::parser::parse;

    fn d(s: &str) -> String {
        expr_to_string(&derivative(&parse(s).unwrap()))
    }

    #[test]
    fn power_rule() {
        assert_eq!(d("x^2"), "2x");
        assert_eq!(d("x^3"), "3x²");
        assert_eq!(d("3x^2"), "6x");
    }

    #[test]
    fn chain_rule() {
        assert_eq!(d("sin(x)"), "cos(x)");
        assert_eq!(d("sin(x^2)"), "2x*cos(x²)");
        assert_eq!(d("ln(x)"), "1/x");
    }

    #[test]
    fn constants_vanish() {
        assert_eq!(d("5"), "0");
        assert_eq!(d("π*x"), "π");
    }
}
