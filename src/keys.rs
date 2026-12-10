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

#[derive(Clone, Copy, Debug)]
pub struct KeyDef {
    pub label: &'static str,
    pub key: Key,
    pub kind: Kind,
}

const fn k(label: &'static str, key: Key, kind: Kind) -> KeyDef {
    KeyDef { label, key, kind }
}

#[cfg(target_os = "android")]
pub const SD_LABEL: &str = "S-D";
#[cfg(not(target_os = "android"))]
pub const SD_LABEL: &str = "S⇔D";

/// Function rows on top, number block below (5 columns x 8 rows).
pub const ROWS: [[KeyDef; 5]; 8] = [
    [
        k("MODE", Key::ToggleAngle, Kind::Toggle),
        k("d/dx", Key::Insert("deriv("), Kind::Fn),
        k("GRAPH", Key::ToggleGraph, Kind::Toggle),
        k("HIST", Key::ToggleHistory, Kind::Toggle),
        k(SD_LABEL, Key::ToggleDecimal, Kind::Toggle),
    ],
    [
        k("x²", Key::Insert("^2"), Kind::Fn),
        k("x^", Key::Insert("^"), Kind::Fn),
        k("√", Key::Insert("sqrt("), Kind::Fn),
        k("log", Key::Insert("log("), Kind::Fn),
        k("ln", Key::Insert("ln("), Kind::Fn),
    ],
    [
        k("sin", Key::Insert("sin("), Kind::Fn),
        k("cos", Key::Insert("cos("), Kind::Fn),
        k("tan", Key::Insert("tan("), Kind::Fn),
        k("(", Key::Insert("("), Kind::Fn),
        k(")", Key::Insert(")"), Kind::Fn),
    ],
    [
        k("π", Key::Insert("π"), Kind::Fn),
        k("e", Key::Insert("e"), Kind::Fn),
        k("x", Key::Insert("x"), Kind::Fn),
        k(",", Key::Insert(","), Kind::Fn),
        k("a/b", Key::Insert("/"), Kind::Fn),
    ],
    [
        k("7", Key::Insert("7"), Kind::Num),
        k("8", Key::Insert("8"), Kind::Num),
        k("9", Key::Insert("9"), Kind::Num),
        k("DEL", Key::Back, Kind::Accent),
        k("AC", Key::Clear, Kind::Accent),
    ],
    [
        k("4", Key::Insert("4"), Kind::Num),
        k("5", Key::Insert("5"), Kind::Num),
        k("6", Key::Insert("6"), Kind::Num),
        k("×", Key::Insert("×"), Kind::Op),
        k("÷", Key::Insert("÷"), Kind::Op),
    ],
    [
        k("1", Key::Insert("1"), Kind::Num),
        k("2", Key::Insert("2"), Kind::Num),
        k("3", Key::Insert("3"), Kind::Num),
        k("+", Key::Insert("+"), Kind::Op),
        k("−", Key::Insert("-"), Kind::Op),
    ],
    [
        k("0", Key::Insert("0"), Kind::Num),
        k(".", Key::Insert("."), Kind::Num),
        k("(−)", Key::Insert("-"), Kind::Op),
        k("Ans", Key::Ans, Kind::Op),
        k("=", Key::Eval, Kind::Equals),
    ],
];
