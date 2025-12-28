use crate::{
    address_space::AddressSpace, bit::BitField, instruction::Instruction, registers::Registers,
};

#[derive(Default)]
pub struct ControlProcessingUnit {
    registers: Registers,
    address_space: AddressSpace,
}

impl ControlProcessingUnit {
    fn fetch(&self) -> BitField<32> {
        let pc_address = self.registers.read_pc();

        // NOTE: Fetch
        let address_1 = self.address_space.read(pc_address);
        let address_2 = self.address_space.read(pc_address.add_u64(1));
        let address_3 = self.address_space.read(pc_address.add_u64(2));
        let address_4 = self.address_space.read(pc_address.add_u64(3));

        BitField::join_le([address_1, address_2, address_3, address_4])
    }

    pub fn cycle(&mut self) {
        let pc_address = self.registers.read_pc();

        // NOTE: Fetch
        let instruction_bits = self.fetch();

        // NOTE: Decode
        let instruction = Instruction::decode(instruction_bits);

        println!("Instruction {}", instruction);

        self.registers.write_pc(pc_address.add_u64(32));
    }

    pub fn from_address_space(address_space: AddressSpace) -> Self {
        Self {
            address_space,
            registers: Registers::default(),
        }
    }

    pub fn modular(registers: Registers, address_space: AddressSpace) -> Self {
        Self {
            registers,
            address_space,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Byte, address_space::AddressSpace, bit::BitField, cpu::ControlProcessingUnit};
    use env_logger;

    #[test]
    fn test_cpu_decode_addi() {
        let _ = env_logger::try_init();
        let mut address_space = AddressSpace::default();

        // Define address 0x0000
        let pc_start = BitField::<32>::from_u64(0);

        // Instruction: addi x1, x0, 10 -> Hex: 0x00A00093
        // Little Endian Bytes: 0x93, 0x00, 0xA0, 0x00
        address_space.write(pc_start.add_u64(0), Byte::from_u64(0x93));
        address_space.write(pc_start.add_u64(1), Byte::from_u64(0x00));
        address_space.write(pc_start.add_u64(2), Byte::from_u64(0xA0));
        address_space.write(pc_start.add_u64(3), Byte::from_u64(0x00));

        let mut cpu = ControlProcessingUnit::from_address_space(address_space);

        // Run the instruction at the starting address
        cpu.cycle();

        // Expected Output in Console:
        // Instruction I-Type: rd:1, rs1:0, imm:10, f3:0
    }
}
