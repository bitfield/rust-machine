use anyhow::Result;

use std::io::{Write as _, stdin, stdout};

use r8::{BEQ, Cpu, DEC_A, HALT, JMP, LD_A};

fn main() -> Result<()> {
    let mut cpu = Cpu::default();
    cpu.load_program(&[LD_A, 10, DEC_A, BEQ, 3, JMP, 2, 0, HALT])?;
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
