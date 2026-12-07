# Licenses and provenance

The Filecoin verification drivers, measurement summaries and synthetic data in this repository are provided under the [MIT License](LICENSE).

| Component | Origin and license | Role |
|---|---|---|
| WHIR | worldfnd/whir at `72fc4abfcdb07e2814eef867b249959f8f994f13`, MIT or Apache-2.0 | Cargo fetches the unmodified public library. The local Rust sources implement the Filecoin statement, outer sumcheck verification and public terminal form. |
| Registered Filecoin circuit | rust-fil-proofs at `4412ffd917d59c017c08aecf42801ee45588539d`, MIT or Apache-2.0 | Source of the stock WindowPoSt matrix and public-input order. The 18,221,480-byte template was regenerated from the blank circuit and checked byte for byte. |
| Poseidon | Neptune 11.0.0, used by filecoin-hashers 14.1.0 and filecoin-proofs 19.1.0 | Two- and eight-input round constants in canonical little-endian form. The Python reference independently derives them from the Grain parameter seed and Cauchy MDS rule. |
| Binius64 | binius-zk/binius64 at `6fee9c7638d250ba4573f245d7470e206e91fab8`, MIT or Apache-2.0 | Optional public dependency for circuit-specific verification-key construction, hashing and validation of the two saved translation proofs. |
| Client and backend comparison records | Lotus, Forest/FVM, Filecoin Groth16 and libiop/Aurora | Measurement extracts. The records describe the statement, source pins where applicable and validation boundary. |

Public source releases retain their original copyrights. Cargo locks contain the resolved registry versions and crate checksums. [WHIR MIT](licenses/whir-MIT.txt) · [WHIR Apache](licenses/whir-Apache.txt) · [Filecoin copyright](licenses/filecoin-COPYRIGHT) · [Filecoin MIT](licenses/filecoin-MIT.txt) · [Filecoin Apache](licenses/filecoin-Apache.txt) · [Binius MIT](licenses/binius-MIT.txt) · [Binius Apache](licenses/binius-Apache.txt)

AI-assisted coding agents, including Codex and Claude Opus, contributed to implementation, experimental design, code review, documentation and packaging. Reviewers can check the public statement, archived packets and negative controls independently. This is a research implementation.
