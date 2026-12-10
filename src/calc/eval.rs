use crate::calc::diff;
use crate::calc::errors::EvalError;
use crate::calc::expr::{AngleMode, Expr, FnKind};
use crate::calc::num::{self, Num};

#[derive(Clone, Copy, Debug)]
pub struct EvalCtx {
    pub angle: AngleMode,
    pub x: Option<f64>,
    pub ans: Option<Num>,
}

impl Default for EvalCtx {
    fn default() -> Self {
        Self {
            angle: AngleMode::Deg,
            x: None,
            ans: None,
        }
    }
}

pub fn eval(expr: &Expr, ctx: &EvalCtx) -> Result<Num, EvalError> {
    match expr {
        Expr::Num(n) => Ok(*n),
        Expr::Const(c) => Ok(Num::real(c.value())),
        Expr::Var => ctx.x.map(Num::real).ok_or(EvalError::VariableUndefined),
        Expr::Ans => ctx.ans.ok_or(EvalError::AnsUndefined),
        Expr::Neg(a) => num::neg(eval(a, ctx)?),
        Expr::Add(a, b) => num::add(eval(a, ctx)?, eval(b, ctx)?),
        Expr::Sub(a, b) => num::sub(eval(a, ctx)?, eval(b, ctx)?),
        Expr::Mul(a, b) => num::mul(eval(a, ctx)?, eval(b, ctx)?),
        Expr::Div(a, b) => num::div(eval(a, ctx)?, eval(b, ctx)?),
        Expr::Pow(a, b) => num::pow(eval(a, ctx)?, eval(b, ctx)?),
        Expr::Fn(kind, a) => apply_fn(*kind, eval(a, ctx)?, ctx.angle),
        Expr::Fact(a) => num::factorial(eval(a, ctx)?),
        Expr::Deriv(inner, Some(point)) => {
            let x = eval(point, ctx)?.to_f64();
            let d = diff::derivative(inner);
            eval(&d, &EvalCtx { x: Some(x), ..*ctx })
        }
        Expr::Deriv(_, None) => Err(EvalError::Unsupported),
    }
}

pub fn apply_fn(kind: FnKind, v: Num, angle: AngleMode) -> Result<Num, EvalError> {
    let x = v.to_f64();
    match kind {
        FnKind::Sin => Ok(Num::real(angle.to_radians(x).sin())),
        FnKind::Cos => Ok(Num::real(angle.to_radians(x).cos())),
        FnKind::Tan => {
            let r = angle.to_radians(x);
            let c = r.cos();
            if c.abs() < 1e-12 {
                return Err(EvalError::Domain);
            }
            Ok(Num::real(r.sin() / c))
        }
        FnKind::Asin => {
            if !(-1.0..=1.0).contains(&x) {
                return Err(EvalError::Domain);
            }
            Ok(Num::real(angle.from_radians(x.asin())))
        }
        FnKind::Acos => {
            if !(-1.0..=1.0).contains(&x) {
                return Err(EvalError::Domain);
            }
            Ok(Num::real(angle.from_radians(x.acos())))
        }
        FnKind::Atan => Ok(Num::real(angle.from_radians(x.atan()))),
        FnKind::Sinh => Ok(Num::real(x.sinh())),
        FnKind::Cosh => Ok(Num::real(x.cosh())),
        FnKind::Tanh => Ok(Num::real(x.tanh())),
        FnKind::Log10 => {
            if x <= 0.0 {
                return Err(EvalError::Domain);
            }
            Ok(Num::real(x.log10()))
        }
        FnKind::Ln => {
            if x <= 0.0 {
                return Err(EvalError::Domain);
            }
            Ok(Num::real(x.ln()))
        }
        FnKind::Exp => {
            let r = x.exp();
            if r.is_finite() {
                Ok(Num::real(r))
            } else {
                Err(EvalError::Overflow)
            }
        }
        FnKind::Sqrt => num::sqrt(v),
        FnKind::Abs => num::abs(v),
        FnKind::Floor => num::floor(v),
        FnKind::Ceil => num::ceil(v),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::parser::parse;

    fn eval_deg(s: &str) -> Num {
        let e = parse(s).unwrap();
        eval(&e, &EvalCtx::default()).unwrap()
    }

    #[test]
    fn degree_trigonometry() {
        assert!((eval_deg("sin(30)").to_f64() - 0.5).abs() < 1e-12);
        assert!((eval_deg("cos(60)").to_f64() - 0.5).abs() < 1e-12);
        let e = parse("tan(90)").unwrap();
        assert_eq!(eval(&e, &EvalCtx::default()), Err(EvalError::Domain));
    }

    #[test]
    fn x_is_only_defined_when_provided() {
        let e = parse("x^2").unwrap();
        assert_eq!(
            eval(&e, &EvalCtx::default()),
            Err(EvalError::VariableUndefined)
        );
        assert_eq!(
            eval(
                &e,
                &EvalCtx {
                    x: Some(3.0),
                    ..Default::default()
                }
            )
            .unwrap()
            .to_f64(),
            9.0
        );
    }

    #[test]
    fn ans_is_usable() {
        let e = parse("Ans+1").unwrap();
        let v = eval(
            &e,
            &EvalCtx {
                ans: Some(Num::int(41)),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(v, Num::int(42));
    }
}
