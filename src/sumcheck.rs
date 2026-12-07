//! Public round identities and terminal opening coefficients.
use super::Fr;
use ark_ff::{AdditiveGroup, Field};

pub fn degree(round: usize) -> usize {
    if round == 0 {
        5
    } else {
        3
    }
}

fn mask_basis(x: Fr, d: usize) -> impl Iterator<Item = Fr> {
    let half = Fr::from(2u64).inverse().unwrap();
    let mut power = Fr::ONE;
    (0..d).map(move |_| {
        power *= x;
        power - half
    })
}

pub(super) fn eq(x: Fr, y: Fr) -> Fr {
    (Fr::ONE - x) * (Fr::ONE - y) + x * y
}

pub fn eq_at(r: &[Fr], s: &[Fr]) -> Fr {
    assert_eq!(r.len(), s.len());
    r.iter().zip(s).map(|(a, b)| eq(*a, *b)).product()
}

fn selector_vanishes(x: Fr) -> Fr {
    x * (x - Fr::ONE)
}

// Interpolate the degree-at-most-five polynomial represented by values at 0,...,d.
// A challenge coinciding with any of these small nodes is valid.
pub fn extrapolate(values: &[Fr], x: Fr) -> Fr {
    let mut diffs = [Fr::ZERO; 6];
    diffs[..values.len()].copy_from_slice(values);
    let mut result = diffs[0];
    let mut binomial = Fr::ONE;
    for i in 1..values.len() {
        for j in 0..values.len() - i {
            diffs[j] = diffs[j + 1] - diffs[j];
        }
        binomial *= (x - Fr::from((i - 1) as u64)) / Fr::from(i as u64);
        result += binomial * diffs[0];
    }
    result
}

pub fn terminal_mask_weights(s: &[Fr], rho: Fr) -> Vec<Fr> {
    let vanish = selector_vanishes(s[0]);
    let mut weights = vec![vanish, vanish * rho, vanish * rho.square()];
    let rho3 = rho.square() * rho;
    for (i, &x) in s.iter().enumerate() {
        weights.extend(mask_basis(x, degree(i)).map(|v| rho3 * v));
    }
    weights
}

pub fn terminal_value(abc: [Fr; 3], claim: Fr, equal: Fr, rho: Fr, known: Fr) -> Fr {
    let [a, b, c] = abc;
    let g = claim - equal * (a * b - c);
    a + rho * (b + rho * (c + rho * g)) - known
}
