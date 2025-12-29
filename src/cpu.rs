use crate::{
    address_space::AddressSpace,
    alu::ArithmeticLogicUnit,
    bit::{Bit, BitField},
    instruction::{ControlSignals, Instruction},
    registers::{GprIndex, RegisterBit, Registers},
};
use num_traits::FromPrimitive;

#[derive(Default)]
pub struct ControlProcessingUnit {
    registers: Registers,
    address_space: AddressSpace,
    arithmetic_logic_unit: ArithmeticLogicUnit,
}

impl ControlProcessingUnit {
    fn fetch_instruction(&self) -> BitField<32> {
        let pc_address = self.registers.read_pc();

        let address_1 = self.address_space.read(pc_address);
        let address_2 = self.address_space.read(pc_address.add_u64(1));
        let address_3 = self.address_space.read(pc_address.add_u64(2));
        let address_4 = self.address_space.read(pc_address.add_u64(3));

        BitField::join_le([address_1, address_2, address_3, address_4])
    }

    fn register_reading(
        &self,
        instruction: &Instruction,
    ) -> (Option<RegisterBit>, Option<RegisterBit>) {
        let mut rs1_from_instruction: Option<&BitField<5>> = None;
        let mut rs2_from_instruction: Option<&BitField<5>> = None;

        match instruction {
            Instruction::RType {
                rd: _,
                rs1,
                rs2,
                func3: _,
                func7: _,
            } => {
                rs1_from_instruction = Some(rs1);
                rs2_from_instruction = Some(rs2);
            }
            Instruction::IType {
                rd: _,
                rs1,
                imm: _,
                func3: _,
                opcode: _,
            } => rs1_from_instruction = Some(rs1),
            Instruction::SType {
                rs1,
                rs2,
                imm: _,
                func3: _,
            } => {
                rs1_from_instruction = Some(rs1);
                rs2_from_instruction = Some(rs2);
            }
            Instruction::BType {
                rs1,
                rs2,
                imm: _,
                func3: _,
            } => {
                rs1_from_instruction = Some(rs1);
                rs2_from_instruction = Some(rs2);
            }
            Instruction::UType { rd: _, imm: _ } => todo!(),
            Instruction::JType { rd: _, imm: _ } => todo!(),
        }

        let rs1_value = rs1_from_instruction.map(|rs1| {
            self.registers
                .read_gpr(GprIndex::from_u8(rs1.to_u64() as u8).unwrap())
        });

        let rs2_value = rs2_from_instruction.map(|rs2| {
            self.registers
                .read_gpr(GprIndex::from_u8(rs2.to_u64() as u8).unwrap())
        });

        (rs1_value, rs2_value)
    }

    fn execute(
        &mut self,
        alu_ctrl: BitField<4>,
        control_signals: ControlSignals,
        rd: Option<&BitField<5>>,
        imm32: BitField<32>, // This contains the Sign-Extended immediate
        rs1: &Option<RegisterBit>,
        rs2: &Option<RegisterBit>,
    ) {
        // ALU Operands
        let input_a = rs1.expect("RS1 should always be populated");

        // FIX 1: Use the passed 'imm32' instead of BitField::default()
        let input_b = if control_signals.alu_src == Bit::One {
            imm32
        } else {
            // Only unwrap rs2 if we are NOT using an immediate
            rs2.expect("RS2 required for R-Type/B-Type")
        };

        // ALU execution
        self.arithmetic_logic_unit.alu_reset();
        self.arithmetic_logic_unit
            .alu_set(input_a, input_b, alu_ctrl);
        self.arithmetic_logic_unit.alu_exec();

        let mut mem_data = BitField::<32>::default();

        // Memory Read (LW)
        if control_signals.mem_read == Bit::One {
            let base_addr = self.arithmetic_logic_unit.result;
            let b0 = self.address_space.read(base_addr);
            let b1 = self.address_space.read(base_addr.add_u64(1));
            let b2 = self.address_space.read(base_addr.add_u64(2));
            let b3 = self.address_space.read(base_addr.add_u64(3));
            mem_data = BitField::<32>::join_le([b0, b1, b2, b3]);
        }

        // Memory Write (SW)
        if control_signals.mem_write == Bit::One {
            // FIX 2: Use rs2 directly as the data. Do NOT read registers again.
            // rs2 here is the 32-bit value (e.g. 100) we want to write to memory.
            let data_to_store = rs2.expect("SW instruction requires value in rs2");

            for i in 0..4 {
                let byte_slice: BitField<8> = data_to_store.slice(i * 8);
                let target_addr = self.arithmetic_logic_unit.result.add_u64(i as u64);
                self.address_space.write(target_addr, byte_slice);
            }
        }

        // Write Back (to RD)
        if control_signals.reg_write == Bit::One {
            let write_data: BitField<32> = if control_signals.mem_to_reg == Bit::One {
                mem_data
            } else {
                self.arithmetic_logic_unit.result
            };

            if let Some(rd_bits) = rd {
                // Here we DO need the index, which comes from 'rd' (5 bits)
                let rd_idx = GprIndex::from_u8(rd_bits.to_u64() as u8).unwrap();
                self.registers.write_gpr(rd_idx, write_data);
            }
        }
    }

