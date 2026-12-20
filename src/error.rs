use crate::Op;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseOpError {
    #[error("unknown operator: {0}")]
    UnknownOp(String),
}

#[derive(Debug, Error)]
pub enum ParseInstructionError {
    #[error("empty instruction")]
    Empty,
    #[error(transparent)]
    Op(#[from] ParseOpError),
    #[error("{0:?} requires a numeric argument")]
    MissingArgument(Op),
    #[error("{0:?} takes no argument")]
    UnexpectedArgument(Op),
    #[error("unexpected extra tokens after instruction")]
    TooManyTokens,
    #[error("invalid number: {0}")]
    BadNumber(#[from] std::num::ParseIntError),
}

#[derive(Debug, Error)]
#[error("line {line}: {source}")]
pub struct ParseProgramError {
    pub line: usize,
    #[source]
    pub source: ParseInstructionError,
}

#[derive(Debug, Error)]
pub enum VmError {
    #[error("stack underflow")]
    StackUnderflow,
    #[error("division by zero")]
    DivideByZero,
    #[error("arithmetic overflow")]
    Overflow,
    #[error("invalid jump target: {0}")]
    InvalidJump(i32),
    #[error("{0:?} is missing its argument")]
    MissingOperand(Op),
    #[error("output error: {0}")]
    Io(#[from] std::io::Error),
}
