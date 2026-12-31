use anyhow::{Context as _, Result};

pub const ADD_A: u8 = 80;
pub const ADD_B: u8 = 81;
pub const AND_A: u8 = 0x80;
pub const AND_B: u8 = 0x81;
pub const BCC: u8 = 0xF4;
pub const BCS: u8 = 0xF3;
pub const BEQ: u8 = 241;
pub const BNE: u8 = 0xF2;
pub const BRA: u8 = 240;
pub const CALL: u8 = 0xF8;
pub const CLC: u8 = 0x04;
pub const CMP_A: u8 = 112;
pub const CMP_B: u8 = 113;
pub const DEC_A: u8 = 64;
pub const DEC_B: u8 = 65;
pub const HALT: u8 = 0;
pub const INC_A: u8 = 48;
pub const INC_B: u8 = 49;
pub const JMP: u8 = 247;
pub const LD_A: u8 = 16;
pub const LD_B: u8 = 17;
pub const LD_NN_A: u8 = 0x20;
pub const LD_NN_B: u8 = 0x21;
pub const LD_R1R2: u8 = 0x1E;
pub const LSR: u8 = 0xC2;
pub const POP_A: u8 = 0xE0;
pub const POP_B: u8 = 0xE1;
pub const POP_PS: u8 = 0xEC;
pub const PUSH_A: u8 = 0xD0;
pub const PUSH_B: u8 = 0xD1;
pub const PUSH_PS: u8 = 0xDC;
pub const RET: u8 = 0x07;
pub const SEC: u8 = 0x03;
pub const SUB_A: u8 = 0x60;
pub const SUB_B: u8 = 0x61;
pub const TRAP: u8 = 249;

pub const REG_A: u8 = 0;
pub const REG_B: u8 = 1;

/// Represents the state of the CPU.
#[expect(clippy::min_ident_chars, reason = "some regs have single-letter names")]
#[derive(Debug)]
pub struct Cpu {
    /// Register A.
    pub a: u8,
    /// Register B.
    pub b: u8,
    /// Carry flag.
    pub carry: bool,
    /// Contents of the computer's memory.
    pub mem: [u8; 65536],
    /// Program counter.
    pub pc: u16,
    /// Stack pointer.
    pub sp: u16,
    /// Zero flag.
    pub zero: bool,
}

impl Default for Cpu {
    fn default() -> Self {
        Self {
            a: 0,
            b: 0,
            carry: false,
            mem: [0; 65536],
            pc: 0,
            sp: 0,
            zero: false,
        }
    }
}

impl Cpu {
    #[expect(clippy::as_conversions, reason = "displacement is signed")]
    #[expect(clippy::cast_possible_wrap, reason = "ditto")]
    #[expect(clippy::cast_sign_loss, reason = "ditto")]
    /// Adjust PC by the signed displacement.
    pub fn branch(&mut self, displacement: u8) {
        self.pc = self.pc.wrapping_add(displacement as i8 as u16);
    }

    /// Returns the value at PC, and increments PC.
    pub fn fetch(&mut self) -> u8 {
        let address = usize::from(self.pc);
        let value = self.mem.get(address).copied().unwrap_or_default();
        self.pc = self.pc.wrapping_add(1);
        value
    }

    /// Returns the 16-bit value at PC, and double-increments PC.
    pub fn fetch16(&mut self) -> u16 {
        let lo = self.fetch();
        let hi = self.fetch();
        u16::from_le_bytes([lo, hi])
    }

    /// Gets the value of `reg`.
    pub fn get_register(&mut self, reg: u8) -> u8 {
        match reg {
            REG_A => self.a,
            REG_B => self.b,
            _ => unreachable!("invalid register ID {reg}"),
        }
    }

    /// Loads `program` into memory and sets PC to the start address.
    ///
    /// # Errors
    ///
    /// * If the program does not fit in memory.
    pub fn load_program(&mut self, program: &[u8]) -> Result<()> {
        let start: usize = 256;
        let end = start.wrapping_add(program.len());
        let mem = self.mem.get_mut(start..end).context("program too long")?;
        mem.copy_from_slice(program);
        self.pc = 256;
        Ok(())
    }

