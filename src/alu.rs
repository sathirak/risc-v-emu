use core::panic;

use crate::{
    bit::{Bit, BitField},
    circuits::Circuit,
};

// Standard RV32I ALU Control Mapping
pub const ALU_AND: u64 = 0b0000;
pub const ALU_OR: u64 = 0b0001;
pub const ALU_XOR: u64 = 0b0010;
pub const ALU_ADD: u64 = 0b0011;
pub const ALU_SUB: u64 = 0b0100;
pub const ALU_SLL: u64 = 0b0101;
pub const ALU_SRL: u64 = 0b0110;
pub const ALU_SRA: u64 = 0b0111;
pub const ALU_SLT: u64 = 0b1000;
pub const ALU_SLTU: u64 = 0b1001;

pub const BITFIELD_ZERO: BitField<32> = BitField([Bit::Zero; 32]);

pub const BITFIELD_ONE: BitField<32> = {
    let mut bits = [Bit::Zero; 32];
    bits[0] = Bit::One; // Set Bit 0 to One
    BitField(bits)
};

#[derive(Default)]
pub struct ArithmeticLogicUnit {
    input_a: BitField<32>,
    input_b: BitField<32>,
    alu_ctrl: BitField<4>,
    pub result: BitField<32>,
    pub zero_flag: Bit,
    circuit: Circuit,
}

impl ArithmeticLogicUnit {
    /// 0b0000 - Bitwise AND
    pub fn and(&mut self) {
        (0..32).for_each(|i| {
            if self.input_a.to_bits_mut()[i] == Bit::One
                && self.input_b.to_bits_mut()[i] == Bit::One
            {
                self.result.to_bits_mut()[i] = Bit::One;
            } else {
                self.result.to_bits_mut()[i] = Bit::Zero;
            }
        });
    }

    /// 0b0001 - Bitwise OR
    pub fn or(&mut self) {
        (0..32).for_each(|i| {
            if self.input_a.to_bits_mut()[i] == Bit::One
                || self.input_b.to_bits_mut()[i] == Bit::One
            {
                self.result.to_bits_mut()[i] = Bit::One;
            } else {
                self.result.to_bits_mut()[i] = Bit::Zero;
            }
        });
    }

    /// 0b0010
    pub fn add(&mut self) {
        let mut result_bits = [Bit::Zero; 32];
        let mut carry = Bit::Zero;

        let a_bits = self.input_a.to_bits_mut();
        let b_bits = self.input_b.to_bits_mut();

        for i in 0..32 {
            let (sum, next_carry) = self.circuit.full_adder(a_bits[i], b_bits[i], carry);
            result_bits[i] = sum;
            carry = next_carry;
        }

        self.result = BitField(result_bits);
    }

    /// 0b0110
    pub fn sub(&mut self) {
        let mut result_bits = [Bit::Zero; 32];

        // 1. Set initial Carry-In to One to handle the "+1" in Two's Complement
        let mut carry = Bit::One;

        let a_bits = self.input_a.to_bits_mut();
        let b_bits = self.input_b.to_bits_mut();

        for i in 0..32 {
            let b_inverted = if b_bits[i] == Bit::One {
                Bit::Zero
            } else {
                Bit::One
            };

            let (sum, next_carry) = self.circuit.full_adder(a_bits[i], b_inverted, carry);
            result_bits[i] = sum;
            carry = next_carry;
        }

        self.result = BitField(result_bits);
    }

    /// 0b0111 - Comparision, Less than logic
    pub fn slt(&mut self) {
        // 1. Perform subtraction: A - B
        // Calculate the subtraction result and track the MSB
        let mut carry = Bit::One;
        let a_bits = self.input_a.to_bits_mut();
        let b_bits = self.input_b.to_bits_mut();

        let mut last_sum = Bit::Zero;
        let mut penultimate_carry = Bit::Zero;
        let mut final_carry = Bit::Zero;

        for i in 0..32 {
            let b_inv = if b_bits[i] == Bit::One {
                Bit::Zero
            } else {
                Bit::One
            };
            let (sum, next_carry) = self.circuit.full_adder(a_bits[i], b_inv, carry);

            last_sum = sum;
            penultimate_carry = carry; // Carry into the last bit
            final_carry = next_carry; // Carry out of the last bit
            carry = next_carry;
        }

        // 2. Handle Overflow

        let overflow = (penultimate_carry == Bit::One) ^ (final_carry == Bit::One);

        // 3. Determine "Less Than"
        let is_less_than = (last_sum == Bit::One) ^ overflow;

        // 4. Set Result
        if is_less_than {
            self.result = BITFIELD_ONE;
        } else {
            self.result = BITFIELD_ZERO;
        }
    }

