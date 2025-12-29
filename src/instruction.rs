use std::fmt::{Display, Formatter, Result};

use crate::{
    alu::*,
    bit::{Bit, BitField},
};

#[derive(Default, Debug, Clone, Copy)]
pub struct ControlSignals {
    pub alu_src: Bit,
    pub reg_write: Bit,
    pub mem_read: Bit,
    pub mem_write: Bit,
    pub mem_to_reg: Bit,
    pub branch: Bit,
    pub jump: Bit,
}

// TODO: Instructions should be declarabel in the CPU with a pre declared base set of instrucitons
pub enum Instruction {
    /// Register-Register (e.g., add, sub)
    RType {
        rd: BitField<5>,
        rs1: BitField<5>,
        rs2: BitField<5>,
        func3: BitField<3>,
        func7: BitField<7>,
    },

    /// Register-Immediate (e.g., addi, lw)
    IType {
        rd: BitField<5>,
        rs1: BitField<5>,
        imm: BitField<12>,
        func3: BitField<3>,
        opcode: BitField<7>,
    },

    /// Store instructions (e.g., sw, sb)
    SType {
        rs1: BitField<5>,
        rs2: BitField<5>,
        imm: BitField<12>,
        func3: BitField<3>,
    },

    /// Branch instructions (e.g., beq, blt)
    BType {
        rs1: BitField<5>,
        rs2: BitField<5>,
        imm: BitField<13>,
        func3: BitField<3>,
    },

    /// Upper Immediate (e.g., lui, auipc)
    UType { rd: BitField<5>, imm: BitField<20> },

    /// Jump instructions (e.g., jal)
    JType { rd: BitField<5>, imm: BitField<21> },
}

impl Instruction {
    pub fn bit_slicing(bits: BitField<32>) -> Self {
        let opcode = bits.slice::<7>(0).to_u64();

        match opcode {
            // R-TYPE: Register-Register operations
            0x33 => Self::RType {
                rd: bits.slice(7),
                func3: bits.slice(12),
                rs1: bits.slice(15),
                rs2: bits.slice(20),
                func7: bits.slice(25),
            },

            // I-TYPE: Immediate/Loads (addi, lw, jalr)
            0x13 | 0x03 | 0x67 => Self::IType {
                rd: bits.slice(7),
                func3: bits.slice(12),
                rs1: bits.slice(15),
                imm: bits.slice(20), // Bits 20-31
                opcode: BitField::from_u64(opcode),
            },

            // S-TYPE: Stores (sw, sb)
            0x23 => {
                let mut imm = BitField::<12>::default();
                imm.copy_from(bits.slice::<5>(7), 0); // bits 7-11
                imm.copy_from(bits.slice::<7>(25), 5); // bits 25-31
                Self::SType {
                    rs1: bits.slice(15),
                    rs2: bits.slice(20),
                    func3: bits.slice(12),
                    imm,
                }
            }

            // B-TYPE: Branches (beq, bne) - Scrambled Immediates
            0x63 => {
                let mut imm = BitField::<13>::default();
                // RISC-V B-type ignores bit 0 (always 0)
                imm.copy_from(bits.slice::<4>(8), 1); // bits 8-11 -> imm[1:4]
                imm.copy_from(bits.slice::<6>(25), 5); // bits 25-30 -> imm[5:10]
                imm.copy_from(bits.slice::<1>(7), 11); // bit 7     -> imm[11]
                imm.copy_from(bits.slice::<1>(31), 12); // bit 31    -> imm[12]
                Self::BType {
                    rs1: bits.slice(15),
                    rs2: bits.slice(20),
                    func3: bits.slice(12),
                    imm,
                }
            }

            // U-TYPE: Upper Immediate (lui, auipc)
            0x37 | 0x17 => Self::UType {
                rd: bits.slice(7),
                imm: bits.slice(12), // Bits 12-31
            },

            // J-TYPE: Jump (jal) - Very Scrambled
            0x6F => {
                let mut imm = BitField::<21>::default();
                // RISC-V J-type ignores bit 0 (always 0)
                imm.copy_from(bits.slice::<10>(21), 1); // bits 21-30 -> imm[1:10]
                imm.copy_from(bits.slice::<1>(20), 11); // bit 20     -> imm[11]
                imm.copy_from(bits.slice::<8>(12), 12); // bits 12-19 -> imm[12:19]
                imm.copy_from(bits.slice::<1>(31), 20); // bit 31     -> imm[20]
                Self::JType {
                    rd: bits.slice(7),
                    imm,
                }
            }

            _ => panic!("Unknown Opcode: {:07b}", opcode),
        }
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::RType {
                rd,
                rs1,
                rs2,
                func3,
                func7,
            } => {
                write!(
                    f,
                    "R-Type: rd:{}, rs1:{}, rs2:{}, f3:{}, f7:{}",
                    rd.to_u64(),
                    rs1.to_u64(),
                    rs2.to_u64(),
                    func3.to_u64(),
                    func7.to_u64()
                )
            }
            Self::IType {
                rd,
                rs1,
                imm,
                func3,
                opcode,
            } => {
                write!(
                    f,
                    "I-Type: rd:{}, rs1:{}, imm:{}, f3:{}",
                    rd.to_u64(),
                    rs1.to_u64(),
                    imm.to_u64(),
                    func3.to_u64()
                )
            }
            Self::SType {
                rs1,
                rs2,
                imm,
                func3,
            } => {
                write!(
                    f,
                    "S-Type: rs1:{}, rs2:{}, imm:{}, f3:{}",
                    rs1.to_u64(),
                    rs2.to_u64(),
                    imm.to_u64(),
                    func3.to_u64()
                )
            }
            Self::BType {
                rs1,
                rs2,
                imm,
                func3,
            } => {
                write!(
                    f,
                    "B-Type: rs1:{}, rs2:{}, imm:{}, f3:{}",
                    rs1.to_u64(),
                    rs2.to_u64(),
                    imm.to_u64(),
                    func3.to_u64()
                )
            }
            Self::UType { rd, imm } => {
                write!(f, "U-Type: rd:{}, imm:{}", rd.to_u64(), imm.to_u64())
            }
            Self::JType { rd, imm } => {
                write!(f, "J-Type: rd:{}, imm:{}", rd.to_u64(), imm.to_u64())
            }
        }
    }
}

