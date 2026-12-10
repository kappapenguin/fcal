use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalError {
    DivideByZero,
    Domain,
    Overflow,
    VariableUndefined,
    AnsUndefined,
    Unsupported,
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msg = match self {
            EvalError::DivideByZero => "Divide by zero",
            EvalError::Domain => "Domain error",
            EvalError::Overflow => "Overflow",
            EvalError::VariableUndefined => "x is undefined here",
            EvalError::AnsUndefined => "Ans is empty",
            EvalError::Unsupported => "Unsupported operation",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for EvalError {}
