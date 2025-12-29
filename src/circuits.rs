use crate::bit::Bit;

#[derive(Default)]
pub struct Circuit {}

impl Circuit {
    pub fn full_adder(&self, a: Bit, b: Bit, c_in: Bit) -> (Bit, Bit) {
        // Convert Bits to booleans for easier logic
        let a_bool = a == Bit::One;
        let b_bool = b == Bit::One;
        let c_bool = c_in == Bit::One;

        // XOR logic for Sum: A ^ B ^ C
        let sum = a_bool ^ b_bool ^ c_bool;

        // Carry Out logic: (A & B) | (C_in & (A ^ B))
        let carry_out = (a_bool && b_bool) || (c_bool && (a_bool ^ b_bool));

        (
            if sum { Bit::One } else { Bit::Zero },
            if carry_out { Bit::One } else { Bit::Zero },
        )
    }
}
