//! Rebuild a fixed verification key and replay a saved commitment-translation proof.
mod backend;
mod byte_hash;
mod poseidon;

use anyhow::{Result, ensure};
use backend::{LOG_INV_RATE, Verifier, verification_key, verify};
use binius_circuits::{
    bignum::{BigUint, assert_eq},
    keccak::fixed_length::keccak256,
};
use binius_core::Word;
use binius_frontend::{Circuit, CircuitBuilder, Wire};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};

type Block = [Wire; 4];

fn node(b: &CircuitBuilder, children: &[Block], keccak: bool) -> Block {
    if keccak {
        let msg = children.iter().flatten().copied().collect::<Vec<_>>();
        keccak256(b, &msg, 8 * msg.len())
    } else {
        byte_hash::sha256_node(b, children)
    }
}

fn verification_circuit(keccak: bool) -> Circuit {
    let b = CircuitBuilder::new();
    let fr = poseidon::Fr::new(&b);
    let public: Vec<_> = (0..2).map(|_| BigUint::new_inout(&b, 4)).collect();
    let private: Vec<_> = (0..65).map(|_| BigUint::new_witness(&b, 4)).collect();
    for x in &private {
        fr.canonical(&b, x);
    }
    let mut level = private[1..].to_vec();
    while level.len() > 1 {
        level = level.chunks_exact(8).map(|c| fr.hash(&b, c)).collect();
    }
    let old = fr.hash(&b, &[private[0].clone(), level[0].clone()]);
    assert_eq(&b, "old Filecoin commitment", &old, &public[0]);
    let block = |x: &BigUint| -> Block { x.limbs.as_slice().try_into().unwrap() };
    let mut level: Vec<Block> = private[1..].iter().map(block).collect();
    let arity = if keccak { 4 } else { 2 };
    while level.len() > 1 {
        level = level
            .chunks_exact(arity)
            .map(|c| node(&b, c, keccak))
            .collect();
    }
    let digest = node(&b, &[block(&private[0]), level[0]], keccak);
    assert_eq(
        &b,
        "new hash commitment",
        &BigUint {
            limbs: digest.to_vec(),
        },
        &public[1],
    );
    b.build()
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    ensure!(
        args.len() == 4 && args[0] == "replay",
        "usage: translation-verifier replay PROFILE PUBLIC PROOF"
    );
    let (keccak, pin) = match args[1].as_str() {
        "sector" => (
            false,
            "2cf3d861acda1ff59047887b7c9bb0f30e010206c750e02f77457a1642b46c0e",
        ),
        "sector-keccak4" => (
            true,
            "b2b8827f6cc2dd4265259eb165c8a3e1a7fcc927c27ff719f51354379068f6dd",
        ),
        _ => anyhow::bail!("unknown verification key"),
    };
    let bytes = fs::read(&args[2])?;
    ensure!(bytes.len() == 64, "expected two roots");
    let public: Vec<_> = bytes
        .chunks_exact(8)
        .map(|s| Word(u64::from_le_bytes(s.try_into().unwrap())))
        .collect();
    let circuit = verification_circuit(keccak);
    let vk = Verifier::setup(circuit.constraint_system().clone(), LOG_INV_RATE)?;
    drop(circuit);
    ensure!(
        verification_key(&vk)?.1 == pin,
        "verification-key digest mismatch"
    );
    let proof = fs::read(&args[3])?;
    verify(&vk, &public, &proof)?;
    for index in [0, 4] {
        let mut wrong = public.clone();
        wrong[index].0 ^= 1;
        ensure!(
            verify(&vk, &wrong, &proof).is_err(),
            "accepted changed public commitment"
        );
    }
    println!(
        "{}",
        json!({"accepted":true,"changed_public_outputs_rejected":2,"proof_bytes":proof.len(),"sha256":hex::encode(Sha256::digest(&proof)),"vk_sha256":pin})
    );
    Ok(())
}
