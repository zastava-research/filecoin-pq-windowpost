"""Public K2349 proof replay. Pass the binary built from Cargo.toml."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
SECTOR_BYTES = 1 << 35
K = 2349
RANDOMNESS = bytes.fromhex("556928f64907ee9b5411c9536149f16db5c72c6bd7b9274105b5bd9ec7ee0900")
MODULUS = 0x73EDA753299D7D483339D80809A1D80553BDA402FFFE5BFEFFFFFFFF00000001
TEMPLATE = "2c28af4245480fdb1b3c5056a823062b94cd54417488e89693cbed587be2fd91"
SESSION = "ba90ab3e152f8ea4dbed52cff54619fd5baaff453bfa114caab747a33d45c960"


def check_schedule(data):
    ids = [101, 209, 317, 421, 523]
    ids.extend(523 + 108*i for i in range(1, K-4))
    if len(data) != K*11*32 or len(ids) != K:
        raise ValueError("unexpected public vector length")
    commitments = set()
    for i, sector in enumerate(ids):
        row = data[i*352:(i+1)*352]
        commitment = row[:32]
        if int.from_bytes(commitment, "little") >= MODULUS:
            raise ValueError(f"noncanonical commitment at sector {sector}")
        commitments.add(commitment)
        for j in range(10):
            digest = hashlib.sha256(RANDOMNESS + struct.pack("<QQ", sector, j)).digest()
            index = int.from_bytes(digest[:8], "little") % (SECTOR_BYTES // 32)
            if row[(j+1)*32:(j+2)*32] != index.to_bytes(32, "little"):
                raise ValueError(f"wrong challenge at sector {sector}, ordinal {j}")
    if len(commitments) != K:
        raise ValueError("the occupied fixture must have distinct commitments")


def run(exe, name, mode, template, public, proof, expected):
    start = time.monotonic()
    proc = subprocess.run([exe, mode, template, public, proof],
                          env={**os.environ, "RAYON_NUM_THREADS": "1"}, capture_output=True, text=True)
    if proc.returncode != (0 if expected else 2):
        raise RuntimeError(f"{name}: unexpected exit {proc.returncode}: {proc.stderr[-500:]}")
    result = json.loads(proc.stdout)
    if result["accepted"] is not expected or result["ordered_sectors"] != K or result["wire_bytes"] != proof.stat().st_size:
        raise ValueError(f"{name}: unexpected verifier output")
    if name != "changed-final-challenge" and result["session_sha256"] != SESSION:
        raise ValueError("unexpected original public session")
    if name == "changed-final-challenge" and result["session_sha256"] == SESSION:
        raise ValueError("changed public input reused the original session")
    print(json.dumps({"case":name,"accepted":expected,"exit":proc.returncode,
                      "mode":mode,"wall_s":round(time.monotonic()-start,3),
                      "session_sha256":result["session_sha256"]}), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--proof", type=Path, help="another freshly blinded proof for this same public fixture")
    parser.add_argument("--expanded", action="store_true", help="also hash the complete remapped matrix on the positive run")
    opt = parser.parse_args()
    exe = opt.binary.resolve(strict=True)
    fixtures = HERE / "fixtures"
    public = fixtures / "public.fr"
    proof = (opt.proof or (fixtures / "proof.sumwhir")).resolve(strict=True)
    if proof.stat().st_size < 65:
        raise ValueError("truncated WHIR envelope")
    check_schedule(public.read_bytes())
    print(f"Matched all {10*K} ordered challenges on {K} distinct commitments.", flush=True)
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        template = work / "sector.r1cs"
        raw = gzip.decompress((fixtures/"sector.r1cs.gz").read_bytes())
        if hashlib.sha256(raw).hexdigest() != TEMPLATE or len(raw) != 18221480:
            raise ValueError("unexpected stock template")
        template.write_bytes(raw)
        full = "pinned"
        run(exe, "original", full, template, public, proof, True)
        if opt.expanded:
            run(exe, "expanded-matrix", "expanded", template, public, proof, True)
        altered = bytearray(public.read_bytes())
        altered[32*(11*(K-1)+3)] ^= 1
        changed_public = work/"changed.fr"
        changed_public.write_bytes(altered)
        run(exe, "changed-final-challenge", full, template, changed_public, proof, False)
        altered = bytearray(proof.read_bytes())
        altered[64] ^= 1
        changed_proof = work/"changed.sumwhir"
        changed_proof.write_bytes(altered)
        run(exe, "changed-proof-body", full, template, public, changed_proof, False)


if __name__ == "__main__":
    main()
