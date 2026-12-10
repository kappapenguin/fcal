use crate::calc::eval::{self, EvalCtx};
use crate::calc::expr::{AngleMode, Expr};
use crate::calc::num::Num;

pub struct Samples {
    pub points: Vec<(f64, Option<f64>)>,
}

pub fn sample(expr: &Expr, angle: AngleMode, x_min: f64, x_max: f64, count: usize) -> Samples {
    let count = count.max(2);
    let span = x_max - x_min;
    let mut points = Vec::with_capacity(count + 1);
    for i in 0..=count {
        let t = i as f64 / count as f64;
        let x = x_min + span * t;
        let y = eval::eval(
            expr,
            &EvalCtx {
                angle,
                x: Some(x),
                ans: None,
            },
        )
        .ok()
        .map(Num::to_f64)
        .filter(|v| v.is_finite());
        points.push((x, y));
    }
    Samples { points }
}

/// Robust y-range: trims the extreme 2% so poles do not flatten the plot.
pub fn fit_y(points: &[(f64, Option<f64>)]) -> Option<(f64, f64)> {
    let mut ys: Vec<f64> = points.iter().filter_map(|(_, y)| *y).collect();
    if ys.is_empty() {
        return None;
    }
    ys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if ys.len() == 1 {
        let v = ys[0];
        return Some((v - 1.0, v + 1.0));
    }
    let lo_idx = ((ys.len() as f64) * 0.02) as usize;
    let hi_idx = (((ys.len() - 1) as f64) * 0.98) as usize;
    let mut lo = ys[lo_idx.min(ys.len() - 1)];
    let mut hi = ys[hi_idx.min(ys.len() - 1)];
    if hi <= lo {
        lo = ys[0];
        hi = ys[ys.len() - 1];
    }
    if (hi - lo).abs() < 1e-12 {
        lo -= 1.0;
        hi += 1.0;
    }
    let pad = (hi - lo) * 0.15;
    Some((lo - pad, hi + pad))
}

/// Nice grid step (1, 2 or 5 times a power of ten).
pub fn nice_step(raw: f64) -> f64 {
    if !raw.is_finite() || raw <= 0.0 {
        return 1.0;
    }
    let exp = raw.log10().floor();
    let base = 10f64.powf(exp);
    let frac = raw / base;
    let nice = if frac <= 1.0 {
        1.0
    } else if frac <= 2.0 {
        2.0
    } else if frac <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * base
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::parser::parse;

    #[test]
    fn samples_function_and_skips_poles() {
        let e = parse("1/x").unwrap();
        let s = sample(&e, AngleMode::Rad, -1.0, 1.0, 10);
        let at_zero = s.points.iter().find(|(x, _)| x.abs() < 1e-9).unwrap();
        assert!(at_zero.1.is_none());
        assert!(s.points.iter().any(|(_, y)| y.is_some()));
    }

    #[test]
    fn fit_range_ignores_poles() {
        let e = parse("1/x").unwrap();
        let s = sample(&e, AngleMode::Rad, -10.0, 10.0, 2000);
        let (lo, hi) = fit_y(&s.points).unwrap();
        assert!(hi - lo < 100.0);
    }

    #[test]
    fn nice_steps() {
        assert_eq!(nice_step(0.13), 0.2);
        assert_eq!(nice_step(0.7), 1.0);
        assert_eq!(nice_step(3.0), 5.0);
    }
}