impl Instruction {
    pub fn get_alu_ctrl(&mut self) -> BitField<4> {
        match self {
            // R-Type: Uses func3 and func7[bit 5] to distinguish operations
            Instruction::RType { func3, func7, .. } => {
                let f3 = func3.to_u64();
                // Bit 30 of the original instruction is index 5 of our 7-bit func7
                let is_alt = func7.to_bits_mut()[5] == Bit::One;

                let ctrl = match f3 {
                    0 => {
                        if is_alt {
                            ALU_SUB
                        } else {
                            ALU_ADD
                        }
                    } // add vs sub
                    1 => ALU_SLL,  // sll
                    2 => ALU_SLT,  // slt
                    3 => ALU_SLTU, // sltu
                    4 => ALU_XOR,  // xor
                    5 => {
                        if is_alt {
                            ALU_SRA
                        } else {
                            ALU_SRL
                        }
                    } // srl vs sra
                    6 => ALU_OR,   // or
                    7 => ALU_AND,  // and
                    _ => ALU_ADD,
                };
                BitField::from_u64(ctrl)
            }

            // I-Type: Arithmetic uses func3; Loads/JALR use ADD for address calc
            Instruction::IType { func3, opcode, .. } => {
                let f3 = func3.to_u64();
                let op_val = opcode.to_u64();

                // Check if it is a LOAD instruction (Opcode 0x03 / 0000011)
                if op_val == 0x03 {
                    // Loads ALWAYS use ADD to calculate address (rs1 + imm)
                    return BitField::from_u64(ALU_ADD);
                }

                // Otherwise, it's a standard Arithmetic Immediate (Opcode 0x13)
                match f3 {
                    0 => BitField::from_u64(ALU_ADD),  // addi
                    1 => BitField::from_u64(ALU_SLL),  // slli
                    2 => BitField::from_u64(ALU_SLT),  // slti (This was the bug!)
                    3 => BitField::from_u64(ALU_SLTU), // sltiu
                    4 => BitField::from_u64(ALU_XOR),  // xori
                    5 => BitField::from_u64(ALU_SRL),  // srli/srai check imm[30]
                    6 => BitField::from_u64(ALU_OR),   // ori
                    7 => BitField::from_u64(ALU_AND),  // andi
                    _ => BitField::from_u64(ALU_ADD),
                }
            }

            // S-Type: Stores always use ADD to calculate (rs1 + imm)
            Instruction::SType { .. } => BitField::from_u64(ALU_ADD),

            // B-Type: Branches use SUB to perform the comparison (rs1 - rs2)
            // If the result is 0, the 'Zero' flag triggers for BEQ
            Instruction::BType { func3, .. } => {
                let f3 = func3.to_u64();
                match f3 {
                    0 | 1 => BitField::from_u64(ALU_SUB),  // beq, bne
                    4 | 5 => BitField::from_u64(ALU_SLT),  // blt, bge
                    6 | 7 => BitField::from_u64(ALU_SLTU), // bltu, bgeu
                    _ => BitField::from_u64(ALU_SUB),
                }
            }

            // U-Type & J-Type: LUI/AUIPC/JAL usually bypass the ALU or use ADD
            Instruction::UType { .. } | Instruction::JType { .. } => BitField::from_u64(ALU_ADD),
        }
    }

