# Public replay of two 2 KiB commitment translations

For the disclosed synthetic replica, partition the 2,048 bytes into 64 canonical little-endian BLS12-381 field elements. The old commitment wraps a two-level arity-eight Poseidon tree with a two-input Poseidon hash. The alternatives wrap a binary SHA-256 tree or a four-way Keccak-256 tree, using the original 32-byte leaves and full-length digests. Both wrappers hash LE32(CommC) followed by the new root. Keccak uses suffix 0x01. The public input is the old and new commitments concatenated, 64 bytes. The sample CommC is 1017.

## Check the roots

Run `python3 -IB translation/replay.py` from the repository root. This standard-library check derives the Poseidon round constants, evaluates the trees from the replica and checks the saved public statements. [Root computation](primitives.py)

## Verify the proofs

Use Rust 1.98.1, Python 3.12 or later and a CPU supported by the pinned Binius64 backend. Allow several GB of RAM for circuit reconstruction. These commands install a public source archive under `vendor/` after checking its Git tree hash, then build only the translation verification driver.

```sh
curl -fL https://codeload.github.com/binius-zk/binius64/tar.gz/6fee9c7638d250ba4573f245d7470e206e91fab8 -o binius64.tar.gz
python3 -IB prepare_binius.py binius64.tar.gz
RUSTFLAGS="-C target-cpu=native" cargo +1.98.1 build --release --locked -j1 --manifest-path translation/Cargo.toml
python3 -IB translation/replay.py translation/target/release/translation-verifier
```

The executable reconstructs each constraint system to derive and pin its verification key. It consumes the public statement and proof, checks the complete transcript and rejects modifications to either public commitment. The replica is used by the independent root check. [Verification entry point](main.rs) · [Transcript check](backend.rs)

| Full conversion | Proof (B) | Proving phase (s) | Verification phase (s) |
|---|---:|---:|---:|
| Poseidon to binary SHA-256 | 640,704 | 16.260 | 2.359 |
| Poseidon to four-way Keccak-256 | 640,704 | 16.253 | 2.212 |

One trial per profile on one Apple M1 worker. Measurements refer to the issuing process. Binius64 uses its standard SHA-256 transcript with rate 1/2 and a 96-bit FRI query target. The experiment establishes the synthetic 2 KiB relation. A 32 GiB migration and an authorized Filecoin state transition require separate evidence. [Recorded measurements](../records/translation.json)

The measured backend revision `6fee9c7638d250ba4573f245d7470e206e91fab8` was an experimental BaseFold padding repair. The 6 December 2026 observation recorded the upstream change as open and unmerged, at a later revision. Security of the repair remains subject to review. [Dated upstream record](upstream.json) · [Upstream pull request](https://github.com/binius-zk/binius64/pull/2542)
