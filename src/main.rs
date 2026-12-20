use rytecode_vm::{Vm, parse_program};
use std::{env, error::Error, fs, io};

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).unwrap_or_else(|| "helloworl.asm".into());
    let src = fs::read_to_string(&path)?;

    let mut vm = Vm::new(parse_program(&src)?);
    vm.run(&mut io::stdout().lock())?;

    Ok(())
}
