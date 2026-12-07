//! Verify a full registered 32 GiB partition using public inputs and a pinned template.
mod form;
mod sumcheck;
mod template;

use ark_ff::{AdditiveGroup, Field, Fp256, MontBackend, MontConfig};
use ark_serialize::CanonicalDeserialize;
use form::SectorForm;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs, process::ExitCode, sync::Arc};
use sumcheck::{degree, eq_at, extrapolate, terminal_value};
use template::Template;
use whir::{
    algebra::{
        embedding::Identity,
        linear_form::LinearForm,
        ntt::{NttEngine, ReedSolomon, NTT},
    },
    hash,
    transcript::{codecs::Empty, DomainSeparator, Proof, VerifierMessage, VerifierState},
    DecodingRegime, Mode, Params, ProtocolConfig, RateSchedule,
};

#[derive(MontConfig)]
#[modulus = "52435875175126190479447740508185965837690552500527637822603658699938581184513"]
#[generator = "7"]
pub struct FilecoinScalar;
type Fr = Fp256<MontBackend<FilecoinScalar, 4>>;
type Config = ProtocolConfig<Identity<Fr>>;
const SECTORS: usize = 2349;
const PUBLIC_WORDS: usize = 11;
const ROWS: usize = 53_333;
const AUX: usize = 54_024;
const WORDS: usize = 1 << 27;
const SUITE: &str =
    "filecoin-window-v1.2-registered-2349-ordered-sectors-masked-boolean-sumcheck-whir-v1";

fn read_fr(word: &[u8]) -> Option<Fr> {
    (word.len() == 32)
        .then(|| Fr::deserialize_compressed(word).ok())
        .flatten()
}

fn challenge<S: VerifierMessage<U = u8>>(state: &mut S, exclude_one: bool) -> Fr {
    loop {
        let point: Fr = state.verifier_message();
        if point != Fr::ZERO && (!exclude_one || point != Fr::ONE) {
            return point;
        }
    }
}

fn envelope(raw: &[u8]) -> Option<Proof> {
    if !(16..=2_000_000).contains(&raw.len()) || &raw[..8] != b"FILSUM01" {
        return None;
    }
    let a = u32::from_le_bytes(raw[8..12].try_into().ok()?) as usize;
    let b = u32::from_le_bytes(raw[12..16].try_into().ok()?) as usize;
    if a.checked_add(b)? != raw.len() - 16 {
        return None;
    }
    Some(Proof {
        narg_string: raw[16..16 + a].to_vec(),
        hints: raw[16 + a..].to_vec(),
    })
}

fn verify(
    config: &Config,
    session: &str,
    template: &Template,
    public: &[Fr],
    proof: &Proof,
) -> Option<()> {
    let domain = DomainSeparator::protocol(config)
        .session(&(SUITE, session))
        .instance(&Empty);
    let mut state = VerifierState::new_std(&domain, proof);
    let commitment = config.receive_commitment(&mut state).ok()?;
    let rounds = (SECTORS.next_power_of_two() * ROWS.next_power_of_two()).ilog2() as usize;
    let r: Vec<_> = (0..rounds).map(|_| challenge(&mut state, true)).collect();
    let mut claim = Fr::ZERO;
    let mut s = Vec::with_capacity(rounds);
    for i in 0..rounds {
        let first = state.prover_message::<Fr>().ok()?;
        let mut values = vec![first, claim - first];
        values.extend(state.prover_messages_vec::<Fr>(degree(i) - 1).ok()?);
        let point = challenge(&mut state, true);
        claim = extrapolate(&values, point);
        s.push(point);
    }
    let abc = state.prover_messages_vec::<Fr>(3).ok()?.try_into().ok()?;
    let rho = challenge(&mut state, false);
    let (form, known) = SectorForm::new(template, public, &s, rho);
    let opening = terminal_value(abc, claim, eq_at(&r, &s), rho, known);
    let forms: [&dyn LinearForm<Fr>; 1] = [&form];
    let final_claim = config
        .verify(&mut state, commitment, &forms, &[opening])
        .ok()?;
    final_claim.verify(&forms).ok()?;
    state.check_eof().ok()?;
    Some(())
}

fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() != 4 || !(args[0] == "pinned" || args[0] == "expanded") {
        return Err("usage: windowpost-verifier pinned|expanded TEMPLATE PUBLIC PROOF".into());
    }
    let template = Template::parse(&fs::read(&args[1])?, args[0] == "expanded")?;
    let public_bytes = fs::read(&args[2])?;
    if public_bytes.len() != SECTORS * PUBLIC_WORDS * 32 {
        return Err("incorrect public input length".into());
    }
    let public = public_bytes
        .chunks_exact(32)
        .map(read_fr)
        .collect::<Option<Vec<_>>>()
        .ok_or("noncanonical public word")?;
    let mut hash = Sha256::new();
    hash.update(SUITE);
    hash.update((1u64 << 35).to_le_bytes());
    hash.update(hex::decode(template::EXPANDED_SHA256)?);
    hash.update(b"registered-underfilled-repeat-last-v1");
    hash.update((SECTORS as u64).to_le_bytes());
    hash.update(&public_bytes);
    let session = hex::encode(hash.finalize());
    let engine = Arc::new(NttEngine::<Fr>::new_from_fftfield());
    NTT.insert(engine as Arc<dyn ReedSolomon<Fr>>);
    let config = Config::derive(Params {
        mode: Mode::ZeroKnowledge,
        regime: DecodingRegime::Johnson,
        bits: 128,
        pow: 0,
        hash: hash::BLAKE3,
        size: WORDS,
        rate: 4,
        folds: [3, 3],
        schedule: RateSchedule::Stepping,
    })
    .unwrap();
    let raw = fs::read(&args[3])?;
    let accepted = envelope(&raw)
        .and_then(|p| verify(&config, &session, &template, &public, &p))
        .is_some();
    println!(
        "{}",
        json!({"accepted":accepted,"ordered_sectors":SECTORS,"session_sha256":session,"wire_bytes":raw.len()})
    );
    Ok(accepted)
}
fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(2),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
