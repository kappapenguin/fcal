use crate::calc::num::Num;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AngleMode {
    Deg,
    Rad,
}

impl AngleMode {
    pub fn label(self) -> &'static str {
        match self {
            AngleMode::Deg => "DEG",
            AngleMode::Rad => "RAD",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            AngleMode::Deg => AngleMode::Rad,
            AngleMode::Rad => AngleMode::Deg,
        }
    }

    pub fn to_radians(self, v: f64) -> f64 {
        match self {
            AngleMode::Deg => v.to_radians(),
            AngleMode::Rad => v,
        }
    }

    pub fn from_radians(self, v: f64) -> f64 {
        match self {
            AngleMode::Deg => v.to_degrees(),
            AngleMode::Rad => v,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstKind {
    Pi,
    Euler,
}

impl ConstKind {
    pub fn symbol(self) -> &'static str {
        match self {
            ConstKind::Pi => "π",
            ConstKind::Euler => "e",
        }
    }

    pub fn value(self) -> f64 {
        match self {
            ConstKind::Pi => std::f64::consts::PI,
            ConstKind::Euler => std::f64::consts::E,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FnKind {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Log10,
    Ln,
    Sqrt,
    Abs,
    Exp,
    Floor,
    Ceil,
}

impl FnKind {
    pub fn name(self) -> &'static str {
        match self {
            FnKind::Sin => "sin",
            FnKind::Cos => "cos",
            FnKind::Tan => "tan",
            FnKind::Asin => "asin",
            FnKind::Acos => "acos",
            FnKind::Atan => "atan",
            FnKind::Sinh => "sinh",
            FnKind::Cosh => "cosh",
            FnKind::Tanh => "tanh",
            FnKind::Log10 => "log",
            FnKind::Ln => "ln",
            FnKind::Sqrt => "sqrt",
            FnKind::Abs => "abs",
            FnKind::Exp => "exp",
            FnKind::Floor => "floor",
            FnKind::Ceil => "ceil",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(Num),
    Const(ConstKind),
    Var,
    Ans,
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Fn(FnKind, Box<Expr>),
    Fact(Box<Expr>),
    /// `d/dx(expr)` or `d/dx(expr, point)`.
    Deriv(Box<Expr>, Option<Box<Expr>>),
}

impl Expr {
    pub fn num(n: Num) -> Self {
        Expr::Num(n)
    }

    pub fn int(n: i64) -> Self {
        Expr::Num(Num::int(n))
    }

    pub fn contains_var(&self) -> bool {
        match self {
            Expr::Var => true,
            Expr::Num(_) | Expr::Const(_) | Expr::Ans => false,
            Expr::Neg(a) | Expr::Fn(_, a) | Expr::Fact(a) => a.contains_var(),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => a.contains_var() || b.contains_var(),
            Expr::Deriv(a, b) => {
                a.contains_var() || b.as_deref().map(Expr::contains_var).unwrap_or(false)
            }
        }
    }

    pub fn contains_pi(&self) -> bool {
        match self {
            Expr::Const(ConstKind::Pi) => true,
            Expr::Num(_) | Expr::Const(_) | Expr::Var | Expr::Ans => false,
            Expr::Neg(a) | Expr::Fn(_, a) | Expr::Fact(a) => a.contains_pi(),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => a.contains_pi() || b.contains_pi(),
            Expr::Deriv(a, b) => {
                a.contains_pi() || b.as_deref().map(Expr::contains_pi).unwrap_or(false)
            }
        }
    }

    pub fn is_zero(&self) -> bool {
        matches!(self, Expr::Num(n) if n.is_zero())
    }

    pub fn is_one(&self) -> bool {
        matches!(self, Expr::Num(Num::Rat(r)) if r.num == 1 && r.den == 1)
    }
}
