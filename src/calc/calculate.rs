use crate::calc::diff;
use crate::calc::eval::{self, EvalCtx};
use crate::calc::expr::{AngleMode, Expr};
use crate::calc::format;
use crate::calc::num::Num;
use crate::calc::parser;

#[derive(Clone, Debug)]
pub struct Calc {
    pub value: Option<Num>,
    pub panel: Panel,
}

#[derive(Clone, Debug)]
pub enum Panel {
    Value(ValueView),
    Derivative(DerivView),
}

#[derive(Clone, Debug, Default)]
pub struct ValueView {
    pub fraction: Option<(String, String)>,
    pub fraction_approx: bool,
    pub decimal: String,
    pub decimal_approx: bool,
    pub pi_hint: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DerivView {
    pub original: String,
    pub derivative: String,
    pub at: Option<DerivAt>,
}

#[derive(Clone, Debug)]
pub struct DerivAt {
    pub point: String,
    pub value: ValueView,
}

impl Calc {
    /// Compact one-line form used by the history list.
    pub fn summary(&self) -> String {
        match &self.panel {
            Panel::Value(v) => {
                if let Some((n, d)) = &v.fraction {
                    let mut s = format!("{n}/{d}");
                    if v.fraction_approx {
                        s.insert_str(0, "≈ ");
                    }
                    s
                } else {
                    v.decimal.clone()
                }
            }
            Panel::Derivative(d) => match &d.at {
                Some(at) => {
                    if let Some((n, den)) = &at.value.fraction {
                        format!("{n}/{den} (x={})", at.point)
                    } else {
                        format!("{} (x={})", at.value.decimal, at.point)
                    }
                }
                None => d.derivative.clone(),
            },
        }
    }
}

pub fn calculate(input: &str, angle: AngleMode, ans: Option<Num>) -> Result<Calc, String> {
    let expr = parser::parse(input)?;
    let ctx = EvalCtx {
        angle,
        x: None,
        ans,
    };
    match &expr {
        Expr::Deriv(inner, point) => {
            let d = diff::derivative(inner);
            let derivative = format::expr_to_string(&d);
            let original = format::expr_to_string(inner);
            let (at, value) = match point {
                Some(p) => {
                    let point_value = eval::eval(p, &ctx).map_err(|e| e.to_string())?;
                    let at_value = eval::eval(
                        &d,
                        &EvalCtx {
                            x: Some(point_value.to_f64()),
                            ..ctx
                        },
                    )
                    .map_err(|e| e.to_string())?;
                    let view = value_view(at_value, false);
                    (
                        Some(DerivAt {
                            point: format::format_real(point_value.to_f64()),
                            value: view,
                        }),
                        Some(at_value),
                    )
                }
                None => (None, None),
            };
            Ok(Calc {
                value,
                panel: Panel::Derivative(DerivView {
                    original,
                    derivative,
                    at,
                }),
            })
        }
        _ => {
            let value = eval::eval(&expr, &ctx).map_err(|e| e.to_string())?;
            let view = value_view(value, expr.contains_pi());
            Ok(Calc {
                value: Some(value),
                panel: Panel::Value(view),
            })
        }
    }
}

pub fn value_view(n: Num, has_pi: bool) -> ValueView {
    let mut view = ValueView::default();
    match n {
        Num::Rat(r) => {
            let (decimal, truncated) = format::rational_decimal(r);
            view.fraction = format::fraction_parts(r);
            view.decimal = decimal;
            view.decimal_approx = truncated;
            view.fraction_approx = false;
        }
        Num::Real(x) => {
            view.decimal = format::format_real(x);
            if let Some(r) = format::approx_fraction(x) {
                let (den, num) = (r.den.to_string(), r.num.to_string());
                let error = (r.to_f64() - x).abs();
                let scale = x.abs().max(1.0);
                if error <= 1e-12 * scale {
                    view.fraction = Some((num, den));
                    view.fraction_approx = false;
                    view.decimal_approx = false;
                } else {
                    view.fraction = Some((num, den));
                    view.fraction_approx = true;
                    view.decimal_approx = true;
                }
            } else {
                let near_int = (x - x.round()).abs() <= 1e-12 * x.abs().max(1.0);
                view.decimal_approx = !near_int;
            }
        }
    }
    if has_pi {
        view.pi_hint = format::pi_multiple(n.to_f64());
    }
    view
}

pub fn parse_expression(input: &str) -> Result<Expr, String> {
    parser::parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc(s: &str) -> Calc {
        calculate(s, AngleMode::Deg, None).unwrap()
    }

    #[test]
    fn exact_fraction_result() {
        let c = calc("1/3");
        match c.panel {
            Panel::Value(v) => {
                assert_eq!(v.fraction, Some(("1".into(), "3".into())));
                assert!(v.decimal.starts_with("0.333"));
            }
            _ => panic!("expected value"),
        }
        assert!(c.value.unwrap().as_rat().is_some());
    }

    #[test]
    fn derivative_with_point() {
        let c = calc("d/dx(x^2,3)");
        match c.panel {
            Panel::Derivative(d) => {
                assert_eq!(d.derivative, "2x");
                let at = d.at.unwrap();
                assert_eq!(at.point, "3");
                assert_eq!(at.value.decimal, "6");
            }
            _ => panic!("expected derivative"),
        }
        assert_eq!(c.value.unwrap().to_f64(), 6.0);
    }

    #[test]
    fn pi_hint_only_with_pi() {
        let c = calc("pi/3");
        match c.panel {
            Panel::Value(v) => assert_eq!(v.pi_hint.as_deref(), Some("π/3")),
            _ => panic!(),
        }
        let c = calc("1.0471975512");
        match c.panel {
            Panel::Value(v) => assert!(v.pi_hint.is_none()),
            _ => panic!(),
        }
    }
}
