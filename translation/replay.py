"""Recompute both compound commitments and optionally replay the archived Binius proofs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from primitives import keccak256, parse_word, poseidon, word_bytes

PROFILES = {
    "sector": (2, lambda b: hashlib.sha256(b).digest(), "2cf3d861acda1ff59047887b7c9bb0f30e010206c750e02f77457a1642b46c0e"),
    "sector-keccak4": (4, keccak256, "b2b8827f6cc2dd4265259eb165c8a3e1a7fcc927c27ff719f51354379068f6dd"),
}


def tree(leaves, arity, compress):
    while len(leaves) > 1:
        if len(leaves) % arity:
            raise ValueError("incomplete tree")
        leaves = [compress(leaves[i:i+arity]) for i in range(0, len(leaves), arity)]
    return leaves[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, nargs="?", help="enable full Binius replay using this executable")
    binary = parser.parse_args().binary
    fixtures = HERE/"fixtures"
    raw = (fixtures/"sector17.replica").read_bytes()
    if len(raw) != 2048 or hashlib.sha256(raw).hexdigest() != "b374409c988fe19299ca2ded3437669d4bfff313ed8e7800c9720c392e8c9d32":
        raise ValueError("wrong synthetic replica")
    leaves = [raw[i:i+32] for i in range(0,len(raw),32)]
    root = tree([parse_word(leaf) for leaf in leaves], 8, poseidon)
    comm_c = word_bytes(1017)
    old = word_bytes(poseidon([1017, root]))
    for profile,(arity,digest,vk) in PROFILES.items():
        new = digest(comm_c+tree(leaves,arity,lambda children: digest(b"".join(children))))
        statement = fixtures/(profile+".public")
        if old+new != statement.read_bytes():
            raise ValueError(f"{profile}: public roots differ")
        print(json.dumps({"profile":profile, "old":old.hex(), "new":new.hex()}), flush=True)
        if binary:
            result = subprocess.run([binary.resolve(), "replay", profile, statement, fixtures/(profile+".binius")],
                                    env={**os.environ,"RAYON_NUM_THREADS":"1"},
                                    check=True,capture_output=True,text=True)
            row = json.loads(result.stdout.splitlines()[-1])
            if row["vk_sha256"] != vk or row["accepted"] is not True or row["changed_public_outputs_rejected"] != 2 or row["proof_bytes"] != 640704:
                raise ValueError(f"{profile}: unexpected verification result")
            print(json.dumps(row),flush=True)


if __name__ == "__main__":
    main()
