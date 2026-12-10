//! Shared keypad definition (used by both UI backends).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Insert(&'static str),
    Back,
    Clear,
    Eval,
    ToggleAngle,
    ToggleDecimal,
    ToggleGraph,
    ToggleHistory,
    Ans,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Num,
    Fn,
    Op,
    Accent,
    Equals,
    Toggle,
}

/// Key cap content. Fractions are drawn stacked (numerator, rule, denominator)
/// instead of as flat `a/b` text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    Text(&'static str),
    Fraction(&'static str, &'static str),
}

#[derive(Clone, Copy, Debug)]
pub struct KeyDef {
    pub label: Label,
    pub key: Key,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug)]
pub struct RowDef {
    pub keys: &'static [KeyDef],
    /// Relative key height. Function rows stay shallow, the number block is
    /// given most of the height, like a physical scientific calculator.
    pub weight: f32,
}

const fn k(label: &'static str, key: Key, kind: Kind) -> KeyDef {
    KeyDef {
        label: Label::Text(label),
        key,
        kind,
    }
}

const fn kf(num: &'static str, den: &'static str, key: Key, kind: Kind) -> KeyDef {
    KeyDef {
        label: Label::Fraction(num, den),
        key,
        kind,
    }
}

#[cfg(target_os = "android")]
pub const SD_LABEL: &str = "S-D";
#[cfg(not(target_os = "android"))]
pub const SD_LABEL: &str = "S⇔D";

/// First row of the numeric block; a divider is drawn above it.
pub const NUMERIC_ROW: usize = 4;

/// Scientific layout: a 6-column function panel (with a shallow mode row)
/// above a 5-column number pad.
pub const ROWS: [RowDef; 8] = [
    RowDef {
        weight: 0.70,
        keys: &[
            k("MODE", Key::ToggleAngle, Kind::Toggle),
            k("d/dx", Key::Insert("d/dx("), Kind::Fn),
            k("GRAPH", Key::ToggleGraph, Kind::Toggle),
            k("HIST", Key::ToggleHistory, Kind::Toggle),
            k(SD_LABEL, Key::ToggleDecimal, Kind::Toggle),
            kf("a", "b", Key::Insert("/"), Kind::Fn),
        ],
    },
    RowDef {
        weight: 0.90,
        keys: &[
            k("x²", Key::Insert("^2"), Kind::Fn),
            k("x^", Key::Insert("^"), Kind::Fn),
            k("√", Key::Insert("√("), Kind::Fn),
            k("log", Key::Insert("log("), Kind::Fn),
            k("ln", Key::Insert("ln("), Kind::Fn),
            k("x!", Key::Insert("!"), Kind::Fn),
        ],
    },
    RowDef {
        weight: 0.90,
        keys: &[
            k("sin", Key::Insert("sin("), Kind::Fn),
            k("cos", Key::Insert("cos("), Kind::Fn),
            k("tan", Key::Insert("tan("), Kind::Fn),
            k("asin", Key::Insert("asin("), Kind::Fn),
            k("acos", Key::Insert("acos("), Kind::Fn),
            k("atan", Key::Insert("atan("), Kind::Fn),
        ],
    },
    RowDef {
        weight: 0.90,
        keys: &[
            k("π", Key::Insert("π"), Kind::Fn),
            k("e", Key::Insert("e"), Kind::Fn),
            k("x", Key::Insert("x"), Kind::Fn),
            k(",", Key::Insert(","), Kind::Fn),
            k("(", Key::Insert("("), Kind::Fn),
            k(")", Key::Insert(")"), Kind::Fn),
        ],
    },
    RowDef {
        weight: 1.32,
        keys: &[
            k("7", Key::Insert("7"), Kind::Num),
            k("8", Key::Insert("8"), Kind::Num),
            k("9", Key::Insert("9"), Kind::Num),
            k("DEL", Key::Back, Kind::Accent),
            k("AC", Key::Clear, Kind::Accent),
        ],
    },
    RowDef {
        weight: 1.32,
        keys: &[
            k("4", Key::Insert("4"), Kind::Num),
            k("5", Key::Insert("5"), Kind::Num),
            k("6", Key::Insert("6"), Kind::Num),
            k("×", Key::Insert("×"), Kind::Op),
            k("÷", Key::Insert("÷"), Kind::Op),
        ],
    },
    RowDef {
        weight: 1.32,
        keys: &[
            k("1", Key::Insert("1"), Kind::Num),
            k("2", Key::Insert("2"), Kind::Num),
            k("3", Key::Insert("3"), Kind::Num),
            k("+", Key::Insert("+"), Kind::Op),
            k("−", Key::Insert("-"), Kind::Op),
        ],
    },
    RowDef {
        weight: 1.32,
        keys: &[
            k("0", Key::Insert("0"), Kind::Num),
            k(".", Key::Insert("."), Kind::Num),
            k("(−)", Key::Insert("-"), Kind::Op),
            k("Ans", Key::Ans, Kind::Op),
            k("=", Key::Eval, Kind::Equals),
        ],
    },
];
