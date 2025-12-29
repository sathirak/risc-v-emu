use std::collections::HashMap;

use crate::{Byte, bit::BitField};

pub type Address = BitField<32>;

#[derive(Default, Clone)]
pub struct AddressSpace {
    memory: HashMap<Address, Byte>,
}

impl AddressSpace {
    pub fn modular(memory: HashMap<Address, Byte>) -> Self {
        Self { memory }
    }

    /// Read a byte from a given address
    pub fn read(&self, address: Address) -> Byte {
        self.memory.get(&address).copied().unwrap_or_default()
    }

    /// Write a Byte to a given address
    pub fn write(&mut self, address: Address, byte: Byte) {
        self.memory.insert(address, byte);
    }

    pub fn write_word(&mut self, addr: BitField<32>, word: BitField<32>) {
        for i in 0..4 {
            self.write(addr.add_u64(i as u64), word.slice(i * 8));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Byte;
    use super::*;
    use crate::bit::Bit;

    // Helper to create a specific Byte from a pattern
    fn make_byte(fill: Bit) -> Byte {
        BitField([fill; 8])
    }
    // Helper to create a unique Address
    fn make_address(bit_at_index: usize) -> Address {
        let mut addr = Address::default();
        if bit_at_index < 32 {
            addr.0[bit_at_index] = Bit::One;
        }
        addr
    }

    #[test]
    fn test_complex_memory_lifecycle() {
        let mut mem = AddressSpace::default();

        let addr_a = make_address(0); // ...0001
        let addr_b = make_address(31); // 1000...
        let data_1 = make_byte(Bit::One); // 11111111
        let data_2 = make_byte(Bit::Zero); // 00000000

        mem.write(addr_a, data_1);
        mem.write(addr_b, data_1);

        assert_eq!(mem.read(addr_a), data_1, "Address A should hold data_1");
        assert_eq!(mem.read(addr_b), data_1, "Address B should hold data_1");

        mem.write(addr_a, data_2);

        assert_eq!(
            mem.read(addr_a),
            data_2,
            "Address A should have been overwritten with data_2"
        );
        assert_eq!(
            mem.read(addr_b),
            data_1,
            "Address B should remain unchanged (data_1)"
        );

        let addr_empty = make_address(15);
        let default_data = mem.read(addr_empty);
        assert_eq!(
            default_data,
            Byte::default(),
            "Unwritten memory should return default (Zero)"
        );
    }

    #[test]
    fn test_all_bits_uniqueness() {
        let mut mem = AddressSpace::default();
        let data = make_byte(Bit::One);

        for i in 0..32 {
            mem.write(make_address(i), data);
        }

        for i in 0..32 {
            assert_eq!(mem.read(make_address(i)), data);
        }
    }
}
