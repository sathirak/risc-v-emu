use std::fmt::{Display, Formatter, Result};

use crate::bit::BitField;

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
    pub fn decode(bits: BitField<32>) -> Self {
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
