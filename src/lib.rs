use crate::bit::BitField;

pub mod address_space;
pub mod alu;
pub mod bit;
mod circuits;
pub mod cpu;
pub mod instruction;
pub mod registers;

pub type Byte = BitField<8>;
