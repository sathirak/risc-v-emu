use crate::bit::BitField;

pub mod address_space;
pub mod bit;
pub mod cpu;
pub mod instruction;
pub mod registers;

pub type Byte = BitField<8>;
