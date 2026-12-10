use crate::calc::expr::{ConstKind, Expr, FnKind};
use crate::calc::num::Num;
use crate::calc::rational::Rational;

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(Num),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
    Bang,
}

fn starts_factor(tok: &Tok) -> bool {
    matches!(tok, Tok::Num(_) | Tok::Ident(_) | Tok::LParen)
}

fn fn_kind(name: &str) -> Option<FnKind> {
    Some(match name {
        "sin" => FnKind::Sin,
        "cos" => FnKind::Cos,
        "tan" => FnKind::Tan,
        "asin" => FnKind::Asin,
        "acos" => FnKind::Acos,
        "atan" => FnKind::Atan,
        "sinh" => FnKind::Sinh,
        "cosh" => FnKind::Cosh,
        "tanh" => FnKind::Tanh,
        "log" => FnKind::Log10,
        "ln" => FnKind::Ln,
        "sqrt" => FnKind::Sqrt,
        "abs" => FnKind::Abs,
        "exp" => FnKind::Exp,
        "floor" => FnKind::Floor,
        "ceil" => FnKind::Ceil,
        _ => return None,
    })
}

/// Rewrites calculator-friendly symbols to the ASCII form used by the parser.
pub fn normalize(input: &str) -> String {
    let mut s = input.trim().to_string();
    // d/dx(...) is displayed as a template, parsed as deriv(...).
    loop {
        let lower = s.to_ascii_lowercase();
        match lower.find("d/dx(") {
            Some(idx) => {
                s.replace_range(idx..idx + 5, "deriv(");
            }
            None => break,
        }
    }
    s = s
        .replace('×', "*")
        .replace('·', "*")
        .replace('÷', "/")
        .replace('−', "-")
        .replace('–', "-")
        .replace('π', "pi")
        .replace('√', "sqrt")
        .replace('（', "(")
        .replace('）', ")")
        .replace('，', ",")
        .replace(' ', "");
    s
}

/// Appends as many `)` as needed; templates auto-close on `=`.
pub fn auto_close(input: &str) -> String {
    let mut out = input.to_string();
    let mut depth = 0i32;
    for c in input.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
    }
    for _ in 0..depth.max(0) {
        out.push(')');
    }
    out
}

pub fn parse(input: &str) -> Result<Expr, String> {
    let text = auto_close(&normalize(input));
    if text.is_empty() {
        return Err("Empty expression".to_string());
    }
    let toks = tokenize(&text)?;
    let mut p = Parser { toks, pos: 0 };
    let expr = p.parse_expr()?;
    if p.pos != p.toks.len() {
        return Err(format!("Unexpected '{}'", p.toks[p.pos].label()));
    }
    Ok(expr)
}

fn tokenize(text: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            let mut seen_dot = false;
            while i < chars.len() {
                let ch = chars[i];
                if ch.is_ascii_digit() {
                    i += 1;
                } else if ch == '.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else {
                    break;
                }
            }
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let mut j = i + 1;
                if j < chars.len() && (chars[j] == '+' || chars[j] == '-') {
                    j += 1;
                }
                if j < chars.len() && chars[j].is_ascii_digit() {
                    i = j;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let literal: String = chars[start..i].iter().collect();
            out.push(Tok::Num(parse_literal(&literal)?));
            continue;
        }
        if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_alphabetic() {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect::<String>().to_lowercase();
            out.push(Tok::Ident(name));
            continue;
        }
        let tok = match c {
            '+' => Tok::Plus,
            '-' => Tok::Minus,
            '*' => Tok::Star,
            '/' => Tok::Slash,
            '^' => Tok::Caret,
            '(' => Tok::LParen,
            ')' => Tok::RParen,
            ',' => Tok::Comma,
            '!' => Tok::Bang,
            _ => return Err(format!("Unexpected character '{c}'")),
        };
        out.push(tok);
        i += 1;
    }
    Ok(out)
}

fn parse_literal(literal: &str) -> Result<Num, String> {
    if let Some(r) = Rational::from_decimal_str(literal) {
        return Ok(Num::Rat(r));
    }
    literal
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .map(Num::Real)
        .ok_or_else(|| format!("Invalid number '{literal}'"))
}