    /// Pops the top value from the stack, updating SP.
    pub fn pop(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        let addr = self.sp;
        self.mem.get(usize::from(addr)).copied().unwrap_or_default()
    }

    /// Pushes `value` to the stack, updating SP.
    pub fn push(&mut self, value: u8) {
        self.store(self.sp, value);
        self.sp = self.sp.wrapping_sub(1);
    }

    /// Runs the CPU until halted.
    pub fn run(&mut self) {
        while self.step() {}
    }

    /// Sets `reg` to `value`.
    pub fn set_register(&mut self, reg: u8, value: u8) {
        match reg {
            REG_A => self.a = value,
            REG_B => self.b = value,
            _ => unreachable!("invalid register ID {reg}"),
        }
    }

    /// Fetches and executes the next instruction from memory.
    ///
    /// Returns `false` if that instruction was `halt`, or `true` otherwise.
    #[expect(clippy::too_many_lines, reason = "just enough lines")]
    pub fn step(&mut self) -> bool {
        let opcode = self.fetch();
        let target = get_target(opcode);
        match opcode {
            ADD_A | ADD_B => {
                let operand = self.fetch();
                let value = self.get_register(target);
                let (tmp, carry1) = value.overflowing_add(operand);
                let (result, carry2) = tmp.overflowing_add(u8::from(self.carry));
                self.set_register(target, result);
                self.update_zero(result);
                self.carry = carry1 || carry2;
            }
            AND_A | AND_B => {
                let operand = self.fetch();
                let value = self.get_register(target) & operand;
                self.set_register(target, value);
                self.update_zero(value);
            }
            BCC => {
                let displacement = self.fetch();
                if !self.carry {
                    self.branch(displacement);
                }
            }
            BCS => {
                let displacement = self.fetch();
                if self.carry {
                    self.branch(displacement);
                }
            }
            BEQ => {
                let displacement = self.fetch();
                if self.zero {
                    self.branch(displacement);
                }
            }
            BNE => {
                let displacement = self.fetch();
                if !self.zero {
                    self.branch(displacement);
                }
            }
            BRA => {
                let displacement = self.fetch();
                self.branch(displacement);
            }
            CALL => {
                let addr = self.fetch16();
                let [lo, hi] = self.pc.to_le_bytes();
                self.push(hi);
                self.push(lo);
                self.pc = addr;
            }
            CLC => self.carry = false,
            CMP_A | CMP_B => {
                let operand = self.fetch();
                let value = self.get_register(target);
                let (result, borrow) = value.overflowing_sub(operand);
                self.update_zero(result);
                self.carry = !borrow;
            }
            DEC_A | DEC_B => {
                let mut value = self.get_register(target);
                value = value.wrapping_sub(1);
                self.set_register(target, value);
                self.update_zero(value);
            }
            HALT => return false,
            INC_A | INC_B => {
                let mut value = self.get_register(target);
                value = value.wrapping_add(1);
                self.set_register(target, value);
                self.update_zero(value);
            }
            JMP => {
                self.pc = self.fetch16();
            }
            LD_A | LD_B => {
                let operand = self.fetch();
                self.set_register(target, operand);
                self.update_zero(operand);
            }
            LD_NN_A | LD_NN_B => {
                let addr = self.fetch16();
                let value = self.get_register(target);
                self.store(addr, value);
            }
            LD_R1R2 => {
                let operand = self.fetch();
                let target = get_target(operand);
                let value = self.get_register(operand >> 4);
                self.set_register(target, value);
                self.update_zero(value);
            }
            LSR => {
                let operand = self.fetch();
                let target = get_target(operand);
                let shift = (operand >> 4).clamp(1, 8);
                let mut value = self.get_register(target);
                value = value.unbounded_shr(u32::from(shift));
                self.set_register(target, value);
                self.update_zero(value);
            }
            POP_A | POP_B => {
                let value = self.pop();
                self.set_register(target, value);
            }
            POP_PS => {
                let value = self.pop();
                self.zero = value & 0x02 != 0;
                self.carry = value & 0x01 != 0;
            }
            PUSH_A | PUSH_B => {
                let value = self.get_register(target);
                self.push(value);
            }
            PUSH_PS => {
                let value = (u8::from(self.zero) << 1) | u8::from(self.carry);
                self.push(value);
            }
            RET => {
                let addr_lo = self.pop();
                let addr_hi = self.pop();
                self.pc = u16::from_le_bytes([addr_lo, addr_hi]);
            }
            SEC => self.carry = true,
            SUB_A | SUB_B => {
                let operand = self.fetch();
                let value = self.get_register(target);
                let (tmp, borrow1) = value.overflowing_sub(operand);
                let (result, borrow2) = tmp.overflowing_sub(u8::from(!self.carry));
                self.set_register(target, result);
                self.update_zero(result);
                self.carry = !borrow1 && !borrow2;
            }
            TRAP => {
                let operand = self.fetch();
                if operand == 32 {
                    print!("{}", char::from(self.a));
                }
            }
            _ => {}
        }
        true
    }