    pub fn get_control_signals(&self) -> ControlSignals {
        let mut signals = ControlSignals::default();

        match self {
            // R-Type: Result = rs1 (OP) rs2 -> Write to rd
            Instruction::RType { .. } => {
                signals.alu_src = Bit::Zero; // Use rs2
                signals.reg_write = Bit::One; // Write back to rd
            }

            // I-Type (Arithmetic): Result = rs1 (OP) imm -> Write to rd
            Instruction::IType { opcode, .. } => {
                let op_val = opcode.to_u64();

                // Check for LOAD Opcode (0x03)
                if op_val == 0x03 {
                    signals.alu_src = Bit::One; // Addr = rs1 + imm
                    signals.mem_read = Bit::One; // READ from Memory
                    signals.mem_to_reg = Bit::One; // Write Memory data to RD
                    signals.reg_write = Bit::One; // Enable Write Back
                } else {
                    // Standard Arithmetic (ADDI, etc.)
                    signals.alu_src = Bit::One;
                    signals.reg_write = Bit::One;
                    signals.mem_read = Bit::Zero;
                    signals.mem_to_reg = Bit::Zero; // Write ALU data to RD
                }
            }

            // S-Type: Memory[rs1 + imm] = rs2
            Instruction::SType { .. } => {
                signals.alu_src = Bit::One;
                signals.mem_write = Bit::One;
                signals.reg_write = Bit::Zero;
            }

            // B-Type: If rs1 == rs2 then jump
            Instruction::BType { .. } => {
                signals.alu_src = Bit::Zero;
                signals.branch = Bit::One;
                signals.reg_write = Bit::Zero;
            }

            // J-Type: Jump and Link
            Instruction::JType { .. } => {
                signals.jump = Bit::One;
                signals.reg_write = Bit::One;
            }

            _ => {}
        }
        signals
    }

    pub fn get_rd(&self) -> Option<&BitField<5>> {
        match self {
            Instruction::RType {
                rd,
                rs1: _,
                rs2: _,
                func3: _,
                func7: _,
            } => Some(rd),
            Instruction::IType {
                rd,
                rs1: _,
                imm: _,
                func3: _,
                opcode: _,
            } => Some(rd),
            Instruction::UType { rd, imm: _ } => Some(rd),
            Instruction::JType { rd, imm: _ } => Some(rd),
            _ => None,
        }
    }

    pub fn get_imm_32(&self) -> BitField<32> {
        match self {
            // I-Type: 12-bit immediate -> 32-bit Sign Extended
            Instruction::IType { imm, .. } => {
                let mut result = [Bit::Zero; 32];
                let imm_bits = imm.to_bits(); // BitField<12>
                let sign_bit = imm_bits[11]; // The 12th bit is the sign

                for i in 0..32 {
                    if i < 12 {
                        result[i] = imm_bits[i];
                    } else {
                        result[i] = sign_bit; // Sign extension
                    }
                }
                BitField(result)
            }

            // S-Type: 12-bit immediate (split in encoding, but already joined in your struct)
            Instruction::SType { imm, .. } => {
                let mut result = [Bit::Zero; 32];
                let imm_bits = imm.to_bits();
                let sign_bit = imm_bits[11];

                for i in 0..32 {
                    if i < 12 {
                        result[i] = imm_bits[i];
                    } else {
                        result[i] = sign_bit;
                    }
                }
                BitField(result)
            }

            // U-Type: 20-bit immediate -> Upper 20 bits of 32-bit word
            Instruction::UType { imm, .. } => {
                let mut result = [Bit::Zero; 32];
                let imm_bits = imm.to_bits(); // BitField<20>

                // U-Type immediates (like LUI) fill bits 12-31. Bits 0-11 are Zero.
                for i in 12..32 {
                    result[i] = imm_bits[i - 12];
                }
                BitField(result)
            }

            // B-Type: 13-bit immediate (bit 0 is always 0) -> 32-bit Sign Extended
            Instruction::BType { imm, .. } => {
                let mut result = [Bit::Zero; 32];
                let imm_bits = imm.to_bits();
                let sign_bit = imm_bits[12]; // Bit 12 is the sign

                for i in 0..32 {
                    if i < 13 {
                        result[i] = imm_bits[i];
                    } else {
                        result[i] = sign_bit;
                    }
                }
                BitField(result)
            }

            // J-Type: 21-bit immediate (bit 0 is always 0) -> 32-bit Sign Extended
            Instruction::JType { imm, .. } => {
                let mut result = [Bit::Zero; 32];
                let imm_bits = imm.to_bits();
                let sign_bit = imm_bits[20];

                for i in 0..32 {
                    if i < 21 {
                        result[i] = imm_bits[i];
                    } else {
                        result[i] = sign_bit;
                    }
                }
                BitField(result)
            }

            _ => BitField::default(),
        }
    }
}
