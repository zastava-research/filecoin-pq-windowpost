# Transparent WindowPoSt for Filecoin

A transparent proof verifies all **125,279,217 constraints** of the registered 32 GiB WindowPoSt v1.2 circuit for **2,349 distinct synthetic sectors**. One eight-vCPU, 10 GiB job took **663.593 s** from the start of fresh witness export to completion of a **318,080-byte proof**. The public verifier needs only the packet, the public inputs and an 18,221,480-byte sector matrix template. [Saved proof](fixtures/fresh-export.sumwhir) · [Measured stages and controls](records/fresh-export.json)

Filecoin's Groth16 proof uses a circuit-specific setup and pairing assumptions. A transparent hash-based proof offers a way to study circuit upgrades and exposure to quantum attacks on elliptic-curve assumptions. Keeping the stock Poseidon paths and sealed-replica commitments lets that change be evaluated without rewriting providers' replicas. This experiment replaces the WindowPoSt proof layer. The sealing relation, chain state transitions and their security assumptions remain separate research questions. [Filecoin circuit](https://github.com/filecoin-project/rust-fil-proofs/blob/4412ffd917d59c017c08aecf42801ee45588539d/storage-proofs-post/src/fallback/circuit.rs)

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

The WHIR configuration uses BLS12-381 Fr, the Johnson decoding regime, rate 1/16, folds 3 and 3, BLAKE3 Merkle hashing, the Spongefish transcript, zero-knowledge mode and zero proof of work. The upstream parameter generator targets **128-bit classical security**. A quantum knowledge-soundness and hiding analysis for the entire composition remains open. The artifact has received no independent security audit. [Pinned WHIR source](https://github.com/worldfnd/whir/tree/72fc4abfcdb07e2814eef867b249959f8f994f13)

## Full-partition measurements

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

### Eight-vCPU reference run

With eight Rayon workers, a Genoa-native release build, and a 10 GiB memory limit, a second freshly blinded proof took **45 min 20 s**. It used the same statement and classical target. The process averaged 1.79 CPU cores, and its peak RSS was 1.45 GB. Physical reads totaled 86.5 MB. All 991,627 witness pages were resident when sampled 12 seconds after job start. The prover still requested 593.4 GB of auxiliary data, the same logical volume as the 0.75-core run. The available memory and warm page cache absorbed most repeated reads. These two runs changed CPU quota, instruction selection, build features and memory together. The timings give their combined effect. Both exclude witness export, proof delivery and inclusion.

The 318,656-byte proof passed both Linux verifier modes and four rejection controls. A separate arm64 build accepted it and rejected changes to its final-sector input and proof. To replay it, run the command below after building the verifier. [Stage and resource counters](records/eight-vcpu.json) · [Proof](fixtures/eight-vcpu.sumwhir)

```sh
python3 -IB replay.py target/release/windowpost-verifier --proof fixtures/eight-vcpu.sumwhir --expanded
```

### Eight-vCPU optimized prover

A fresh proof from an existing witness took **933.177 s (15 min 33 s)** and occupied **318,592 B**. With the same eight-vCPU quota and 10 GiB limit, the optimized prover used 7.46 GB peak RSS, compared with 1.45 GB for the 45 min 20 s reference. Its logical auxiliary reads fell from 593.4 GB to 203.5 GB. The cgroup recorded 2.40 GB of physical reads and 17.18 GB of writes. Both proving times exclude witness export, verification, delivery and inclusion.

Both Linux verifier modes accepted the packet, and four Linux mutation checks rejected it. A separate public Rust build on macOS ARM64 accepted the same bytes in both modes and rejected a changed final-sector challenge and a changed proof byte. The archived proofs bind the same 2,349-sector statement and matrix. [Measurement and public checks](records/eight-vcpu-optimized.json) · [Proof](fixtures/eight-vcpu-optimized.sumwhir)

```sh
python3 -IB replay.py target/release/windowpost-verifier --proof fixtures/eight-vcpu-optimized.sumwhir --expanded
```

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

For **one 2 KiB sector with ten openings**, a native-field WHIR proof against its original Poseidon commitment was 160,816 B. Binius64 required 640,704 B for that commitment, 393,216 B for a binary SHA-256 commitment and 378,288 B for four-way Keccak-256. Changing the tree changes the public statement. Binius64 used a 96-bit FRI query target. These opening proofs are distinct from the full-vector conversions. [One-sector measurements](records/one-sector.json)

The optional conversion example takes one complete 2 KiB replica and verifies that the same 64 canonical words and CommC produce its original Poseidon commitment and its new SHA-256 or Keccak-256 commitment. Each saved Binius64 proof is 640,704 B. Both the commitments and the proofs can be checked independently. [Translation replay](translation/README.md)

## Filecoin state boundary

On a synthetic five-sector state snapshot, the pinned Lotus miner/state APIs and Forest's FVM4 state-tree route produced the same ordered commitments. Each projected the same 826,848 public bytes after registered repeat-last padding. Separate public verifiers accepted the 208,968-byte proof for that statement. Swapping two commitments in a second valid state root changed the public inputs and both replays rejected the proof. These tests cover offline state projection and sidecar verification. Consensus adoption and proof data availability remain protocol-design questions. [Client receipts and source pins](records/state-projection.json)

Upstream licenses, artifact provenance and AI-assisted engineering are documented in the [notices](NOTICE.md).
