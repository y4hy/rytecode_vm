pub mod error;

use crate::error::{ParseInstructionError, ParseOpError, ParseProgramError, VmError};
use std::io::Write;
use std::str::FromStr;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Op {
    Push,
    Pop,
    Add,
    Sub,
    Mul,
    Div,
    Jump,
    Print,
}

impl Op {
    fn takes_arg(self) -> bool {
        matches!(self, Op::Push | Op::Jump)
    }
}

impl FromStr for Op {
    type Err = ParseOpError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "push" => Ok(Op::Push),
            "pop" => Ok(Op::Pop),
            "add" => Ok(Op::Add),
            "sub" => Ok(Op::Sub),
            "mul" => Ok(Op::Mul),
            "div" => Ok(Op::Div),
            "print" => Ok(Op::Print),
            "jump" => Ok(Op::Jump),
            _ => Err(ParseOpError::UnknownOp(s.into())),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Arg {
    Int(i32),
    Null,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub op: Op,
    pub arg: Arg,
}

impl Instruction {
    fn operand(&self) -> Result<i32, VmError> {
        match self.arg {
            Arg::Int(n) => Ok(n),
            Arg::Null => Err(VmError::MissingOperand(self.op)),
        }
    }
}

impl FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(l: &str) -> Result<Self, Self::Err> {
        let mut parts = l.split_whitespace();
        let op: Op = parts.next().ok_or(ParseInstructionError::Empty)?.parse()?;
        let raw_arg = parts.next();
        if parts.next().is_some() {
            return Err(ParseInstructionError::TooManyTokens);
        }

        let arg = match (op.takes_arg(), raw_arg) {
            (true, Some(s)) => Arg::Int(s.parse()?),
            (true, None) => return Err(ParseInstructionError::MissingArgument(op)),
            (false, None) => Arg::Null,
            (false, Some(_)) => return Err(ParseInstructionError::UnexpectedArgument(op)),
        };

        Ok(Instruction { op, arg })
    }
}

pub fn parse_program(src: &str) -> Result<Vec<Instruction>, ParseProgramError> {
    let mut program = Vec::new();
    for (i, raw) in src.lines().enumerate() {
        let line = raw.split(['#', ';']).next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let ins = line
            .parse::<Instruction>()
            .map_err(|source| ParseProgramError {
                line: i + 1,
                source,
            })?;
        program.push(ins);
    }
    Ok(program)
}

pub struct Stack(Vec<i32>);

impl Stack {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn push(&mut self, n: i32) {
        self.0.push(n);
    }

    pub fn pop(&mut self) -> Result<i32, VmError> {
        self.0.pop().ok_or(VmError::StackUnderflow)
    }

    pub fn pop_pair(&mut self) -> Result<(i32, i32), VmError> {
        let right = self.pop()?;
        let left = self.pop()?;
        Ok((left, right))
    }
}

impl Default for Stack {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Vm {
    program: Vec<Instruction>,
    pc: usize,
    stack: Stack,
}

impl Vm {
    pub fn new(program: Vec<Instruction>) -> Self {
        Self {
            program,
            pc: 0,
            stack: Stack::new(),
        }
    }

    pub fn run<W: Write>(&mut self, out: &mut W) -> Result<(), VmError> {
        while self.pc < self.program.len() {
            let ins = self.program[self.pc];
            self.pc += 1;

            match ins.op {
                Op::Push => {
                    let n = ins.operand()?;
                    self.stack.push(n);
                }
                Op::Pop => {
                    self.stack.pop()?;
                }
                Op::Add => self.arith(i32::checked_add)?,
                Op::Sub => self.arith(i32::checked_sub)?,
                Op::Mul => self.arith(i32::checked_mul)?,
                Op::Div => {
                    let (left, right) = self.stack.pop_pair()?;
                    if right == 0 {
                        return Err(VmError::DivideByZero);
                    }
                    let result = left.checked_div(right).ok_or(VmError::Overflow)?;
                    self.stack.push(result);
                }
                Op::Jump => {
                    let n = ins.operand()?;
                    self.pc = self.jump_target(n)?;
                }
                Op::Print => {
                    let v = self.stack.pop()?;
                    writeln!(out, "{v}")?;
                }
            }
        }
        Ok(())
    }