    /// Stores `value` in memory at `addr`.
    ///
    /// # Panics
    ///
    /// * If `addr` is out of range.
    pub fn store(&mut self, addr: u16, value: u8) {
        let loc = self
            .mem
            .get_mut(usize::from(addr))
            .expect("address out of range");
        *loc = value;
    }

    /// Sets or clears the zero flag based on `value`.
    pub fn update_zero(&mut self, value: u8) {
        self.zero = value == 0;
    }
}

/// Returns the target register ID for `opcode`.
#[must_use]
pub fn get_target(opcode: u8) -> u8 {
    opcode & 0b0000_1111
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "tests")]
mod tests {
    use super::*;

    macro_rules! assert_eq_hex {
        ( $got:expr, $want:expr, $msg:expr ) => {
            assert_eq!(
                $got, $want,
                "{}: want {:#04X}, got {:#04X}",
                $msg, $want, $got,
            );
        };
    }

    macro_rules! assert_eq_hex16 {
        ( $got:expr, $want:expr, $msg:expr ) => {
            assert_eq!(
                $got, $want,
                "{}: want {:#06X}, got {:#06X}",
                $msg, $want, $got,
            );
        };
    }

    #[test]
    fn default_correctly_initialises_cpu() {
        let cpu = Cpu::default();
        assert_eq!(cpu.a, 0, "wrong initial A");
        assert_eq!(cpu.b, 0, "wrong initial B");
        assert_eq!(cpu.pc, 0, "wrong initial PC");
        assert_eq!(cpu.zero, false, "wrong initial zero flag");
        assert_eq!(cpu.carry, false, "wrong initial carry flag");
        assert_eq!(*cpu.mem.first().unwrap(), 0, "wrong memory contents");
    }

    #[test]
    fn step_increments_pc() {
        let mut cpu = Cpu::default();
        cpu.step();
        assert_eq!(cpu.pc, 1, "wrong PC after step()");
        cpu.step();
        assert_eq!(cpu.pc, 2, "wrong PC after step()");
    }

