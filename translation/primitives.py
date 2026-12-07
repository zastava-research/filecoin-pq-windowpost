"""Reference Poseidon and Keccak for the disclosed 64-word fixture."""
from functools import lru_cache

P = 0x73EDA753299D7D483339D80809A1D80553BDA402FFFE5BFEFFFFFFFF00000001
PARTIAL_ROUNDS = {2: 55, 8: 57}


def word_bytes(value):
    return value.to_bytes(32, "little")


def parse_word(data):
    value = int.from_bytes(data, "little")
    if len(data) != 32 or value >= P:
        raise ValueError("invalid scalar encoding")
    return value


@lru_cache(maxsize=2)
def parameters(arity):
    width = arity + 1
    partial = PARTIAL_ROUNDS[arity]
    fields = ((1, 2), (1, 4), (255, 12), (width, 12), (8, 10), (partial, 10))
    state = int("".join(format(v, f"0{bits}b") for v, bits in fields) + "1" * 30, 2)
    mask = (1 << 80) - 1
    taps = (17, 28, 41, 56, 66, 79)

    def clock():
        nonlocal state
        bit = sum((state >> shift) & 1 for shift in taps) & 1
        state = ((state << 1) & mask) | bit
        return bit

    for _ in range(160):
        clock()
    keys = []
    while len(keys) < width * (8 + partial):
        candidate = 0
        for _ in range(255):
            while True:
                emit, value = clock(), clock()
                if emit:
                    candidate = (candidate << 1) | value
                    break
        if candidate < P:
            keys.append(candidate)
    mds = [[pow(width + i + j, -1, P) for j in range(width)] for i in range(width)]
    return keys, mds


def poseidon(inputs):
    arity = len(inputs)
    width = arity + 1
    partial = PARTIAL_ROUNDS[arity]
    keys, mds = parameters(arity)
    state = [(1 << arity) - 1, *inputs]
    for r in range(8 + partial):
        state = [(x + keys[r * width + i]) % P for i, x in enumerate(state)]
        for i in range(width if r < 4 or r >= 4 + partial else 1):
            state[i] = pow(state[i], 5, P)
        state = [sum(x * c for x, c in zip(state, row)) % P for row in mds]
    return state[1]


MASK = 2**64 - 1
RC = [
    0x1,
    0x8082,
    0x800000000000808A,
    0x8000000080008000,
    0x808B,
    0x80000001,
    0x8000000080008081,
    0x8000000000008009,
    0x8A,
    0x88,
    0x80008009,
    0x8000000A,
    0x8000808B,
    0x800000000000008B,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x800A,
    0x800000008000000A,
    0x8000000080008081,
    0x8000000000008080,
    0x80000001,
    0x8000000080008008,
]
ROT = [
    0,
    1,
    62,
    28,
    27,
    36,
    44,
    6,
    55,
    20,
    3,
    10,
    43,
    25,
    39,
    41,
    45,
    15,
    21,
    8,
    18,
    2,
    61,
    56,
    14,
]


def rol(a, r):
    return ((a << r) | (a >> (64 - r))) & MASK


def keccak256(message):
    """Legacy Keccak-256 with 136-byte rate and original Keccak padding."""
    padded = bytearray(message)
    padded.append(1)
    padded.extend(bytes((-len(padded)) % 136))
    padded[-1] ^= 0x80
    a = [0] * 25
    for offset in range(0, len(padded), 136):
        for i in range(17):
            a[i] ^= int.from_bytes(
                padded[offset + 8 * i : offset + 8 * i + 8], "little"
            )
        for rc in RC:
            c = [a[x] ^ a[x + 5] ^ a[x + 10] ^ a[x + 15] ^ a[x + 20] for x in range(5)]
            d = [c[(x - 1) % 5] ^ rol(c[(x + 1) % 5], 1) for x in range(5)]
            b = [0] * 25
            for y in range(5):
                for x in range(5):
                    b[y + 5 * ((2 * x + 3 * y) % 5)] = rol(
                        a[x + 5 * y] ^ d[x], ROT[x + 5 * y]
                    )
            for y in range(5):
                for x in range(5):
                    a[x + 5 * y] = b[x + 5 * y] ^ (
                        (~b[(x + 1) % 5 + 5 * y]) & b[(x + 2) % 5 + 5 * y]
                    )
            a[0] ^= rc
    return b"".join(v.to_bytes(8, "little") for v in a[:4])
