//! Standard SHA-256 over an ordered sequence of 32-byte children. Each block contains four LE limbs.
use binius_circuits::{bytes::swap_bytes, sha256::sha256_fixed};
use binius_frontend::{CircuitBuilder, Wire};

pub fn sha256_node(b: &CircuitBuilder, children: &[[Wire; 4]]) -> [Wire; 4] {
    let mask = b.add_constant_64(u32::MAX.into());
    let words: Vec<_> = children
        .iter()
        .flatten()
        .flat_map(|&w| {
            let v = swap_bytes(b, w);
            [b.shr(v, 32), b.band(v, mask)]
        })
        .collect();
    let out = sha256_fixed(b, &words, words.len() * 4);
    std::array::from_fn(|i| swap_bytes(b, b.bxor(b.shl(out[2 * i], 32), out[2 * i + 1])))
}