    fn arith(&mut self, f: fn(i32, i32) -> Option<i32>) -> Result<(), VmError> {
        let (left, right) = self.stack.pop_pair()?;
        let result = f(left, right).ok_or(VmError::Overflow)?;
        self.stack.push(result);
        Ok(())
    }

    /// A target equal to the program length is allowed: it means "halt".
    fn jump_target(&self, n: i32) -> Result<usize, VmError> {
        usize::try_from(n)
            .ok()
            .filter(|&t| t <= self.program.len())
            .ok_or(VmError::InvalidJump(n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(src: &str) -> Result<String, VmError> {
        let mut vm = Vm::new(parse_program(src).unwrap());
        let mut out = Vec::new();
        vm.run(&mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }

    #[test]
    fn hello_world_program() {
        let src = "
            PUSH 10   # 0
            PUSH 4
            SUB
            PUSH 8
            PUSH 2
            DIV
            MUL
            PRINT
            PUSH 100  # 8
            PUSH 3
            JUMP 13
            PUSH 999
            PRINT
            SUB       # 13
            PUSH 7
            DIV
            PUSH 50
            PUSH 1
            POP
            ADD
            PRINT
        ";
        assert_eq!(run(src).unwrap(), "24\n63\n");
    }

    #[test]
    fn sub_and_div_operand_order() {
        assert_eq!(run("PUSH 10\nPUSH 4\nSUB\nPRINT").unwrap(), "6\n");
        assert_eq!(run("PUSH 4\nPUSH 10\nSUB\nPRINT").unwrap(), "-6\n");
        assert_eq!(run("PUSH 8\nPUSH 2\nDIV\nPRINT").unwrap(), "4\n");
    }

    #[test]
    fn jump_skips_instructions() {
        assert_eq!(run("JUMP 2\nPUSH 1\nPUSH 7\nPRINT").unwrap(), "7\n");
    }

    #[test]
    fn jump_to_end_halts() {
        assert_eq!(run("JUMP 1").unwrap(), "");
    }

    #[test]
    fn bad_jump_targets() {
        assert!(matches!(run("JUMP -1"), Err(VmError::InvalidJump(-1))));
        assert!(matches!(run("JUMP 5"), Err(VmError::InvalidJump(5))));
    }

    #[test]
    fn stack_underflow() {
        assert!(matches!(run("POP"), Err(VmError::StackUnderflow)));
        assert!(matches!(run("PUSH 1\nADD"), Err(VmError::StackUnderflow)));
        assert!(matches!(run("PRINT"), Err(VmError::StackUnderflow)));
    }

    #[test]
    fn arithmetic_errors() {
        assert!(matches!(
            run("PUSH 1\nPUSH 0\nDIV"),
            Err(VmError::DivideByZero)
        ));
        assert!(matches!(
            run("PUSH 2147483647\nPUSH 1\nADD"),
            Err(VmError::Overflow)
        ));
        assert!(matches!(
            run("PUSH 50000\nPUSH 50000\nMUL"),
            Err(VmError::Overflow)
        ));
        assert!(matches!(
            run("PUSH -2147483648\nPUSH -1\nDIV"),
            Err(VmError::Overflow)
        ));
    }

    #[test]
    fn parse_errors() {
        assert!(parse_program("JUMP").is_err());
        assert!(parse_program("PUSH").is_err());
        assert!(parse_program("ADD 3").is_err());
        assert!(parse_program("POP 5").is_err());
        assert!(parse_program("PUSH 1 2").is_err());
        assert!(parse_program("FOO").is_err());
        assert!(parse_program("PUSH abc").is_err());
    }

    #[test]
    fn comments_and_blank_lines() {
        assert_eq!(run("# hi\n\n  PUSH   1 ; x\nPRINT\n").unwrap(), "1\n");
    }
}
