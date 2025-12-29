use std::fmt::{Display, Formatter, Result};

#[derive(PartialEq, Debug, Copy, Clone, Default, Hash, Eq)]
pub enum Bit {
    #[default]
    Zero,
    One,
}
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct BitField<const N: usize>(pub [Bit; N]);

impl<const N: usize> Default for BitField<N> {
    fn default() -> Self {
        Self([Bit::Zero; N])
    }
}

impl<const N: usize> BitField<N> {
    /// Create a new BitWord from a u64, truncated to N bits
    pub fn from_u64(val: u64) -> Self {
        let mut bits = [Bit::Zero; N];
        (0..N).for_each(|i| {
            if (val >> i) & 1 == 1 {
                bits[i] = Bit::One;
            }
        });
        Self(bits)
    }

    /// Convert the BitWord back into a u64
    pub fn to_u64(&self) -> u64 {
        let mut val = 0u64;
        for (i, bit) in self.0.iter().enumerate() {
            if *bit == Bit::One {
                val |= 1 << i;
            }
        }
        val
    }

    pub fn add_u64(&self, other: u64) -> Self {
        let current_val = self.to_u64();

        let new_val = current_val.wrapping_add(other);

        Self::from_u64(new_val)
    }

    /// Copies bits from another BitField into this one starting at 'offset'
    pub fn copy_from<const M: usize>(&mut self, other: BitField<M>, offset: usize) {
        for i in 0..M {
            if i + offset < N {
                self.0[i + offset] = other.0[i];
            }
        }
    }

    /// Joins parts into a larger BitField following Little Endian order.
    pub fn join_le<const K: usize, const M: usize>(parts: [BitField<M>; K]) -> Self {
        let mut result = Self::default();
        for (i, part) in parts.into_iter().enumerate() {
            // offset calculation: each part is M bits wide
            result.copy_from(part, i * M);
        }
        result
    }

    pub fn slice<const M: usize>(&self, start: usize) -> BitField<M> {
        let mut result = BitField::<M>::default();
        for i in 0..M {
            if i + start < N {
                result.0[i] = self.0[i + start];
            }
        }
        result
    }

    pub fn to_bits_mut(&mut self) -> &mut [Bit; N] {
        &mut self.0
    }

    pub fn to_bits(&self) -> &[Bit; N] {
        &self.0
    }

    pub fn add_bitfield(&self, other: Self) -> Self {
        let mut result = [Bit::Zero; N];
        let mut carry = Bit::Zero;
        let a = self.to_bits();
        let b = other.to_bits();

        for i in 0..N {
            // Extract booleans first to satisfy Rust parser
            let bit_a = a[i] == Bit::One;
            let bit_b = b[i] == Bit::One;
            let bit_c = carry == Bit::One;

            // Full Adder Logic
            let sum = bit_a ^ bit_b ^ bit_c;
            let c_out = (bit_a && bit_b) || (bit_c && (bit_a ^ bit_b));

            result[i] = if sum { Bit::One } else { Bit::Zero };
            carry = if c_out { Bit::One } else { Bit::Zero };
        }
        BitField(result)
    }
}

impl<const N: usize> Display for BitField<N> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{:0X}", self.to_u64())
    }
}
