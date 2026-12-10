//! Tolerant typesetting for the expression line.
//!
//! The calculation parser rejects incomplete input; the display needs something
//! that accepts anything the user has typed so far. This module turns the text
//! into a small box tree (stacked fractions, superscripts, radicals), records a
//! caret position for every character boundary, and lets a tap in the display
//! pick the nearest one.

pub trait Metrics {
    fn width(&mut self, size: f32, text: &str) -> f32;
}

/// Height of a text run above / below the baseline, in font-size units.
const TEXT_UP: f32 = 0.84;
const TEXT_DOWN: f32 = 0.44;

#[derive(Clone, Debug)]
pub enum Op {
    Text {
        x: f32,
        top: f32,
        size: f32,
        text: String,
    },
    Line {
        x0: f32,
        x1: f32,
        y: f32,
        width: f32,
    },
}

impl Op {
    fn translate(&mut self, dx: f32, dy: f32) {
        match self {
            Op::Text { x, top, .. } => {
                *x += dx;
                *top += dy;
            }
            Op::Line { x0, x1, y, .. } => {
                *x0 += dx;
                *x1 += dx;
                *y += dy;
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Caret {
    pub index: usize,
    pub x: f32,
    pub top: f32,
    pub h: f32,
}

impl Caret {
    pub fn bottom(&self) -> f32 {
        self.top + self.h
    }
}

#[derive(Clone, Debug)]
pub struct DisplayLayout {
    pub ops: Vec<Op>,
    /// One entry per character boundary, sorted by `index`.
    pub carets: Vec<Caret>,
    pub width: f32,
    pub height: f32,
    pub ascent: f32,
}

impl DisplayLayout {
    pub fn len(&self) -> usize {
        self.carets.len().saturating_sub(1)
    }

    pub fn is_empty(&self) -> bool {
        self.carets.is_empty()
    }

    pub fn caret(&self, index: usize) -> Caret {
        if self.carets.is_empty() {
            return Caret {
                index: 0,
                x: 0.0,
                top: 0.0,
                h: 1.0,
            };
        }
        self.carets[index.min(self.carets.len() - 1)]
    }

    /// Nearest cursor position to a point in layout space.
    pub fn caret_at(&self, x: f32, y: f32) -> usize {
        let mut best = (f32::INFINITY, 0usize);
        for c in &self.carets {
            let dx = (x - c.x).abs();
            let dy = if y < c.top {
                c.top - y
            } else if y > c.bottom() {
                y - c.bottom()
            } else {
                0.0
            };
            let d = dx + dy * 1.8;
            // `<=` prefers the later boundary on exact ties, which keeps taps on
            // hidden glyphs (√, abs brackets) from jumping to the start.
            if d <= best.0 {
                best = (d, c.index);
            }
        }
        best.1
    }
}

// -------------------------------------------------------------------- parse

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Num,
    Ident,
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
    Bang,
    Sqrt,
}

#[derive(Clone, Debug)]
struct Tok {
    kind: Kind,
    text: String,
    start: usize,
    end: usize,
}

fn starts_factor(kind: Kind) -> bool {
    matches!(kind, Kind::Num | Kind::Ident | Kind::LParen | Kind::Sqrt)
}

fn tokenize(text: &str) -> Vec<Tok> {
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
            out.push(Tok {
                kind: Kind::Num,
                text: literal,
                start,
                end: i,
            });
            continue;
        }
        // The derivative template should stay a single token, not `d` over `dx`.
        if (c == 'd' || c == 'D') && i + 4 <= chars.len() {
            let seq: String = chars[i..i + 4].iter().collect();
            if seq.eq_ignore_ascii_case("d/dx") {
                out.push(Tok {
                    kind: Kind::Ident,
                    text: "d/dx".to_string(),
                    start: i,
                    end: i + 4,
                });
                i += 4;
                continue;
            }
        }
        if c.is_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_alphabetic() {
                i += 1;
            }
            let name: String = chars[start..i].iter().collect();
            out.push(Tok {
                kind: Kind::Ident,
                text: name,
                start,
                end: i,
            });
            continue;
        }
        let kind = match c {
            '+' => Kind::Plus,
            '-' | '−' | '–' => Kind::Minus,
            '*' | '×' | '·' => Kind::Star,
            '/' | '÷' => Kind::Slash,
            '^' => Kind::Caret,
            '(' | '（' => Kind::LParen,
            ')' | '）' => Kind::RParen,
            ',' | '，' => Kind::Comma,
            '!' => Kind::Bang,
            '√' => Kind::Sqrt,
            _ => {
                let start = i;
                i += 1;
                out.push(Tok {
                    kind: Kind::Ident,
                    text: c.to_string(),
                    start,
                    end: i,
                });
                continue;
            }
        };
        out.push(Tok {
            kind,
            text: c.to_string(),
            start: i,
            end: i + 1,
        });
        i += 1;
    }
    out
}

