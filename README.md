# Post-Quantum WindowPoSt for Filecoin

Can Filecoin transition to post-quantum storage proofs without resealing existing replicas? We are developing a hash-based alternative to Filecoin’s pairing-based Groth16 WindowPoSt proofs. It combines Sumcheck and WHIR over the BLS12-381 scalar field while preserving the existing Poseidon commitments and registered circuit. [Registered Filecoin circuit](https://github.com/filecoin-project/rust-fil-proofs/blob/4412ffd917d59c017c08aecf42801ee45588539d/storage-proofs-post/src/fallback/circuit.rs)

We generated and independently verified a proof for a full partition of the registered 32 GiB WindowPoSt v1.2 relation. Its 125,279,217 R1CS constraints cover 2,349 distinct synthetic sectors, each with its own replica commitment and ten challenges. [Public inputs](fixtures/public.fr) · [Archived proof](fixtures/fresh-export.sumwhir)

## Key results

| Metric | Result |
|---|---:|
| Distinct occupied synthetic sectors | 2,349 |
| R1CS constraints | 125,279,217 |
| Expanded partition matrix / single-sector template | 42.8 GB / 18.2 MB |
| Fresh synthetic witness generation through completed proof | 663.6 s (11 min 3.6 s) |
| Proof generation with an existing witness, separate trial | 601.6 s (10 min 1.6 s) |
| Proof size / peak prover RSS, continuous run | 318,080 bytes / 6.58 GB |
| Linux job resources | 8 Genoa vCPUs, 10 GiB memory limit |
| Independent macOS verification, pinned template / expanded-matrix check | 4.75 s / 33.26 s |

The partition repeats one sector circuit. Remapping its rows and columns recreates the full 42.8 GB matrix from an 18.2 MB template and preserves every constraint. The prover streams commitments, runs NTTs and Sumcheck folds in parallel, and decodes the witness once for reuse. The verifier factors its public linear form across sectors and local rows. [Template mapping](src/template.rs) · [Sumcheck identities](src/sumcheck.rs) · [Public linear form](src/form.rs) · [Timing and verification records](records/fresh-export.json)

You can build the verifier, replay the saved proofs and test altered inputs without a witness. The prover timings and Lotus/Forest runs are available as measurement records. The optimized prover is outside this verifier release. All experiments use synthetic replicas. Live provider performance, consensus integration and end-to-end post-quantum security remain open.

## Verify the saved proof

Use a 64-bit machine, Rust/Cargo 1.98.1 and Python 3.12 or later. Run from the repository root. Cargo fetches the pinned public WHIR source and locked registry packages on the first build.

```sh
cargo +1.98.1 build --release --locked -j1
python3 -IB replay.py target/release/windowpost-verifier --proof fixtures/fresh-export.sumwhir
```

The driver reconstructs all 23,490 ordered challenges from the fixture roster and randomness, checks that the commitments are distinct, then launches three independent verifier processes. The original proof must pass. Changing a canonical challenge in the last sector and flipping a proof-body byte with the envelope intact must each produce exit status 2. Add `--expanded` to repeat the positive check while hashing all 42,802,209,560 bytes of the remapped matrix in memory-bounded blocks. To check a separately obtained proof for this statement, pass `--proof PATH`. To check the distribution's file hashes, run `shasum -a 256 -c SHA256SUMS`. [Replay driver](replay.py) · [Verifier](src/main.rs)

A fresh clone of the initial release on macOS ARM64 built the verifier with an empty Cargo home and target directory. The historical 318,176-byte packet passed in 5.278 s with the pinned template and 32.272 s with expanded-matrix hashing. Both mutations were rejected. The same clone also verified both 2 KiB conversions using cached public build dependencies. [Commands, environment and verdicts](records/release-replay.json)

## Statement and verification

Each sector contributes one replica commitment and ten leaf indices, serialized as eleven canonical little-endian 32-byte BLS12-381 scalar words. The 826,848-byte ordered vector is bound to the transcript along with the suite identifier, registered capacity, sector size and expanded matrix digest. The circuit checks ten arity-eight Poseidon paths and the compound commitment `CommR = Poseidon(CommC, CommRLast)`. An application must obtain the roster, commitments and challenge randomness from authenticated state. [Public input](fixtures/public.fr) · [Filecoin public-input construction](https://github.com/filecoin-project/rust-fil-proofs/blob/4412ffd917d59c017c08aecf42801ee45588539d/storage-proofs-post/src/fallback/compound.rs)

Local variable numbers repeat across sectors. Remapping them gives exactly the registered partition matrix. A masked Boolean sumcheck reduces the constraints to a terminal linear form, whose public coefficients factor across the sector and local-row coordinates. The verifier computes that form from the pinned template, verifies the WHIR opening and final claim and checks the end of the transcript. The historical prover used the same repetition, streaming commitments, striped transforms and bounded-memory opening to fit the run within its memory cap. This distribution supports independent proof verification. [Template mapping](src/template.rs) · [Sumcheck identities](src/sumcheck.rs) · [Public linear form](src/form.rs)

## Security considerations

*Transparent* describes how the proof system is set up. All parameters can be public, and setup requires no secret trapdoor. *Zero knowledge* concerns what a verifier learns about the witness. *Post-quantum security* concerns the guarantees that hold against a quantum adversary.

WHIR checks proximity to Reed–Solomon codes. Our proof layer uses Merkle commitments and Fiat–Shamir challenges. It uses BLS12-381 scalar-field arithmetic without relying on elliptic-curve pairings or a discrete-logarithm assumption. These properties motivate its use as a candidate for Filecoin’s post-quantum transition. [WHIR paper](https://eprint.iacr.org/2024/1586) · [Pinned implementation](https://github.com/worldfnd/whir/tree/72fc4abfcdb07e2814eef867b249959f8f994f13)

For the archived proofs we use Johnson decoding, rate 1/16, folds 3 and 3, BLAKE3 Merkle hashing, the Spongefish transcript, WHIR’s zero-knowledge mode and zero proof of work. The upstream parameter generator targets **128-bit classical security**. Establishing quantum knowledge soundness and zero knowledge for the complete Filecoin Sumcheck–WHIR argument requires analysis of its composition, transcript and concrete parameters. An independent implementation audit also remains outstanding.

## Operational considerations

Under the pinned mainnet policy, the challenge epoch is 20 epochs before the submission window opens. The window lasts another 60 epochs. At 30 seconds per epoch, that gives an **ideal 40 minutes from challenge to close**, including the 30-minute submission window. The early 97.15-minute proof and the 45.33-minute reference proof each exceeded that interval. The 11.06-minute synthetic witness-to-proof run fits within it for one partition. Live replica access, proof delivery, other partitions competing for resources and chain inclusion still consume time. This experiment measured none of those stages. [Window and lookback constants](https://github.com/filecoin-project/builtin-actors/blob/ddaf64a274043a462c7524c2c4559f062ec57e4e/runtime/src/runtime/policy.rs#L250-L305) · [Deadline calculation](https://github.com/filecoin-project/builtin-actors/blob/ddaf64a274043a462c7524c2c4559f062ec57e4e/actors/miner/src/deadlines.rs#L91-L106)

Delivery is a separate constraint. The miner actor allows **192 proof bytes per submitted partition** for this registered type. Lotus also applies a **65,536-byte default relay limit to the whole signed message**. The continuous run's **318,080-byte proof** exceeds both for one partition. An observer can verify a separately delivered proof against authenticated state. Making that proof authorize storage power would require protocol changes. [Registered proof size](https://github.com/filecoin-project/ref-fvm/blob/23b0a22d0277835c195b7e38903b832ddf87ca24/shared/src/sector/registered_proof.rs#L159-L173) · [Miner actor check](https://github.com/filecoin-project/builtin-actors/blob/ddaf64a274043a462c7524c2c4559f062ec57e4e/actors/miner/src/lib.rs#L566-L590) · [Lotus relay check](https://github.com/filecoin-project/lotus/blob/90f30c651ff0bbc423afbede382a2643988eb3b6/chain/messagepool/messagepool.go#L752-L755)

## Full-partition measurements

### Proving time with an existing witness

All four runs proved the same full partition at the same requested classical security target. These times begin with an existing witness and end with the proof. Fresh blinding can change packet length between trials.

| Prover configuration | CPU quota / memory limit | Proof generation | Peak prover RSS | Measurement |
|---|---|---:|---:|---|
| Bounded-memory prover | 0.75 core / 2 GiB | 5,828.886 s (97.15 min) | 1.42 GB | [Low-memory run](records/full-partition.json) |
| Reference, native build and eight workers | 8 vCPU / 10 GiB | 2,720.003 s (45.33 min) | 1.45 GB | [Reference](records/eight-vcpu.json) |
| Parallel commitments and openings | 8 vCPU / 10 GiB | 933.177 s (15.55 min) | 7.46 GB | [Parallel run](records/eight-vcpu-optimized.json) |
| Parallel sector folds, decoded witness reuse and striped commitments | 8 vCPU / 10 GiB | **601.592 s (10.03 min)** | 6.22 GB | [Existing-witness trial](records/fresh-export.json) |

At the same eight-vCPU quota and 10 GiB limit, the recorded proving time fell by a factor of **4.52**. The **9.69×** reduction from the earliest trial includes changes in CPU quota, memory, build flags and implementation. Witness cache residency also affects physical I/O. The reference's first residency sample was taken 12 seconds after job start. These are individual runs. The 663.593 s continuous measurement below includes a fresh witness export and a separate proof.

### Fresh witness and proof in one timed job

The same monotonic timer covered both the export of all 4,061,702,888 witness bytes and the complete proof. The regenerated witness, public inputs and sector template matched the historical digests. The process ran on Linux x86-64 on AMD EPYC Genoa with eight vCPUs and a 10 GiB memory limit. The witness page-cache sample taken immediately before proving found 991,627 of 991,627 pages resident. [Timing, digests and page sample](records/fresh-export.json)

| Stage | Wall time | Process peak RSS |
|---|---:|---:|
| Synthetic witness export and validation | 50.979 s | 269,291,520 B |
| Proof generation | 612.411 s | 6,583,242,752 B |
| **Elapsed from start to completed proof** | **663.593 s** | — |

The cgroup's peak usage including page cache reached 10,737,418,240 B, with 0 OOM kills. Its swap limit read `0` before proving and `max` after proving. The measurements do not establish peak swap use.

The overall elapsed time includes 0.203 s outside the two stage timers. The Linux public verifier ran after the timer. On macOS ARM64 a separate public verifier accepted the same packet in pinned-template and expanded-matrix modes. A changed final-sector public challenge and a changed packet byte were both rejected. These timings cover synthetic data already available to the job. Fetching live replicas, delivering the proof and chain inclusion are outside the measurement. A separate proof-only run of the same profile started with an existing witness and took 601.592 s for a different 317,760-byte packet. [Public verification results](records/fresh-export.json)

### Low-memory full proof and separate witness exports

| Stage | CPU quota / workers | Wall time | Process peak RSS | Output |
|---|---|---:|---:|---|
| Historical synthetic witness export | 0.75 / 1 | 501.446 s | 160,792,576 B | 4,061,702,888 B |
| Full proof | 0.75 / 1 | 5,828.886 s | 1,415,811,072 B | 318,176 B |
| Separate public verification, expanded matrix | 0.75 / 1 | 80.091 s | 30,715,904 B | accepted |
| Separate public verification, pinned template | 0.75 / 1 | 6.017 s | 30,580,736 B | accepted |
| Parallel witness export | 8 / 8 | 58.236 s | 272,175,104 B | byte-identical witness and public inputs |

The 6 December 2026 run used Linux x86-64 on AMD EPYC Genoa, 2 GiB cgroup memory and zero swap. The prover read 475,980,357,632 bytes and wrote 17,312,710,656 bytes at the cgroup block-I/O layer. Witness and scratch together occupied about 21.2 GB. The 7 December witness run had a 10 GiB limit and used a mean of 6.03 cores. It synchronized and hashed the witness while omitting the historical exporter's expanded-matrix output work. The two exporter timings therefore combine differences in available CPU and work performed. Periodic synthetic data supplies valid paths at the registered height. Storage-provider sealing, live sector I/O, network admission and on-chain dispute costs require separate measurements. [Stage records and artifact digests](records/full-partition.json)

The archived eight-vCPU reference and parallel-opening packets can also be replayed with the verifier above. Pass `--proof fixtures/eight-vcpu.sumwhir` or `--proof fixtures/eight-vcpu-optimized.sumwhir` and add `--expanded` for the full matrix check. Both packets passed public verification on Linux and macOS, including mutation controls. [Reference packet](fixtures/eight-vcpu.sumwhir) · [Parallel-opening packet](fixtures/eight-vcpu-optimized.sumwhir)

## Scaling with occupied sectors

Each row reports a freshly blinded proof. Verification times are separate processes. The M1 series used one worker. Its 256-sector run held the witness in memory. The two Linux runs used the bounded-memory prover at 0.75 core and 2 GiB. Bytes and times are observations for the indicated packet and implementation.

| Sectors | Platform | Proof (B) | Prove (s) | Prover peak RSS (decimal MB) | Verify, expanded / pinned (s) |
|---:|---|---:|---:|---:|---:|
| 5 | Apple M1 | 209,960 | 12.3 | 71.7 | 0.126 / 0.064 |
| 32 | Apple M1 | 238,288 | 61.9 | 122.2 | 0.669 / 0.165 |
| 64 | Apple M1 | 249,680 | 127.4 | 137.3 | 1.395 / 0.191 |
| 256 | Apple M1 | 279,384 | 579.1 | 767.3 | 5.335 / 0.888 |
| 512 | AMD EPYC | 288,024 | 1,118.5 | 409.3 | 18.025 / 1.513 |
| 2,349 | AMD EPYC | 318,176 | 5,828.9 | 1,415.8 | 80.091 / 6.017 |

The distribution fixes the verifier at full occupancy. The scaling records identify the individual packet and verifier mode at each smaller size. [Scaling records](records/scaling.json)

## Backend and commitment comparisons

The following three backends checked the same 21,866-row stock matrix for **two 2 KiB sectors**, ten challenges each, on an Apple M1. Groth16 used development parameters. Its proving time starts from native vanilla proofs and its verification time is a warm call. Aurora and QAP + WHIR times cover complete processes. The transparent reductions, transcripts and query schedules differ. This comparison uses a smaller circuit than the full-partition masked sumcheck above. [Measured trials](records/two-sector.json)

| Backend | Proof (B) | Prove (s) | Verify (s) |
|---|---:|---:|---:|
| Groth16, median | 192 | 3.31 | 0.00148 |
| Aurora / FRI, two-trial range | 1,357,108–1,368,036 | 22.42–24.21 | 7.639–7.681 |
| QAP + WHIR, median | 169,056 | 0.674 | 0.033 |

For **one 2 KiB sector with ten challenges**, the following are internal prover and verifier times on one Apple M1 worker. The native WHIR row gives medians of four trials. Non-native Poseidon/Binius64 used one fresh trial and the byte-hash rows used three each. Setup and witness export are separate. [One-sector measurements](records/one-sector.json)

| Commitment / proof system | Proof (bytes) | Prove (s) | Verify (ms) |
|---|---:|---:|---:|
| Original Poseidon / native-field WHIR | 160,816 | 0.295 | 12.2 |
| Original Poseidon / Binius64 | 640,704 | 16.794 | 2,191 |
| Binary SHA-256 / Binius64 | 393,216 | 0.586 | 463 |
| Binary Keccak-256 / Binius64 | 385,760 | 0.549 | 477 |
| Four-way Keccak-256 / Binius64 | 378,288 | 0.494 | 411 |

Proving the existing Poseidon paths in their native field gave the smallest proof and the fastest verification in these trials. This supports evaluating WHIR first for a migration that keeps existing replicas. WHIR requested a 128-bit classical target and Binius64 used a 96-bit FRI query target. Switching the hash or tree arity changes the commitment and the statement. A commitment migration would also have to establish that the old and new roots refer to the same data.

The optional conversion example takes one complete 2 KiB replica and verifies that the same 64 canonical words and CommC produce its original Poseidon commitment and its new SHA-256 or Keccak-256 commitment. Each saved Binius64 proof is 640,704 B. Both the commitments and the proofs can be checked independently. [Translation replay](translation/README.md)

## Filecoin state boundary

On a synthetic five-sector state snapshot, the pinned Lotus miner/state APIs and Forest's FVM4 state-tree route produced the same ordered commitments. Each projected the same 826,848 public bytes after registered repeat-last padding. Separate public verifiers accepted the 208,968-byte proof for that statement. Swapping two commitments in a second valid state root changed the public inputs and both replays rejected the proof. These tests cover offline state projection and sidecar verification. Consensus adoption and proof data availability remain protocol-design questions. [Client receipts and source pins](records/state-projection.json)

Upstream licenses, artifact provenance and AI-assisted engineering are documented in the [notices](NOTICE.md).
