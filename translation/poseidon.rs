//! Filecoin's Neptune Poseidon over BLS12-381 Fr, using Binius 64-bit words.
use binius_circuits::bignum::{
    BigUint, BigUintDivideHint, PseudoMersennePrimeField, add, assert_eq, biguint_lt,
    num_biguint_from_u64_limbs, textbook_mul, textbook_square,
};
use binius_core::Word;
use binius_frontend::{CircuitBuilder, Hint};
use num_bigint::BigUint as Integer;

const MODULUS: [u64; 4] = [
    0xffff_ffff_0000_0001,
    0x53bd_a402_fffe_5bfe,
    0x3339_d808_09a1_d805,
    0x73ed_a753_299d_7d48,
];

fn integer() -> Integer {
    num_biguint_from_u64_limbs(MODULUS)
}

fn constant(b: &CircuitBuilder, n: &Integer, len: usize) -> BigUint {
    BigUint::new_constant(b, n).zero_extend(b, len)
}

struct RowHint;

impl Hint for RowHint {
    const NAME: &'static str = "filecoin.poseidon.cauchy-row.v1";
    fn shape(&self, dims: &[usize]) -> (usize, usize) {
        assert_eq!(dims.len(), 1);
        (5, 5)
    }
    fn execute(&self, _: &[usize], _: &[Word], _: &mut [Word]) {
        unreachable!("verification-key construction only")
    }
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

pub struct Fr {
    field: PseudoMersennePrimeField,
    p: Integer,
}

impl Fr {
    pub fn new(b: &CircuitBuilder) -> Self {
        let p = integer();
        let gap = (Integer::from(1u8) << 256usize) - &p;
        let field = PseudoMersennePrimeField::new(b, 256, &gap.to_u64_digits());
        Self { field, p }
    }

    pub fn canonical(&self, b: &CircuitBuilder, value: &BigUint) {
        b.assert_true(
            "canonical Fr encoding",
            biguint_lt(b, value, self.field.modulus()),
        );
    }

    fn reduce(&self, b: &CircuitBuilder, xy: BigUint) -> BigUint {
        let (q, r) = BigUintDivideHint::call(b, &xy.limbs, &self.field.modulus().limbs);
        // For canonical factors the honest quotient is below p. Only four
        // quotient limbs participate. The full eight-limb identity binds them.
        let quotient = BigUint {
            limbs: q[..4].to_vec(),
        };
        let remainder = BigUint { limbs: r };
        self.canonical(b, &remainder);
        let qp = textbook_mul(b, &quotient, self.field.modulus());
        let rhs = add(b, &qp, &remainder.zero_extend(b, 8));
        assert_eq(b, "exact quotient identity", &xy, &rhs);
        remainder
    }

    fn fifth(&self, b: &CircuitBuilder, x: &BigUint) -> BigUint {
        let x2 = self.reduce(b, textbook_square(b, x));
        let x4 = self.reduce(b, textbook_square(b, &x2));
        self.reduce(b, textbook_mul(b, &x4, x))
    }

    fn row(&self, b: &CircuitBuilder, state: &[BigUint], i: usize) -> BigUint {
        // M[i,j] is 1/(width+i+j) in Fr. Its denominators have a small
        // common multiple, even for width nine. Prove one quotient per row.
        let width = state.len();
        let den = width + i..2 * width + i;
        let d = den.clone().fold(1, |a, v| a / gcd(a, v) * v);
        let mut terms = state.iter().zip(den).map(|(x, denom)| {
            let k = constant(b, &Integer::from((d / denom) as u64), 1);
            textbook_mul(b, x, &k)
        });
        let first = terms.next().expect("nonempty row");
        let c = terms.fold(first, |a, x| add(b, &a, &x));
        let hinted = b.call_hint(RowHint, &[d], &c.limbs);
        let y = BigUint {
            limbs: hinted[..4].to_vec(),
        };
        let k = BigUint {
            limbs: hinted[4..].to_vec(),
        };
        self.canonical(b, &y);
        let d = Integer::from(d as u64);
        let lhs = add(b, &c, &constant(b, &(&self.p * &d), 5));
        let dy = textbook_mul(b, &y, &constant(b, &d, 1));
        let kp = textbook_mul(b, self.field.modulus(), &k);
        assert_eq(b, "Cauchy row integer identity", &lhs, &add(b, &dy, &kp));
        y
    }

    pub fn hash(&self, b: &CircuitBuilder, inputs: &[BigUint]) -> BigUint {
        let (partial, keys): (usize, &[u8]) = match inputs.len() {
            2 => (55, include_bytes!("params/h2.bin")),
            8 => (57, include_bytes!("params/h8.bin")),
            _ => panic!("supported Filecoin arities are 2 and 8"),
        };
        let width = inputs.len() + 1;
        assert_eq!(keys.len(), width * (8 + partial) * 32);
        let mut round_keys = keys.chunks_exact(32);
        let mut state = vec![constant(b, &Integer::from((1u64 << inputs.len()) - 1), 4)];
        state.extend_from_slice(inputs);
        for round in 0..8 + partial {
            for (i, x) in state.iter_mut().enumerate() {
                let key = constant(b, &Integer::from_bytes_le(round_keys.next().unwrap()), 4);
                let v = self.field.add(b, x, &key);
                *x = if i == 0 || round < 4 || round >= 4 + partial {
                    self.fifth(b, &v)
                } else {
                    v
                };
            }
            if round == 7 + partial {
                return self.row(b, &state, 1);
            }
            state = (0..width).map(|i| self.row(b, &state, i)).collect();
        }
        unreachable!()
    }
}
