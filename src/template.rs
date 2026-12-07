//! Stock FILR1CS1 row encoding. Each sector has the same local column layout.
use super::{read_fr, Fr, AUX, PUBLIC_WORDS, ROWS, SECTORS};
use sha2::{Digest, Sha256};

const TEMPLATE_SHA256: &str = "2c28af4245480fdb1b3c5056a823062b94cd54417488e89693cbed587be2fd91";
pub const EXPANDED_SHA256: &str =
    "77f9e4145ce53149eee97f9941e2b46021202e256a017e4537196bd15d364b43";
const PRIVATE: u32 = 1 << 31;

enum Column {
    Public(usize),
    Auxiliary(usize),
}

struct Term {
    offset: usize,
    column: Column,
    coefficient: Fr,
}

pub struct Template {
    terms: Vec<Term>,
    sides: Vec<std::ops::Range<usize>>,
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

impl Template {
    pub fn parse(bytes: &[u8], expand: bool) -> Result<Self, &'static str> {
        if bytes.len() != 18_221_480 || hex::encode(Sha256::digest(bytes)) != TEMPLATE_SHA256 {
            return Err("unrecognized sector template");
        }
        let dimensions = [read_u32(bytes, 8), read_u32(bytes, 12), read_u32(bytes, 16)];
        if &bytes[..8] != b"FILR1CS1"
            || dimensions != [PUBLIC_WORDS as u32, AUX as u32, ROWS as u32]
        {
            return Err("unexpected template dimensions");
        }
        // The size and digest above authenticate all offsets before parsing.
        let mut terms = Vec::with_capacity(488_374);
        let mut sides = Vec::with_capacity(3 * ROWS);
        let mut offset = 20;
        for _ in 0..3 * ROWS {
            let count = read_u32(bytes, offset) as usize;
            offset += 4;
            let start = terms.len();
            for _ in 0..count {
                let id = read_u32(bytes, offset);
                let column = match id {
                    i if i <= PUBLIC_WORDS as u32 => Column::Public(i as usize),
                    i if i >= PRIVATE && i - PRIVATE < AUX as u32 => {
                        Column::Auxiliary((i - PRIVATE) as usize)
                    }
                    _ => return Err("invalid template column"),
                };
                let coefficient =
                    read_fr(&bytes[offset + 4..offset + 36]).ok_or("invalid coefficient")?;
                terms.push(Term {
                    offset,
                    column,
                    coefficient,
                });
                offset += 36;
            }
            sides.push(start..terms.len());
        }
        if offset != bytes.len() || terms.len() != 488_374 {
            return Err("incorrect term count");
        }
        let result = Self { terms, sides };
        if expand {
            result.check_expansion(bytes)?;
        }
        Ok(result)
    }

    fn check_expansion(&self, bytes: &[u8]) -> Result<(), &'static str> {
        let mut hash = Sha256::new();
        hash.update(b"FILR1CS1");
        for n in [PUBLIC_WORDS, AUX, ROWS] {
            hash.update(((SECTORS * n) as u32).to_le_bytes());
        }
        let mut block = bytes[20..].to_vec();
        for sector in 0..SECTORS {
            for term in &self.terms {
                let global = match term.column {
                    Column::Public(0) => 0,
                    Column::Public(n) => (sector * PUBLIC_WORDS + n) as u32,
                    Column::Auxiliary(n) => PRIVATE | (sector * AUX + n) as u32,
                };
                block[term.offset - 20..term.offset - 16].copy_from_slice(&global.to_le_bytes());
            }
            hash.update(&block);
        }
        if hex::encode(hash.finalize()) != EXPANDED_SHA256 {
            return Err("expanded matrix digest mismatch");
        }
        Ok(())
    }

    pub fn contract(&self, rows: &[Fr], powers: [Fr; 3]) -> (Vec<Fr>, Vec<Fr>) {
        use ark_ff::AdditiveGroup;
        let mut local = vec![Fr::ZERO; AUX];
        let mut public = vec![Fr::ZERO; PUBLIC_WORDS + 1];
        for (row, sides) in self.sides.chunks_exact(3).enumerate() {
            for (terms, power) in sides.iter().zip(powers) {
                let weight = rows[row] * power;
                for term in &self.terms[terms.clone()] {
                    let target = match term.column {
                        Column::Public(n) => &mut public[n],
                        Column::Auxiliary(n) => &mut local[n],
                    };
                    *target += term.coefficient * weight;
                }
            }
        }
        (local, public)
    }
}