    pub fn cycle(&mut self) {
        let pc_address = self.registers.read_pc();
        let instruction_bits = self.fetch_instruction();

        // Decode
        let mut instruction = Instruction::bit_slicing(instruction_bits);
        let control_signals = instruction.get_control_signals();
        let alu_ctrl = instruction.get_alu_ctrl();
        let rd = instruction.get_rd();
        let imm32 = instruction.get_imm_32();

        // Register Read
        let (rs1, rs2) = self.register_reading(&instruction);

        // Execute
        self.execute(alu_ctrl, control_signals.clone(), rd, imm32, &rs1, &rs2);

        // --- BRANCH LOGIC ---
        let mut next_pc = pc_address.add_u64(4); // Default next instruction

        if control_signals.branch == Bit::One {
            let should_branch = match instruction {
                Instruction::BType { func3, .. } => {
                    match func3.to_u64() {
                        0 => self.arithmetic_logic_unit.zero_flag == Bit::One, // BEQ
                        1 => self.arithmetic_logic_unit.zero_flag == Bit::Zero, // BNE
                        4 => self.arithmetic_logic_unit.result.to_u64() == 1,  // BLT
                        5 => self.arithmetic_logic_unit.result.to_u64() == 0,  // BGE
                        6 => self.arithmetic_logic_unit.result.to_u64() == 1,  // BLTU
                        7 => self.arithmetic_logic_unit.result.to_u64() == 0,  // BGEU
                        _ => false,
                    }
                }
                _ => false,
            };

            if should_branch {
                // PC = PC + Offset (Immediate)
                next_pc = pc_address.add_bitfield(imm32);
            }
        }

        // Update PC
        self.registers.write_pc(next_pc);
    }
    pub fn from_address_space(address_space: AddressSpace) -> Self {
        Self {
            address_space,
            registers: Registers::default(),
            arithmetic_logic_unit: ArithmeticLogicUnit::default(),
        }
    }

