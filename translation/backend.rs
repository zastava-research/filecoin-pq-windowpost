use anyhow::Result;
use binius_core::Word;
use binius_hash::StdHashSuite;
use binius_transcript::VerifierTranscript;
use binius_utils::serialization::SerializeBytes;
use binius_verifier::{config::StdChallenger, zk_config::ZKVerifier};
use sha2::{Digest, Sha256};

pub const LOG_INV_RATE: usize = 1;
pub type Verifier = ZKVerifier<StdHashSuite>;

pub fn verify(v: &Verifier, public: &[Word], proof: &[u8]) -> Result<()> {
    let mut transcript = VerifierTranscript::new(StdChallenger::default(), proof.to_vec());
    v.verify(public, &mut transcript)?;
    transcript.finalize()?;
    Ok(())
}

pub fn verification_key(vk: &Verifier) -> Result<(usize, String)> {
    let mut serialized = Vec::new();
    vk.serialize(&mut serialized)?;
    Ok((serialized.len(), hex::encode(Sha256::digest(&serialized))))
}
