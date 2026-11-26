use anyhow::Result;

use std::io::{Write as _, stdin, stdout};

use r8::{BEQ, Cpu, DEC_B, HALT, JMP, LD_A, LD_B, TRAP};

fn main() -> Result<()> {
    let mut cpu = Cpu::default();
    cpu.load_program(&[LD_A, 65, LD_B, 10, TRAP, 32, DEC_B, BEQ, 3, JMP, 4, 0, HALT])?;
    let mut buffer = String::new();
    println!("  PC  A  B Z NEXT");
    loop {
        let opcode = cpu
            .mem
            .get(usize::from(cpu.pc))
            .copied()
            .unwrap_or_default();
        print!(
            "{:04} {:02} {:02} {}  {opcode:3} >",
            cpu.pc,
            cpu.a,
            cpu.b,
            u8::from(cpu.zero)
        );
        stdout().flush()?;
        stdin().read_line(&mut buffer)?;
        if buffer.trim() == "g" {
            cpu.run();
        } else {
            cpu.step();
        }
    }
}