    /// 0b1000 - Bitwise XOR
    pub fn xor(&mut self) {
        (0..32).for_each(|i| {
            if self.input_a.to_bits_mut()[i] != self.input_b.to_bits_mut()[i] {
                self.result.to_bits_mut()[i] = Bit::One;
            } else {
                self.result.to_bits_mut()[i] = Bit::Zero;
            }
        });
    }

    // FIX: Need barrel shifter circuit here instead
    /// 0b1010 - Shift Left Logical
    pub fn sll(&mut self) {
        let amount = (self.input_b.to_u64() & 0x1F) as usize;
        let mut bits = [Bit::Zero; 32];
        let a = self.input_a.to_bits_mut();

        for i in 0..32 {
            if i >= amount {
                bits[i] = a[i - amount];
            }
        }
        self.result = BitField(bits);
    }

    /// 0b1011 - Shift Right Logical
    pub fn srl(&mut self) {
        let amount = (self.input_b.to_u64() & 0x1F) as usize;
        let mut bits = [Bit::Zero; 32];
        let a = self.input_a.to_bits_mut();

        for i in 0..32 {
            if i + amount < 32 {
                bits[i] = a[i + amount];
            }
        }
        self.result = BitField(bits);
    }

    /// 0b1001 - Shift Right Arithmetic (Preserves Sign Bit)
    pub fn sra(&mut self) {
        let amount = (self.input_b.to_u64() & 0x1F) as usize;
        let mut bits = [Bit::Zero; 32];
        let a = self.input_a.to_bits_mut();
        let sign_bit = a[31]; // MSB is the sign

        for i in 0..32 {
            if i + amount < 32 {
                bits[i] = a[i + amount];
            } else {
                bits[i] = sign_bit; // Fill with sign bit for arithmetic shift
            }
        }
        self.result = BitField(bits);
    }
}

impl ArithmeticLogicUnit {
    pub fn alu_set(&mut self, input_a: BitField<32>, input_b: BitField<32>, alu_ctrl: BitField<4>) {
        self.input_a = input_a;
        self.input_b = input_b;
        self.alu_ctrl = alu_ctrl;
    }

    pub fn alu_exec(&mut self) {
        // NOTE: bits[0] is the first element, bits[3] is the last.
        // ALU_ADD (0011) means index 0 is One, index 1 is One, index 2/3 are Zero.
        match self.alu_ctrl.to_bits_mut() {
            // Bitwise Logic
            [Bit::Zero, Bit::Zero, Bit::Zero, Bit::Zero] => self.and(), // 0000
            [Bit::One, Bit::Zero, Bit::Zero, Bit::Zero] => self.or(),   // 0001
            [Bit::Zero, Bit::One, Bit::Zero, Bit::Zero] => self.xor(),  // 0010

            // Arithmetic
            [Bit::One, Bit::One, Bit::Zero, Bit::Zero] => self.add(), // 0011 (The one that failed)
            [Bit::Zero, Bit::Zero, Bit::One, Bit::Zero] => self.sub(), // 0100

            // Shifts
            [Bit::One, Bit::Zero, Bit::One, Bit::Zero] => self.sll(), // 0101
            [Bit::Zero, Bit::One, Bit::One, Bit::Zero] => self.srl(), // 0110
            [Bit::One, Bit::One, Bit::One, Bit::Zero] => self.sra(),  // 0111

            // Comparison
            [Bit::Zero, Bit::Zero, Bit::Zero, Bit::One] => self.slt(), // 1000

            _ => panic!("ALU Control Signal {:?} not implemented", self.alu_ctrl),
        }

        self.zero_flag = if self.result.to_u64() == 0 {
            Bit::One
        } else {
            Bit::Zero
        };
    }

    pub fn alu_reset(&mut self) {
        self.input_a = BitField::default();
        self.input_b = BitField::default();
        self.alu_ctrl = BitField::default();
        self.result = BitField::default();
        self.zero_flag = Bit::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bit::BitField;

    #[test]
    fn test_alu_arithmetic() {
        let mut alu = ArithmeticLogicUnit::default();

        // --- Test Addition: 10 + 20 = 30 ---
        let a = BitField::<32>::from_u64(10);
        let b = BitField::<32>::from_u64(20);
        let ctrl_add = BitField::<4>::from_u64(ALU_ADD); // 0b0011

        alu.alu_set(a, b, ctrl_add);
        alu.alu_exec();
        assert_eq!(alu.result.to_u64(), 30, "Addition 10 + 20 should be 30");

        // --- Test Subtraction: 50 - 20 = 30 ---
        let a_sub = BitField::<32>::from_u64(50);
        let b_sub = BitField::<32>::from_u64(20);
        let ctrl_sub = BitField::<4>::from_u64(ALU_SUB); // 0b0100

        alu.alu_reset();
        alu.alu_set(a_sub, b_sub, ctrl_sub);
        alu.alu_exec();
        assert_eq!(alu.result.to_u64(), 30, "Subtraction 50 - 20 should be 30");
    }
}