    #[test]
    fn inc_increments_register() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[INC_A, INC_B, HALT]).unwrap();
        cpu.b = 1;
        cpu.zero = true;
        cpu.run();
        assert_eq!(cpu.a, 1, "wrong A");
        assert_eq!(cpu.b, 2, "wrong B");
        assert_eq!(cpu.zero, false, "zero not cleared");
    }

    #[test]
    fn a_goes_from_255_to_0() {
        let mut cpu = Cpu::default();
        cpu.a = 255;
        cpu.load_program(&[INC_A, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.a, 0, "wrong A after `inc a` past 255");
        assert_eq!(cpu.zero, true, "zero not set");
    }

    #[test]
    fn dec_decrements_register() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[DEC_A, HALT]).unwrap();
        cpu.a = 0;
        cpu.zero = true;
        cpu.run();
        assert_eq!(cpu.a, 255, "wrong A after `dec a` below 0");
        assert_eq!(cpu.zero, false, "zero not cleared");
        cpu.load_program(&[DEC_B, HALT]).unwrap();
        cpu.b = 1;
        cpu.run();
        assert_eq!(cpu.b, 0, "wrong B");
        assert_eq!(cpu.zero, true, "zero not set");
    }

    #[test]
    fn dec_sets_zero_flag() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[DEC_A, HALT]).unwrap();
        cpu.a = 1;
        cpu.run();
        assert_eq!(cpu.zero, true, "zero not set");
    }

    #[test]
    fn pc_goes_from_65535_to_0() {
        let mut cpu = Cpu::default();
        cpu.pc = 65535;
        cpu.step();
        assert_eq!(cpu.pc, 0, "wrong PC after 65535");
    }

    #[test]
    fn memory_is_bytes() {
        let mut cpu = Cpu::default();
        cpu.mem[0] = 0_u8;
        assert_eq!(cpu.mem[0], 0, "wrong memory contents");
    }

    #[test]
    fn run_runs_until_halted() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[INC_A, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.a, 1, "wrong A after `inc a`");
        assert_eq!(cpu.pc, 258, "wrong PC after run()");
    }

    #[test]
    fn ld_loads_accumulator() {
        let mut cpu = Cpu::default();
        cpu.a = 10;
        cpu.zero = true;
        cpu.load_program(&[LD_A, 5, LD_B, 6, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.a, 5, "wrong A after `ld a`");
        assert_eq!(cpu.b, 6, "wrong B after `ld b`");
        assert_eq!(cpu.pc, 261, "wrong PC after run()");
        assert_eq!(cpu.zero, false, "zero not cleared");
    }

    #[test]
    fn ld_sets_zero_flag() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 0, HALT]).unwrap();
        cpu.a = 10;
        cpu.run();
        assert_eq!(cpu.zero, true, "zero not set");
        cpu.zero = false;
        cpu.load_program(&[LD_B, 0, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.zero, true, "zero not set");
    }

    #[test]
    fn ld_r1r2_loads_register_from_register() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[
            LD_A, 0xFF, LD_R1R2, 0x01, // ld b, a
            HALT,
        ])
        .unwrap();
        cpu.run();
        assert_eq_hex!(cpu.b, 0xFF, "wrong B");
        cpu.load_program(&[
            LD_B, 0x00, LD_A, 0x01, // Z=0
            LD_R1R2, 0x10, // ld a, b
            HALT,
        ])
        .unwrap();
        cpu.run();
        assert_eq_hex!(cpu.a, 0x00, "wrong A");
        assert_eq!(cpu.zero, true, "zero not set");
    }

    #[test]
    fn store_register_stores_register_to_address() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[
            LD_A, 0x88, LD_NN_A, 0xFF, 0xBF, // ld 0xBFFF, a
            LD_B, 0x42, LD_NN_B, 0xFE, 0xBF, // ld 0xBFFF, a
            HALT,
        ])
        .unwrap();
        cpu.run();
        assert_eq_hex!(cpu.mem[0xBFFF], 0x88, "wrong [0xBFFF]");
        assert_eq_hex!(cpu.mem[0xBFFE], 0x42, "wrong [0xBFFE]");
    }

    #[test]
    fn add_adds_to_register() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[CLC, ADD_A, 2, CLC, ADD_B, 2, HALT])
            .unwrap();
        cpu.a = 1;
        cpu.zero = true;
        cpu.run();
        assert_eq!(cpu.a, 3, "wrong A");
        assert_eq!(cpu.b, 2, "wrong B");
        assert_eq!(cpu.pc, 263, "wrong PC after run()");
        assert_eq!(cpu.zero, false, "zero not cleared");
        assert_eq!(cpu.carry, false, "carry not cleared");
    }

    #[test]
    fn add_sets_zero_and_carry_flag() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[CLC, ADD_A, 255, HALT]).unwrap();
        cpu.a = 1;
        cpu.run();
        assert_eq!(cpu.zero, true, "zero not set");
        assert_eq!(cpu.carry, true, "carry not set");
    }

    #[test]
    fn add_includes_carry() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 0x00, CLC, ADD_A, 0x01, HALT])
            .unwrap();
        cpu.run();
        assert_eq!(cpu.a, 1, "wrong A");
        assert_eq!(cpu.carry, false, "carry not cleared");
        cpu.carry = true;
        cpu.load_program(&[LD_A, 0x00, ADD_A, 0x01, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.a, 2, "wrong A");
        assert_eq!(cpu.carry, false, "carry not cleared");
        cpu.load_program(&[LD_A, 0xFF, ADD_A, 0x01, HALT]).unwrap();
        cpu.carry = false;
        cpu.run();
        assert_eq!(cpu.a, 0, "wrong A");
        assert_eq!(cpu.carry, true, "carry not set");
        cpu.load_program(&[LD_A, 0xFF, ADD_A, 0x00, HALT]).unwrap();
        cpu.carry = true;
        cpu.run();
        assert_eq!(cpu.a, 0, "wrong A");
        assert_eq!(cpu.carry, true, "carry not set");
    }

    #[test]
    fn sub_subtracts_from_register() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[
            LD_A, 0x05, SEC, SUB_A, 0x01, LD_B, 0x01, SEC, SUB_B, 0x05, HALT,
        ])
        .unwrap();
        cpu.run();
        assert_eq_hex!(cpu.a, 0x04, "wrong A");
        assert_eq_hex!(cpu.b, 0xFC, "wrong B");
        assert_eq!(cpu.carry, false, "carry not cleared");
    }

    #[test]
    fn sub_updates_zero_and_carry_flags() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 0x01, SEC, SUB_A, 0x01, HALT])
            .unwrap();
        cpu.run();
        assert_eq!(cpu.zero, true, "zero not set");
        assert_eq!(cpu.carry, true, "carry not set");
        cpu.load_program(&[LD_B, 0x00, SEC, SUB_B, 0x01, HALT])
            .unwrap();
        cpu.run();
        assert_eq!(cpu.zero, false, "zero not cleared");
        assert_eq!(cpu.carry, false, "carry not cleared");
    }

    #[test]
    fn sub_includes_borrow() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 0x05, CLC, SUB_A, 0x01, HALT])
            .unwrap();
        cpu.run();
        assert_eq!(cpu.a, 3, "wrong A");
        assert_eq!(cpu.carry, true, "carry not set");
        cpu.load_program(&[LD_B, 0x00, CLC, SUB_B, 0x01, HALT])
            .unwrap();
        cpu.run();
        assert_eq!(cpu.b, 0xFE, "wrong B");
        assert_eq!(cpu.carry, false, "carry not cleared");
    }

    #[test]
    fn jmp_jumps_to_specified_address() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[JMP, 4, 0, HALT, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.pc, 5, "wrong PC after run()");
    }

    #[test]
    fn call_pushes_pc_and_jumps_to_address() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[CALL, 0x04, 0x01, HALT, HALT]).unwrap();
        cpu.sp = 0x01FF;
        cpu.run();
        assert_eq_hex16!(cpu.pc, 0x0105, "wrong PC");
        assert_eq_hex!(cpu.mem[0x01FF], 0x01, "wrong [0x01FF]");
        assert_eq_hex!(cpu.mem[0x01FE], 0x03, "wrong [0x01FE]");
        assert_eq_hex16!(cpu.sp, 0x01FD, "wrong SP");
    }

    #[test]
    fn ret_jumps_to_address_from_stack() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[RET, HALT, HALT]).unwrap();
        cpu.store(0x01FF, 0x01);
        cpu.store(0x01FE, 0x02);
        cpu.sp = 0x01FD;
        cpu.run();
        assert_eq_hex16!(cpu.pc, 0x0103, "wrong PC");
        assert_eq_hex16!(cpu.sp, 0x01FF, "wrong SP");
    }

    #[test]
    fn bra_always_branches() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[BRA, 1, HALT, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.pc, 260, "wrong PC");
    }

    #[test]
    fn branches_allow_negative_displacement() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[BRA, 0x01, HALT, BRA, 0xFD, HALT])
            .unwrap();
        cpu.run();
        assert_eq_hex16!(cpu.pc, 0x0103, "wrong PC");
    }

    #[test]
    fn beq_takes_branch_if_zero_flag_set() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 0, BEQ, 1, HALT, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.pc, 262, "wrong PC");
    }

    #[test]
    fn beq_does_not_take_branch_if_zero_flag_clear() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 1, BEQ, 1, HALT, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.pc, 261, "wrong PC");
    }

    #[test]
    fn bne_takes_branch_if_zero_flag_clear() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 0x01, BNE, 0x01, HALT, HALT])
            .unwrap();
        cpu.run();
        assert_eq_hex16!(cpu.pc, 0x0106, "wrong PC");
    }

    #[test]
    fn bne_does_not_take_branch_if_zero_flag_set() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 0x00, BNE, 0x01, HALT, HALT])
            .unwrap();
        cpu.run();
        assert_eq_hex16!(cpu.pc, 0x0105, "wrong PC");
    }

    #[test]
    fn bcs_takes_branch_if_carry_flag_set() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[SEC, BCS, 1, HALT, HALT]).unwrap();
        cpu.run();
        assert_eq_hex16!(cpu.pc, 0x0105, "wrong PC");
    }

    #[test]
    fn bcs_does_not_take_branch_if_carry_flag_clear() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[CLC, BCS, 1, HALT, HALT]).unwrap();
        cpu.run();
        assert_eq_hex16!(cpu.pc, 0x0104, "wrong PC");
    }

    #[test]
    fn bcc_takes_branch_if_carry_flag_clear() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[CLC, BCC, 0x01, HALT, HALT]).unwrap();
        cpu.run();
        assert_eq_hex16!(cpu.pc, 0x0105, "wrong PC");
    }

    #[test]
    fn bcc_does_not_take_branch_if_carry_flag_set() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[SEC, BCC, 0x01, HALT, HALT]).unwrap();
        cpu.run();
        assert_eq_hex16!(cpu.pc, 0x0104, "wrong PC");
    }

    #[test]
    fn cmp_updates_zero_flag() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 1, CMP_A, 1, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.zero, true, "zero not set");
        cpu.load_program(&[LD_A, 0, CMP_A, 1, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.zero, false, "zero not cleared");
    }

    #[test]
    fn cmp_updates_carry_flag() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 1, CMP_A, 0, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.carry, true, "carry not set");
        cpu.load_program(&[LD_A, 1, CMP_A, 1, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.carry, true, "carry not set");
        cpu.load_program(&[LD_A, 0, CMP_A, 1, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.carry, false, "carry not cleared");
    }

    #[test]
    fn set_register_fn_sets_register_to_given_value() {
        let mut cpu = Cpu::default();
        cpu.set_register(REG_A, 1);
        assert_eq!(cpu.a, 1, "wrong A");
        cpu.set_register(REG_B, 2);
        assert_eq!(cpu.b, 2, "wrong B");
    }

    #[test]
    fn get_register_fn_returns_given_register_value() {
        let mut cpu = Cpu::default();
        cpu.a = 1;
        assert_eq!(cpu.get_register(REG_A), 1, "wrong A");
        cpu.b = 2;
        assert_eq!(cpu.get_register(REG_B), 2, "wrong B");
    }

    #[test]
    fn get_target_fn_returns_target_register_for_opcode() {
        assert_eq!(get_target(ADD_A), REG_A, "wrong target for A");
        assert_eq!(get_target(ADD_B), REG_B, "wrong target for B");
    }

    #[test]
    fn sec_sets_carry() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[SEC, HALT]).unwrap();
        cpu.run();
        assert_eq!(cpu.carry, true, "carry not set");
    }

    #[test]
    fn clc_clears_carry() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[CLC, HALT]).unwrap();
        cpu.carry = true;
        cpu.run();
        assert_eq!(cpu.carry, false, "carry not cleared");
    }

    #[test]
    fn and_masks_register() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[
            LD_A, 0xF4, AND_A, 0x0F, LD_B, 0xC1, CMP_B, 0xC1, // Z=1
            AND_B, 0x8F, HALT,
        ])
        .unwrap();
        cpu.run();
        assert_eq_hex!(cpu.a, 0x04, "wrong A");
        assert_eq_hex!(cpu.b, 0x81, "wrong B");
        assert_eq!(cpu.zero, false, "zero not cleared");
    }

    #[test]
    fn lsr_shifts_register() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[
            LD_A, 0xFF, LSR, 0x10, // lsr a, 0x01
            LD_B, 0x80, LSR, 0x21, // lsr b, 0x02
            HALT,
        ])
        .unwrap();
        cpu.zero = true;
        cpu.run();
        assert_eq_hex!(cpu.a, 0x7F, "wrong A");
        assert_eq_hex!(cpu.b, 0x20, "wrong B");
        assert_eq!(cpu.zero, false, "zero not cleared");
        cpu.load_program(&[
            LD_A, 0x02, LSR, 0x00, // lsr a, 0x00
            LD_B, 0x80, LSR, 0xF1, // lsr b, 0x0F
            HALT,
        ])
        .unwrap();
        cpu.run();
        assert_eq_hex!(cpu.a, 0x01, "wrong A");
        assert_eq_hex!(cpu.b, 0x00, "wrong B");
        assert_eq!(cpu.zero, true, "zero not set");
    }

    #[test]
    fn push_stores_register_to_address_in_sp_and_increments_sp() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[LD_A, 0x42, PUSH_A, LD_B, 0x99, PUSH_B, HALT])
            .unwrap();
        cpu.sp = 0x01FF;
        cpu.run();
        assert_eq_hex!(cpu.mem[0x01FF], 0x42, "wrong [0x01FF]");
        assert_eq_hex!(cpu.mem[0x01FE], 0x99, "wrong [0x01FE]");
        assert_eq_hex16!(cpu.sp, 0x01FD, "wrong SP");
    }

    #[test]
    fn push_ps_stores_flag_state_on_stack() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[
            PUSH_PS, // Z=0, C=0
            SEC, PUSH_PS, // Z=0, C=1
            LD_A, 0x00, PUSH_PS, // Z=1, C=1
            CLC, PUSH_PS, // Z=1, C=0
            HALT,
        ])
        .unwrap();
        cpu.sp = 0x01FF;
        cpu.run();
        assert_eq_hex!(cpu.mem[0x01FF], 0x00, "wrong [0x01FF]");
        assert_eq_hex!(cpu.mem[0x01FE], 0x01, "wrong [0x01FE]");
        assert_eq_hex!(cpu.mem[0x01FD], 0x03, "wrong [0x01FD]");
        assert_eq_hex!(cpu.mem[0x01FC], 0x02, "wrong [0x01FC]");
        assert_eq_hex16!(cpu.sp, 0x01FB, "wrong SP");
    }

    #[test]
    fn pop_increments_sp_and_loads_register_from_address_in_sp() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[POP_A, POP_B, HALT]).unwrap();
        cpu.store(0x01FF, 0x42);
        cpu.store(0x01FE, 0x99);
        cpu.sp = 0x01FD;
        cpu.run();
        assert_eq_hex!(cpu.a, 0x99, "wrong A");
        assert_eq_hex!(cpu.b, 0x42, "wrong B");
        assert_eq_hex16!(cpu.sp, 0x01FF, "wrong SP");
    }

    #[test]
    fn pop_ps_restores_flag_state_from_stack() {
        let mut cpu = Cpu::default();
        cpu.load_program(&[POP_PS, POP_PS, POP_PS, POP_PS, HALT])
            .unwrap();
        cpu.store(0x01FF, 0x00);
        cpu.store(0x01FE, 0x01);
        cpu.store(0x01FD, 0x02);
        cpu.store(0x01FC, 0x03);
        cpu.sp = 0x01FB;
        cpu.step(); // PS=0x03
        assert_eq!(cpu.zero, true, "zero not set");
        assert_eq!(cpu.carry, true, "carry not set");
        cpu.step(); // PS=0x02
        assert_eq!(cpu.zero, true, "zero not set");
        assert_eq!(cpu.carry, false, "carry not cleared");
        cpu.step(); // PS=0x01
        assert_eq!(cpu.zero, false, "zero not cleared");
        assert_eq!(cpu.carry, true, "carry not set");
        cpu.step(); // PS=0x00
        assert_eq!(cpu.zero, false, "zero not cleared");
        assert_eq!(cpu.carry, false, "carry not cleared");
        assert_eq_hex16!(cpu.sp, 0x01FF, "wrong SP");
    }
}