    pub fn modular(
        registers: Registers,
        address_space: AddressSpace,
        arithmetic_logic_unit: ArithmeticLogicUnit,
    ) -> Self {
        Self {
            registers,
            address_space,
            arithmetic_logic_unit,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bit::BitField;

    #[test]
    fn test_cpu_addi_arithmetic() {
        let mut address_space = AddressSpace::default();
        let pc_start = BitField::<32>::from_u64(0);

        // Instruction: addi x1, x0, 42 (0x02A00093)
        // x1 = 0 + 42
        address_space.write_word(pc_start, BitField::from_u64(0x02A00093));

        let mut cpu = ControlProcessingUnit::from_address_space(address_space);
        cpu.cycle();

        // Verify x1 contains 42
        let x1_val = cpu.registers.read_gpr(GprIndex::Ra).to_u64();
        assert_eq!(x1_val, 42, "ADDI failed: x1 should be 42");
    }

    #[test]
    fn test_cpu_add_registers() {
        let mut address_space = AddressSpace::default();
        let pc_start = BitField::<32>::from_u64(0);

        // We need to put values in x1 and x2 first.
        // x1 = x0 + 10 (addi x1, x0, 10 -> 0x00A00093)
        // x2 = x0 + 5  (addi x2, x0, 5  -> 0x00500113)
        // x3 = x1 + x2 (add  x3, x1, x2 -> 0x002081B3)
        address_space.write_word(pc_start.add_u64(0), BitField::from_u64(0x00A00093));
        address_space.write_word(pc_start.add_u64(4), BitField::from_u64(0x00500113));
        address_space.write_word(pc_start.add_u64(8), BitField::from_u64(0x002081B3));

        let mut cpu = ControlProcessingUnit::from_address_space(address_space);

        cpu.cycle(); // Exec x1 = 10
        cpu.cycle(); // Exec x2 = 5
        cpu.cycle(); // Exec x3 = 10 + 5

        let x3_val = cpu.registers.read_gpr(GprIndex::Gp).to_u64(); // x3 is Gp
        assert_eq!(x3_val, 15, "ADD failed: x3 should be 15");
    }

    #[test]
    fn test_cpu_store_load_memory() {
        let mut address_space = AddressSpace::default();
        let pc_start = BitField::<32>::from_u64(0);

        // 1. x1 = 100 (addi x1, x0, 100) -> 0x06400093
        address_space.write_word(pc_start.add_u64(0), BitField::from_u64(0x06400093));

        // 2. Mem[x0 + 20] = x1 (sw x1, 20(x0)) -> 0x00102A23
        // We use offset 20 (0x14) to avoid overwriting the instruction at address 8.
        address_space.write_word(pc_start.add_u64(4), BitField::from_u64(0x00102A23));

        // 3. x2 = Mem[x0 + 20] (lw x2, 20(x0)) -> 0x01402103
        address_space.write_word(pc_start.add_u64(8), BitField::from_u64(0x01402103));

        let mut cpu = ControlProcessingUnit::from_address_space(address_space);

        cpu.cycle(); // x1 = 100
        cpu.cycle(); // Mem[20] = 100 (Safe! No collision with PC=8)
        cpu.cycle(); // x2 = Mem[20]

        let x2_val = cpu.registers.read_gpr(GprIndex::Sp).to_u64(); // x2 is Sp
        assert_eq!(x2_val, 100, "Load/Store failed: x2 should be 100");
    }

    #[test]
    fn test_cpu_summation_loop_stress_test() {
        let mut address_space = AddressSpace::default();
        let pc_start = BitField::<32>::from_u64(0);

        // --- PROGRAM LOADING ---

        // 1. 0x00: addi x1, x0, 0 (Initialize Sum = 0)
        // Hex: 0x00000093
        address_space.write_word(pc_start.add_u64(0), BitField::from_u64(0x00000093));

        // 2. 0x04: addi x2, x0, 5 (Initialize Counter = 5)
        // Hex: 0x00500113
        address_space.write_word(pc_start.add_u64(4), BitField::from_u64(0x00500113));

        // 3. 0x08 (LOOP TARGET): add x1, x1, x2 (Sum += Counter)
        // Hex: 0x002080B3
        address_space.write_word(pc_start.add_u64(8), BitField::from_u64(0x002080B3));

        // 4. 0x0C: addi x2, x2, -1 (Counter -= 1)
        // Hex: 0xFFF10113 (Immediate is two's complement -1)
        address_space.write_word(pc_start.add_u64(12), BitField::from_u64(0xFFF10113));

        // 5. 0x10: bne x2, x0, -8 (Branch if Counter != 0)
        // Target is PC - 8 = 0x08.
        // Hex: 0xFE011CE3
        address_space.write_word(pc_start.add_u64(16), BitField::from_u64(0xFE011CE3));

        // 6. 0x14: sw x1, 100(x0) (Store Final Sum to Address 100)
        // We use address 100 (0x64) to avoid self-modifying code collisions.
        // Hex: 0x06102223
        address_space.write_word(pc_start.add_u64(20), BitField::from_u64(0x06102223));

        // --- EXECUTION ---
        let mut cpu = ControlProcessingUnit::from_address_space(address_space);

        // We expect the loop to run 5 times + init + store.
        // Let's step through enough cycles to complete the program.
        // 2 Init + (5 iterations * 3 instrs) + 1 Store = ~18 instructions.
        // To be safe and test stability, we run 25 cycles.
        for _ in 0..25 {
            // Stop if we hit empty memory (PC > 0x14)
            if cpu.registers.read_pc().to_u64() > 20 {
                break;
            }
            cpu.cycle();
        }

        // --- VERIFICATION ---

        // 1. Verify Registers
        let final_sum = cpu.registers.read_gpr(GprIndex::Ra).to_u64(); // x1
        let final_counter = cpu.registers.read_gpr(GprIndex::Sp).to_u64(); // x2

        assert_eq!(final_sum, 15, "Summation failed: 5+4+3+2+1 should be 15");
        assert_eq!(final_counter, 0, "Counter should have decremented to 0");

        // 2. Verify Memory Persistence
        // Read from Address 100
        let stored_val_b0 = cpu.address_space.read(BitField::from_u64(100));
        let stored_val_b1 = cpu.address_space.read(BitField::from_u64(101));
        let stored_val_b2 = cpu.address_space.read(BitField::from_u64(102));
        let stored_val_b3 = cpu.address_space.read(BitField::from_u64(103));

        let stored_word =
            BitField::<32>::join_le([stored_val_b0, stored_val_b1, stored_val_b2, stored_val_b3]);

        assert_eq!(
            stored_word.to_u64(),
            15,
            "Memory Store failed: Address 100 should contain 15"
        );
    }
}
