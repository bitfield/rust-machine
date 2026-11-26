use anyhow::Result;

use std::io::{Write as _, stdin, stdout};

use r8::{Cpu, HALT, LD_A, TRAP};

fn main() -> Result<()> {
    let mut cpu = Cpu::default();
    cpu.load_program(&[LD_A, 65, TRAP, 32, HALT])?;
    let mut buffer = String::new();
    println!("  PC  A Z NEXT");
    loop {
        let opcode = cpu
            .mem
            .get(usize::from(cpu.pc))
            .copied()
            .unwrap_or_default();
        print!(
            "{:04} {:02} {}  {opcode:3} >",
            cpu.pc,
            cpu.a,
            u8::from(cpu.zero)
        );
        stdout().flush()?;
        stdin().read_line(&mut buffer)?;
        cpu.step();
    }
}
