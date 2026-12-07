//! Evaluate the public terminal covector at WHIR's challenge points.
use super::{
    sumcheck::terminal_mask_weights, template::Template, Fr, PUBLIC_WORDS, SECTORS, WORDS,
};
use ark_ff::{AdditiveGroup, Field};
use whir::algebra::{eq_weights, linear_form::LinearForm};

fn prefix_weight(point: &[Fr], start: usize, free_low_bits: usize) -> Fr {
    point[..point.len() - free_low_bits]
        .iter()
        .enumerate()
        .fold(Fr::ONE, |w, (i, &x)| {
            w * if (start >> (point.len() - 1 - i)) & 1 == 1 {
                x
            } else {
                Fr::ONE - x
            }
        })
}

pub struct SectorForm {
    local: Vec<Fr>,
    sector: Vec<Fr>,
    masks: Vec<Fr>,
}
impl SectorForm {
    pub fn new(template: &Template, public: &[Fr], s: &[Fr], rho: Fr) -> (Self, Fr) {
        let sector_bits = SECTORS.next_power_of_two().ilog2() as usize;
        let mut sector = eq_weights(&s[..sector_bits]);
        sector.truncate(SECTORS);
        let (local, pc) =
            template.contract(&eq_weights(&s[sector_bits..]), [Fr::ONE, rho, rho.square()]);
        let known = sector
            .iter()
            .zip(public.chunks_exact(PUBLIC_WORDS))
            .map(|(weight, row)| {
                *weight * (pc[0] + row.iter().zip(&pc[1..]).map(|(x, c)| *x * c).sum::<Fr>())
            })
            .sum();
        let masks = terminal_mask_weights(s, rho);
        assert_eq!(
            (sector.len() * local.len() + masks.len()).next_power_of_two(),
            WORDS
        );
        (
            Self {
                local,
                sector,
                masks,
            },
            known,
        )
    }
    pub fn coefficient(&self, index: usize) -> Fr {
        assert!(index < WORDS);
        let used = self.sector.len() * self.local.len();
        if index < used {
            self.sector[index / self.local.len()] * self.local[index % self.local.len()]
        } else {
            self.masks.get(index - used).copied().unwrap_or(Fr::ZERO)
        }
    }
    fn subcube(&self, point: &[Fr], offset: usize, stride: usize) -> Fr {
        if point.is_empty() {
            return self.coefficient(offset);
        };
        let distance = stride << (point.len() - 1);
        let x = point[0];
        if x == Fr::ZERO {
            return self.subcube(&point[1..], offset, stride);
        };
        if x == Fr::ONE {
            return self.subcube(&point[1..], offset + distance, stride);
        };
        let lo = self.subcube(&point[1..], offset, stride);
        let hi = self.subcube(&point[1..], offset + distance, stride);
        lo + x * (hi - lo)
    }
    /// Split each contiguous, generally unaligned sector into aligned dyadic intervals.
    /// A fixed interval's high address bits contribute one scalar. Its low-bit MLE
    /// is shared by every sector with that local offset and interval length.
    pub fn arbitrary_mle(&self, point: &[Fr]) -> Fr {
        let len = self.local.len();
        let align = len.trailing_zeros() as usize;
        let unit = 1usize << align;
        let largest = len.ilog2() as usize;
        let mut intervals = vec![Vec::<(usize, Fr)>::new(); largest + 1];
        for (j, &w) in self.sector.iter().enumerate() {
            let start = j * len;
            let end = start + len;
            let mut pos = start;
            while pos < end {
                let height = ((end - pos).ilog2() as usize).min(pos.trailing_zeros() as usize);
                assert!(height >= align);
                intervals[height]
                    .push(((pos - start) / unit, w * prefix_weight(point, pos, height)));
                pos += 1usize << height;
            }
        }
        let mut values = self.local.clone();
        for h in 0..align {
            let x = point[point.len() - 1 - h];
            for k in 0..values.len() / 2 {
                let lo = values[2 * k];
                let hi = values[2 * k + 1];
                values[k] = lo + x * (hi - lo)
            }
            values.truncate(values.len() / 2);
        }
        let mut result = Fr::ZERO;
        for h in align..=largest {
            for &(k, w) in &intervals[h] {
                result += w * values[k]
            }
            if h < largest {
                let stride = 1usize << (h - align);
                let x = point[point.len() - 1 - h];
                let next = values.len() - stride;
                for k in 0..next {
                    let lo = values[k];
                    let hi = values[k + stride];
                    values[k] = lo + x * (hi - lo)
                }
                values.truncate(next);
            }
        }
        let base = len * self.sector.len();
        for (i, &c) in self.masks.iter().enumerate() {
            result += c * prefix_weight(point, base + i, 0)
        }
        result
    }
}
impl LinearForm<Fr> for SectorForm {
    fn size(&self) -> usize {
        WORDS
    }
    fn accumulate(&self, out: &mut [Fr], scale: Fr) {
        assert_eq!(out.len(), WORDS);
        for (index, word) in out.iter_mut().enumerate() {
            *word += scale * self.coefficient(index);
        }
    }
    fn mle_evaluate(&self, point: &[Fr]) -> Fr {
        assert_eq!(WORDS, 1usize << point.len());
        let mut stride = 1;
        let mut offset = 0;
        let mut prefix = point.len();
        for &x in point.iter().rev() {
            if x == Fr::ONE {
                offset += stride
            } else if x != Fr::ZERO {
                break;
            };
            prefix -= 1;
            stride *= 2
        }
        if prefix <= 12 {
            self.subcube(&point[..prefix], offset, stride)
        } else {
            self.arbitrary_mle(point)
        }
    }
}
