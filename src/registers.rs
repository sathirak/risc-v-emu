use num_derive::FromPrimitive;
use num_traits::FromPrimitive;
use std::collections::HashMap;

use crate::bit::BitField;

pub type RegisterBit = BitField<32>;

#[allow(dead_code)]
#[repr(u8)]
#[derive(Clone, Debug, PartialEq, Hash, Eq, FromPrimitive)]
pub enum GprIndex {
    /// x0: Hard-wired zero. Always returns 0 and writes are ignored.
    Zero = 0,
    /// x1 (ra): Return Address. Holds the address to return to after a function call. (Caller-saved)
    Ra = 1,
    /// x2 (sp): Stack Pointer. Points to the current top of the stack. (Callee-saved)
    Sp = 2,
    /// x3 (gp): Global Pointer. Used to access global variables efficiently.
    Gp = 3,
    /// x4 (tp): Thread Pointer. Used for thread-local storage.
    Tp = 4,
    /// x5 (t0): Temporary/Alternate Link Register. (Caller-saved)
    T0 = 5,
    /// x6 (t1): Temporary register. (Caller-saved)
    T1 = 6,
    /// x7 (t2): Temporary register. (Caller-saved)
    T2 = 7,
    /// x8 (s0/fp): Saved Register / Frame Pointer. (Callee-saved)
    S0 = 8,
    /// x9 (s1): Saved Register. (Callee-saved)
    S1 = 9,
    /// x10 (a0): Function Argument 0 / Return Value 0. (Caller-saved)
    A0 = 10,
    /// x11 (a1): Function Argument 1 / Return Value 1. (Caller-saved)
    A1 = 11,
    /// x12 (a2): Function Argument 2. (Caller-saved)
    A2 = 12,
    /// x13 (a3): Function Argument 3. (Caller-saved)
    A3 = 13,
    /// x14 (a4): Function Argument 4. (Caller-saved)
    A4 = 14,
    /// x15 (a5): Function Argument 5. (Caller-saved)
    A5 = 15,
    /// x16 (a6): Function Argument 6. (Caller-saved)
    A6 = 16,
    /// x17 (a7): Function Argument 7. (Caller-saved)
    A7 = 17,
    /// x18 (s2): Saved Register. (Callee-saved)
    S2 = 18,
    /// x19 (s3): Saved Register. (Callee-saved)
    S3 = 19,
    /// x20 (s4): Saved Register. (Callee-saved)
    S4 = 20,
    /// x21 (s5): Saved Register. (Callee-saved)
    S5 = 21,
    /// x22 (s6): Saved Register. (Callee-saved)
    S6 = 22,
    /// x23 (s7): Saved Register. (Callee-saved)
    S7 = 23,
    /// x24 (s8): Saved Register. (Callee-saved)
    S8 = 24,
    /// x25 (s9): Saved Register. (Callee-saved)
    S9 = 25,
    /// x26 (s10): Saved Register. (Callee-saved)
    S10 = 26,
    /// x27 (s11): Saved Register. (Callee-saved)
    S11 = 27,
    /// x28 (t3): Temporary register. (Caller-saved)
    T3 = 28,
    /// x29 (t4): Temporary register. (Caller-saved)
    T4 = 29,
    /// x30 (t5): Temporary register. (Caller-saved)
    T5 = 30,
    /// x31 (t6): Temporary register. (Caller-saved)
    T6 = 31,
}

/// Each register is 32 bits wide.
#[derive(Debug, Clone, Default)]
pub struct Registers {
    /// General Purpose Registers
    gpr: HashMap<GprIndex, RegisterBit>,
    pc: RegisterBit,
}

impl Registers {
    pub fn modular(gpr: HashMap<GprIndex, RegisterBit>, pc: RegisterBit) -> Self {
        Self { gpr, pc }
    }
    pub fn read_gpr(&self, gpr: GprIndex) -> RegisterBit {
        self.gpr.get(&gpr).copied().unwrap_or_default()
    }

    pub fn write_gpr(&mut self, gpr: GprIndex, value: RegisterBit) {
        if gpr == GprIndex::Zero {
            return;
        }
        self.gpr.insert(gpr, value);
    }

    pub fn read_pc(&self) -> BitField<32> {
        self.pc
    }

    pub fn write_pc(&mut self, value: RegisterBit) {
        self.pc = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_traits::FromPrimitive; // Required for GprIndex::from_u8

    #[test]
    fn test_register_behavior() {
        let mut regs = Registers::default();

        // 1. Test Writing and Reading a standard register (x1 / Ra)
        let test_val = RegisterBit::from_u64(0xDEADBEEF);
        regs.write_gpr(GprIndex::Ra, test_val);

        assert_eq!(regs.read_gpr(GprIndex::Ra).to_u64(), 0xDEADBEEF);

        // 2. Test the x0 (Zero) Invariant
        // Even if we try to write 0xFFFFFFFF to x0, it must remain 0.
        let big_val = RegisterBit::from_u64(0xFFFFFFFF);
        regs.write_gpr(GprIndex::Zero, big_val);

        assert_eq!(
            regs.read_gpr(GprIndex::Zero).to_u64(),
            0,
            "x0 must be hard-wired to zero"
        );

        // 3. Test Program Counter (PC)
        let pc_val = RegisterBit::from_u64(0x1000);
        regs.write_pc(pc_val);

        assert_eq!(regs.read_pc().to_u64(), 0x1000);
    }

    #[test]
    fn test_gpr_enum_mapping() {
        // Test that our num_derive logic works with the indexes
        let idx = 10u8; // A0
        let gpr_enum = GprIndex::from_u8(idx).expect("Should be a valid register");

        assert_eq!(gpr_enum, GprIndex::A0);
        assert_eq!(gpr_enum as u8, 10);
    }
}