#[derive(Clone, Debug)]
enum Node {
    Empty(usize),
    Leaf { text: String, start: usize },
    Row(Vec<Node>),
    Frac { num: Box<Node>, den: Box<Node> },
    Sup { base: Box<Node>, exp: Box<Node> },
    Sqrt(Box<Node>),
    Abs(Box<Node>),
}

fn leaf(tok: Tok) -> Node {
    Node::Leaf {
        text: tok.text,
        start: tok.start,
    }
}

fn join(items: Vec<Node>) -> Node {
    let mut flat = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Node::Row(inner) => flat.extend(inner),
            other => flat.push(other),
        }
    }
    match flat.len() {
        0 => Node::Empty(0),
        1 => flat.pop().expect("length checked"),
        _ => Node::Row(flat),
    }
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    end: usize,
}

impl Parser {
    fn new(toks: Vec<Tok>, end: usize) -> Self {
        Self { toks, pos: 0, end }
    }

    fn kind(&self) -> Option<Kind> {
        self.toks.get(self.pos).map(|t| t.kind)
    }

    fn bump(&mut self) -> Option<Tok> {
        let tok = self.toks.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn parse_all(mut self) -> Node {
        if self.toks.is_empty() {
            return Node::Empty(self.end);
        }
        let node = self.expr();
        if self.pos < self.toks.len() {
            let mut items = vec![node];
            while let Some(tok) = self.bump() {
                items.push(leaf(tok));
            }
            return join(items);
        }
        node
    }

    fn expr(&mut self) -> Node {
        let mut items = vec![self.term()];
        while let Some(Kind::Plus) | Some(Kind::Minus) = self.kind() {
            if let Some(op) = self.bump() {
                items.push(leaf(op));
            }
            items.push(self.term());
        }
        join(items)
    }

    fn term(&mut self) -> Node {
        let mut lhs = self.unary();
        loop {
            match self.kind() {
                Some(Kind::Star) => {
                    let op = self.bump();
                    let rhs = self.unary();
                    let mut items = vec![lhs, rhs];
                    if let Some(op) = op {
                        items.insert(1, leaf(op));
                    }
                    lhs = join(items);
                }
                Some(Kind::Slash) => {
                    self.bump();
                    let rhs = self.unary();
                    lhs = Node::Frac {
                        num: Box::new(lhs),
                        den: Box::new(rhs),
                    };
                }
                Some(kind) if starts_factor(kind) => {
                    let rhs = self.unary();
                    lhs = join(vec![lhs, rhs]);
                }
                _ => break,
            }
        }
        lhs
    }

    fn unary(&mut self) -> Node {
        match self.kind() {
            Some(Kind::Minus) | Some(Kind::Plus) => {
                let op = self.bump();
                let rest = self.unary();
                match op {
                    Some(op) => join(vec![leaf(op), rest]),
                    None => rest,
                }
            }
            _ => self.power(),
        }
    }

    fn power(&mut self) -> Node {
        let base = self.postfix();
        if self.kind() == Some(Kind::Caret) {
            self.bump();
            let exp = self.unary();
            Node::Sup {
                base: Box::new(base),
                exp: Box::new(exp),
            }
        } else {
            base
        }
    }

    fn postfix(&mut self) -> Node {
        let mut node = self.primary();
        while self.kind() == Some(Kind::Bang) {
            match self.bump() {
                Some(op) => node = join(vec![node, leaf(op)]),
                None => break,
            }
        }
        node
    }

    fn primary(&mut self) -> Node {
        let Some(tok) = self.toks.get(self.pos).cloned() else {
            return Node::Empty(self.end);
        };
        match tok.kind {
            Kind::Num => {
                self.pos += 1;
                leaf(tok)
            }
            Kind::Ident => {
                self.pos += 1;
                let lower = tok.text.to_ascii_lowercase();
                if lower == "sqrt" {
                    return self.sqrt_arg(tok);
                }
                if lower == "abs" {
                    return self.abs_arg(tok);
                }
                let name = leaf(tok);
                if self.kind() == Some(Kind::LParen) {
                    let group = self.group();
                    join(vec![name, group])
                } else {
                    name
                }
            }
            Kind::LParen => self.group(),
            Kind::Sqrt => {
                self.pos += 1;
                let inner = self.power();
                Node::Sqrt(Box::new(inner))
            }
            _ => {
                self.pos += 1;
                leaf(tok)
            }
        }
    }

    fn group(&mut self) -> Node {
        let Some(open) = self.bump() else {
            return Node::Empty(self.end);
        };
        let mut items = vec![leaf(open)];
        let empty_at = self
            .toks
            .get(self.pos - 1)
            .map(|t| t.end)
            .unwrap_or(self.end);
        if self.kind() == Some(Kind::RParen) {
            items.push(Node::Empty(empty_at));
        } else {
            loop {
                items.push(self.expr());
                if self.kind() == Some(Kind::Comma) {
                    if let Some(comma) = self.bump() {
                        items.push(leaf(comma));
                    }
                } else {
                    break;
                }
            }
        }
        if self.kind() == Some(Kind::RParen) {
            if let Some(close) = self.bump() {
                items.push(leaf(close));
            }
        }
        join(items)
    }

    fn sqrt_arg(&mut self, tok: Tok) -> Node {
        // Keep the parentheses visible: they are real, editable characters.
        if self.kind() == Some(Kind::LParen) {
            let group = self.group();
            Node::Sqrt(Box::new(group))
        } else {
            leaf(tok)
        }
    }

    fn abs_arg(&mut self, tok: Tok) -> Node {
        if self.kind() == Some(Kind::LParen) {
            self.bump();
            let inner = if self.kind() == Some(Kind::RParen) {
                Node::Empty(self.toks.get(self.pos).map(|t| t.start).unwrap_or(self.end))
            } else {
                self.expr()
            };
            if self.kind() == Some(Kind::RParen) {
                self.bump();
            }
            Node::Abs(Box::new(inner))
        } else {
            leaf(tok)
        }
    }
}

// ------------------------------------------------------------------- layout

struct Bx {
    w: f32,
    up: f32,
    down: f32,
    ops: Vec<Op>,
    carets: Vec<Caret>,
}

impl Bx {
    fn moved(mut self, dx: f32, dy: f32) -> Self {
        for op in &mut self.ops {
            op.translate(dx, dy);
        }
        for caret in &mut self.carets {
            caret.x += dx;
            caret.top += dy;
        }
        self
    }
}

fn text_box(text: &str, start: usize, size: f32, m: &mut dyn Metrics) -> Bx {
    let chars: Vec<char> = text.chars().collect();
    let w = m.width(size, text);
    let up = TEXT_UP * size;
    let down = TEXT_DOWN * size;
    let mut ops = Vec::new();
    if !text.is_empty() {
        ops.push(Op::Text {
            x: 0.0,
            top: -up,
            size,
            text: text.to_string(),
        });
    }
    let mut carets = Vec::with_capacity(chars.len() + 1);
    for i in 0..=chars.len() {
        let x = if i == 0 {
            0.0
        } else if i == chars.len() {
            w
        } else {
            let prefix: String = chars[..i].iter().collect();
            m.width(size, &prefix)
        };
        carets.push(Caret {
            index: start + i,
            x,
            top: -0.90 * size,
            h: 1.12 * size,
        });
    }
    Bx {
        w,
        up,
        down,
        ops,
        carets,
    }
}

fn empty_box(index: usize, size: f32) -> Bx {
    let w = size * 0.28;
    Bx {
        w,
        up: TEXT_UP * size,
        down: TEXT_DOWN * size,
        ops: Vec::new(),
        carets: vec![Caret {
            index,
            x: w * 0.5,
            top: -0.90 * size,
            h: 1.12 * size,
        }],
    }
}

fn build(node: &Node, size: f32, base: f32, m: &mut dyn Metrics) -> Bx {
    let size = size.max(base * 0.4);
    match node {
        Node::Empty(index) => empty_box(*index, size),
        Node::Leaf { text, start } => text_box(text, *start, size, m),
        Node::Row(items) => row_box(items, size, base, m),
        Node::Frac { num, den } => frac_box(num, den, size, base, m),
        Node::Sup { base: b, exp } => sup_box(b, exp, size, base, m),
        Node::Sqrt(inner) => sqrt_box(inner, size, base, m),
        Node::Abs(inner) => abs_box(inner, size, base, m),
    }
}

fn row_box(items: &[Node], size: f32, base: f32, m: &mut dyn Metrics) -> Bx {
    let mut out = Bx {
        w: 0.0,
        up: 0.0,
        down: 0.0,
        ops: Vec::new(),
        carets: Vec::new(),
    };
    let mut x = 0.0;
    for item in items {
        let bx = build(item, size, base, m);
        let w = bx.w;
        out.up = out.up.max(bx.up);
        out.down = out.down.max(bx.down);
        let moved = bx.moved(x, 0.0);
        out.ops.extend(moved.ops);
        out.carets.extend(moved.carets);
        x += w;
    }
    out.w = x;
    out
}

fn frac_box(num: &Node, den: &Node, size: f32, base: f32, m: &mut dyn Metrics) -> Bx {
    let inner_size = (size * 0.96).max(base * 0.5);
    let nb = build(num, inner_size, base, m);
    let db = build(den, inner_size, base, m);
    let bar = (size * 0.06).max(1.0);
    let gap = size * 0.10;
    let pad = size * 0.14;
    let content_w = nb.w.max(db.w).max(size * 0.55);
    let w = content_w + pad * 2.0;
    let dy_num = -(nb.down + gap + bar * 0.5);
    let dy_den = db.up + gap + bar * 0.5;
    let up = nb.up + nb.down + gap + bar * 0.5;
    let down = db.up + db.down + gap + bar * 0.5;

    let nb_w = nb.w;
    let db_w = db.w;
    let mut out = Bx {
        w,
        up,
        down,
        ops: Vec::new(),
        carets: Vec::new(),
    };
    let nm = nb.moved((w - nb_w) * 0.5, dy_num);
    out.ops.extend(nm.ops);
    out.carets.extend(nm.carets);
    let dm = db.moved((w - db_w) * 0.5, dy_den);
    out.ops.extend(dm.ops);
    out.carets.extend(dm.carets);
    out.ops.push(Op::Line {
        x0: pad * 0.2,
        x1: w - pad * 0.2,
        y: 0.0,
        width: bar,
    });
    out
}

fn sup_box(base: &Node, exp: &Node, size: f32, base_size: f32, m: &mut dyn Metrics) -> Bx {
    let bb = build(base, size, base_size, m);
    let exp_size = (size * 0.62).max(base_size * 0.36);
    let eb = build(exp, exp_size, base_size, m);
    let raise = bb.up * 0.5 + size * 0.05;
    let w = bb.w + eb.w + size * 0.02;
    let up = bb.up.max(raise + eb.up);
    let down = bb.down.max(eb.down - raise);
    let mut out = Bx {
        w,
        up,
        down,
        ops: Vec::new(),
        carets: Vec::new(),
    };
    let bb_w = bb.w;
    let bm = bb.moved(0.0, 0.0);
    out.ops.extend(bm.ops);
    out.carets.extend(bm.carets);
    let em = eb.moved(bb_w + size * 0.02, -raise);
    out.ops.extend(em.ops);
    out.carets.extend(em.carets);
    out
}

fn sqrt_box(inner: &Node, size: f32, base: f32, m: &mut dyn Metrics) -> Bx {
    let inner_size = (size * 0.98).max(base * 0.5);
    let ib = build(inner, inner_size, base, m);
    let over = ib.up + size * 0.14;
    let line_w = (size * 0.07).max(1.0);
    let rad_size = ((ib.up + ib.down) * 1.1 + size * 0.22).clamp(size * 0.9, size * 2.6);
    let rad_w = m.width(rad_size, "√").max(size * 0.5);
    let inner_x = rad_w + size * 0.02;
    let w = inner_x + ib.w + size * 0.04;
    let up = over + line_w;
    let down = ib.down;

    let mut out = Bx {
        w,
        up,
        down,
        ops: Vec::new(),
        carets: Vec::new(),
    };
    out.ops.push(Op::Text {
        x: 0.0,
        top: ib.down + size * 0.10 - rad_size,
        size: rad_size,
        text: "√".to_string(),
    });
    out.ops.push(Op::Line {
        x0: rad_w * 0.55,
        x1: w - size * 0.02,
        y: -over,
        width: line_w,
    });
    let im = ib.moved(inner_x, 0.0);
    out.ops.extend(im.ops);
    out.carets.extend(im.carets);
    out
}

fn abs_box(inner: &Node, size: f32, base: f32, m: &mut dyn Metrics) -> Bx {
    let ib = build(inner, size, base, m);
    let pipe_size = (ib.up + ib.down + size * 0.15).clamp(size, size * 2.4);
    let pipe_w = m.width(pipe_size, "|").max(size * 0.14) + size * 0.05;
    let w = ib.w + pipe_w * 2.0;
    let up = ib.up.max(pipe_size * 0.7);
    let down = ib.down;

    let mut out = Bx {
        w,
        up,
        down,
        ops: Vec::new(),
        carets: Vec::new(),
    };
    let top = -pipe_size * 0.62;
    out.ops.push(Op::Text {
        x: 0.0,
        top,
        size: pipe_size,
        text: "|".to_string(),
    });
    out.ops.push(Op::Text {
        x: w - pipe_w,
        top,
        size: pipe_size,
        text: "|".to_string(),
    });
    let im = ib.moved(pipe_w, 0.0);
    out.ops.extend(im.ops);
    out.carets.extend(im.carets);
    out
}

fn finalize(bx: Bx, len: usize) -> DisplayLayout {
    let mut carets = bx.carets;
    carets.retain(|c| c.index <= len);
    carets.sort_by_key(|c| c.index);
    if carets.is_empty() {
        carets.push(Caret {
            index: 0,
            x: 0.0,
            top: 0.0,
            h: 1.0,
        });
    }
    let fallback = carets[0];
    let mut out: Vec<Caret> = Vec::with_capacity(len + 1);
    let mut idx = 0;
    let mut last: Option<Caret> = None;
    for i in 0..=len {
        while idx < carets.len() && carets[idx].index < i {
            last = Some(carets[idx]);
            idx += 1;
        }
        if idx < carets.len() && carets[idx].index == i {
            let mut caret = carets[idx];
            while idx + 1 < carets.len() && carets[idx + 1].index == i {
                idx += 1;
                caret = carets[idx];
            }
            out.push(caret);
            last = Some(caret);
            idx += 1;
        } else {
            let mut caret = last.unwrap_or(fallback);
            caret.index = i;
            out.push(caret);
        }
    }
    DisplayLayout {
        ops: bx.ops,
        carets: out,
        width: bx.w,
        height: bx.up + bx.down,
        ascent: bx.up,
    }
}

pub fn layout(text: &str, size: f32, m: &mut dyn Metrics) -> DisplayLayout {
    let size = size.max(4.0);
    let len = text.chars().count();
    let toks = tokenize(text);
    let root = Parser::new(toks, len).parse_all();
    let bx = build(&root, size, size, m);
    finalize(bx, len)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Mono;

    impl Metrics for Mono {
        fn width(&mut self, size: f32, text: &str) -> f32 {
            text.chars()
                .map(|c| if c.is_ascii_digit() { 0.58 } else { 0.52 })
                .sum::<f32>()
                * size
        }
    }

    fn lay(s: &str) -> DisplayLayout {
        layout(s, 24.0, &mut Mono)
    }

    #[test]
    fn carets_cover_every_index() {
        for text in [
            "",
            "1/3+1/6",
            "sin(30",
            "((((",
            "sqrt(2)+π",
            "√(2)",
            "d/dx(x^2,3)",
            "1/",
            "/",
            "x^-2",
            " 1 + 2 ",
            "abc",
            "1.5e10/π",
            "((((1/2)/3)/4)/5)",
        ] {
            let l = lay(text);
            assert_eq!(l.carets.len(), text.chars().count() + 1, "text {text:?}");
            for (i, caret) in l.carets.iter().enumerate() {
                assert_eq!(caret.index, i, "text {text:?}");
                assert!(caret.x.is_finite(), "text {text:?}");
            }
        }
    }

    #[test]
    fn fractions_stack() {
        let l = lay("1/3+1/6");
        let lines = l
            .ops
            .iter()
            .filter(|op| matches!(op, Op::Line { .. }))
            .count();
        assert_eq!(lines, 2);
        assert!(l.height > 2.0 * 24.0);
    }

    #[test]
    fn caret_round_trip() {
        for text in ["1/3+1/6", "sin(30", "sqrt(2)+π", "x^2", "1/"] {
            let l = lay(text);
            for caret in &l.carets {
                // Hidden glyphs (the letters of `sqrt`) share a single visual
                // slot; tapping there intentionally lands on the following
                // boundary, so only distinct positions must round-trip.
                let shared = l.carets.iter().any(|other| {
                    other.index != caret.index
                        && (other.x - caret.x).abs() < 0.001
                        && (other.top - caret.top).abs() < 0.001
                });
                if shared {
                    continue;
                }
                let index = l.caret_at(caret.x, caret.top + caret.h * 0.5);
                assert_eq!(index, caret.index, "text {text:?}");
            }
        }
    }

    #[test]
    fn denominator_tap_stays_in_denominator() {
        let l = lay("1/3");
        let den = l.caret(2);
        let hit = l.caret_at(den.x, den.top + den.h * 0.5);
        assert!(hit >= 2, "hit {hit}");
        let num = l.caret(0);
        let hit = l.caret_at(num.x, num.top + num.h * 0.5);
        assert!(hit <= 1, "hit {hit}");
    }

    #[test]
    fn superscript_is_raised() {
        let l = lay("x^2");
        let mut base_top = None;
        let mut exp_top = None;
        for op in &l.ops {
            if let Op::Text { text, top, .. } = op {
                if text == "x" {
                    base_top = Some(*top);
                } else if text == "2" {
                    exp_top = Some(*top);
                }
            }
        }
        assert!(exp_top.unwrap() < base_top.unwrap());
    }

    #[test]
    fn sqrt_draws_an_overline() {
        let l = lay("sqrt(2)");
        assert!(l.ops.iter().any(|op| matches!(op, Op::Line { .. })));
        assert!(l.ops.iter().any(|op| match op {
            Op::Text { text, .. } => text == "√",
            _ => false,
        }));
    }

    #[test]
    fn derivative_template_has_no_fraction_bar() {
        let l = lay("d/dx(x^2,3)");
        assert!(!l.ops.iter().any(|op| matches!(op, Op::Line { .. })));
        assert!(l.ops.iter().any(|op| match op {
            Op::Text { text, .. } => text == "d/dx",
            _ => false,
        }));
    }

    #[test]
    fn multibyte_symbols_have_carets() {
        let l = lay("π/2");
        assert_eq!(l.carets.len(), 4);
        assert!(l.ops.iter().any(|op| matches!(op, Op::Line { .. })));
    }
}
