use anyhow::{Context as _, Result};

use std::{
    env, fs,
    io::{Write as _, stdin, stdout},
};

use r8::Cpu;

const USAGE: &str = "Usage: r8 FILE";

fn main() -> Result<()> {
    let path = env::args().nth(1).context(USAGE)?;
    let program = fs::read(&path).context(path)?;
    let mut cpu = Cpu::default();
    cpu.sp = 0xBFFF;
    cpu.load_program(&program)?;
    let mut buffer = String::new();
    println!("  PC  A  B   SP ZC NEXT");
    loop {
        let opcode = cpu
            .mem
            .get(usize::from(cpu.pc))
            .copied()
            .unwrap_or_default();
        print!(
            "{:04X} {:02X} {:02X} {:04X} {}{}   {opcode:02X} >",
            cpu.pc,
            cpu.a,
            cpu.b,
            cpu.sp,
            u8::from(cpu.zero),
            u8::from(cpu.carry)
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