impl Tok {
    fn label(&self) -> String {
        match self {
            Tok::Num(_) => "number".to_string(),
            Tok::Ident(s) => s.clone(),
            Tok::Plus => "+".to_string(),
            Tok::Minus => "-".to_string(),
            Tok::Star => "*".to_string(),
            Tok::Slash => "/".to_string(),
            Tok::Caret => "^".to_string(),
            Tok::LParen => "(".to_string(),
            Tok::RParen => ")".to_string(),
            Tok::Comma => ",".to_string(),
            Tok::Bang => "!".to_string(),
        }
    }
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn eat(&mut self, want: &Tok) -> bool {
        if self.peek() == Some(want) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_term()?;
        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    lhs = Expr::Add(Box::new(lhs), Box::new(rhs));
                }
                Some(Tok::Minus) => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    lhs = Expr::Sub(Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    lhs = Expr::Mul(Box::new(lhs), Box::new(rhs));
                }
                Some(Tok::Slash) => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    lhs = Expr::Div(Box::new(lhs), Box::new(rhs));
                }
                Some(t) if starts_factor(t) => {
                    let rhs = self.parse_unary()?;
                    lhs = Expr::Mul(Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Tok::Minus) => {
                self.pos += 1;
                Ok(Expr::Neg(Box::new(self.parse_unary()?)))
            }
            Some(Tok::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, String> {
        let base = self.parse_postfix()?;
        if self.eat(&Tok::Caret) {
            let exp = self.parse_unary()?;
            return Ok(Expr::Pow(Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        while self.eat(&Tok::Bang) {
            expr = Expr::Fact(Box::new(expr));
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        let tok = self
            .next()
            .ok_or_else(|| "Unexpected end of expression".to_string())?;
        match tok {
            Tok::Num(n) => Ok(Expr::Num(n)),
            Tok::LParen => {
                let inner = self.parse_expr()?;
                if !self.eat(&Tok::RParen) {
                    return Err("Missing ')'".to_string());
                }
                Ok(inner)
            }
            Tok::Ident(name) => self.parse_ident(&name),
            other => Err(format!("Unexpected '{}'", other.label())),
        }
    }

    fn parse_ident(&mut self, name: &str) -> Result<Expr, String> {
        match name {
            "pi" => return Ok(Expr::Const(ConstKind::Pi)),
            "e" => return Ok(Expr::Const(ConstKind::Euler)),
            "x" => return Ok(Expr::Var),
            "ans" => return Ok(Expr::Ans),
            "deriv" => return self.parse_deriv(),
            _ => {}
        }
        if let Some(kind) = fn_kind(name) {
            if !self.eat(&Tok::LParen) {
                return Err(format!("{name} needs '('"));
            }
            let inner = self.parse_expr()?;
            if !self.eat(&Tok::RParen) {
                return Err("Missing ')'".to_string());
            }
            return Ok(Expr::Fn(kind, Box::new(inner)));
        }
        Err(format!("Unknown name '{name}'"))
    }

    fn parse_deriv(&mut self) -> Result<Expr, String> {
        if !self.eat(&Tok::LParen) {
            return Err("d/dx needs '('".to_string());
        }
        let inner = self.parse_expr()?;
        let point = if self.eat(&Tok::Comma) {
            Some(Box::new(self.parse_expr()?))
        } else {
            None
        };
        if !self.eat(&Tok::RParen) {
            return Err("Missing ')'".to_string());
        }
        Ok(Expr::Deriv(Box::new(inner), point))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval_str(s: &str) -> f64 {
        let e = parse(s).unwrap();
        crate::calc::eval::eval(&e, &crate::calc::eval::EvalCtx::default())
            .unwrap()
            .to_f64()
    }

    #[test]
    fn precedence_and_associativity() {
        assert_eq!(eval_str("1+2*3"), 7.0);
        assert_eq!(eval_str("2^3^2"), 512.0);
        assert_eq!(eval_str("-2^2"), -4.0);
        assert_eq!(eval_str("(-2)^2"), 4.0);
        assert_eq!(eval_str("2^-3"), 0.125);
    }

    #[test]
    fn implicit_multiplication() {
        assert_eq!(eval_str("2(3+4)"), 14.0);
        assert_eq!(eval_str("(1+1)(2+3)"), 10.0);
        assert_eq!(eval_str("2pi"), 2.0 * std::f64::consts::PI);
    }

    #[test]
    fn decimal_is_exact() {
        let e = parse("0.1+0.2").unwrap();
        let v = crate::calc::eval::eval(&e, &crate::calc::eval::EvalCtx::default()).unwrap();
        assert_eq!(v, Num::Rat(Rational::new(3, 10).unwrap()));
    }

    #[test]
    fn auto_closes_parentheses() {
        assert!((eval_str("sin(30") - 0.5).abs() < 1e-12);
    }

    #[test]
    fn factorials() {
        assert_eq!(eval_str("5!"), 120.0);
        assert_eq!(eval_str("3!^2"), 36.0);
    }

    #[test]
    fn d_dx_aliases() {
        assert!(parse("d/dx(x^2)").is_ok());
        assert!(parse("deriv(x^2,3)").is_ok());
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse("1+").is_err());
        assert!(parse("sin").is_err());
        assert!(parse("2+@").is_err());
    }
}
