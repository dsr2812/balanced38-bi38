#!/usr/bin/env python3
"""Independent zero-free bijective base-38 codec and checks.

The encoder/decoder here do not use the Rust crate. They check zero refusal,
the repunit minimum, the full k-token range, the high boundaries k=5..10 and
the 301 token-level palindromes. `check` is used instead of `assert`, so the
script is not vacuous under `python3 -O`.
"""

import sys
from itertools import product


def check(ok: bool, message: str) -> None:
    if not ok:
        print(f"FAIL: {message}")
        raise SystemExit(1)


def encode(n: int) -> str:
    if n <= 0:
        raise ValueError("zero has no name")
    digits = []
    while n > 0:
        r = (n - 1) % 38
        digits.append(r + 1)
        n = (n - 1) // 38
    if len(digits) > 16:
        raise ValueError("more than 16 tokens")
    return "-".join(f"{d:02d}" for d in reversed(digits))


def decode(name: str) -> int:
    if not name:
        raise ValueError("empty name")
    parts = name.split("-")
    if len(parts) > 16:
        raise ValueError("more than 16 tokens")
    n = 0
    for part in parts:
        if len(part) != 2 or not all("0" <= c <= "9" for c in part):
            raise ValueError(f"bad token: {part!r}")
        d = int(part)
        if not 1 <= d <= 38:
            raise ValueError(f"digit out of range: {d}")
        n = n * 38 + d
    return n


def main() -> int:
    # zero has no name.
    try:
        encode(0)
    except ValueError:
        pass
    else:
        check(False, "zero was encoded")
    check(encode(1) == "01", "1 != 01")
    check(encode(38) == "38", "38 != 38")
    check(encode(39) == "01-01", "39 != 01-01")
    check(decode("01") == 1, "01 != 1")
    check(decode("38") == 38, "38 != 38")
    check(decode("01-01") == 39, "01-01 != 39")
    for bad in ("", "-", "--", "0", "00", "000", "39", "99", "001", "01-",
                "-01", "01--01", "01-00", "00-01", "01-39", "38-01-", "1",
                "1-1", "01-1", "1-01", "+01", "01+02", " 01", "01 ", "01\t02",
                "01\n", "01_02", "01.02", "０１", "0１", "01-0１", "001-01"):
        try:
            decode(bad)
        except ValueError:
            pass
        else:
            check(False, f"bad name accepted: {bad!r}")

    # 1..=1000 round-trip.
    for n in range(1, 1001):
        check(decode(encode(n)) == n, f"round-trip {n}")

    # Repunit: R_k = (38^k - 1)/37 is the all-ones name.
    for k in range(1, 11):
        r = (38**k - 1) // 37
        name = encode(r)
        check(name.split("-") == ["01"] * k, f"repunit k={k}")
        check(decode(name) == r, f"repunit decode k={k}")

    # Range: k-token names fill [R_k, R_{k+1} - 1]. The minimum and maximum
    # are checked over all tuples for k=1..4; the count is 38^k.
    for k in range(1, 5):
        r = (38**k - 1) // 37
        high = (38 ** (k + 1) - 1) // 37 - 1
        mn = None
        mx = 0
        count = 0
        for tup in product(range(1, 39), repeat=k):
            v = 0
            for d in tup:
                v = v * 38 + d
            mn = v if mn is None or v < mn else mn
            mx = v if v > mx else mx
            count += 1
        check(mn == r, f"range min k={k}: {mn} != {r}")
        check(mx == high, f"range max k={k}: {mx} != {high}")
        check(count == 38**k, f"range count k={k}")
        check(encode(high).split("-") == ["38"] * k, f"range high name k={k}")
        if k > 1:
            below = encode(r - 1)
            check(len(below.split("-")) < k, f"below range k={k}")

    # Boundary k=5..13: low all-ones, high all-38.
    for k in range(5, 14):
        r = (38**k - 1) // 37
        high = (38 ** (k + 1) - 1) // 37 - 1
        check(encode(r).split("-") == ["01"] * k, f"boundary low k={k}")
        check(encode(high).split("-") == ["38"] * k, f"boundary high k={k}")
        check(decode(encode(r)) == r, f"boundary low decode k={k}")
        check(decode(encode(high)) == high, f"boundary high decode k={k}")

    # 16-token limits: valid but wider than u64; 17 tokens refused by decode.
    r16 = (38**16 - 1) // 37
    check(encode(r16).split("-") == ["01"] * 16, "16-token low")
    check(decode(encode(r16)) == r16, "16-token low decode")
    max16 = (38**17 - 1) // 37 - 1
    check(encode(max16).split("-") == ["38"] * 16, "16-token high")
    check(decode(encode(max16)) == max16, "16-token high decode")
    seventeen = "-".join(["01"] * 17)
    try:
        decode(seventeen)
    except ValueError:
        pass
    else:
        check(False, "17 tokens accepted")

    # Deterministic random u64 round-trip (splitmix64, 20,000 values).
    mask = (1 << 64) - 1
    state = 0x123456789ABCDEF0

    def splitmix64(x):
        x = (x + 0x9E3779B97F4A7C15) & mask
        z = x
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        return x, z ^ (z >> 31)

    random_checked = 0
    for _ in range(20_000):
        state, n = splitmix64(state)
        if n == 0:
            continue
        name = encode(n)
        check(decode(name) == n, f"random round-trip {n}")
        check(len(name.split("-")) <= 13, f"random length {n}")
        random_checked += 1
    check(random_checked == 20_000, f"random count {random_checked}")

    # Token-level palindromes <= 10,000: 301.
    r4 = (38**4 - 1) // 37
    check(r4 == 56_355, f"R_4 = {r4}")
    check(r4 > 10_000, "R_4 must exceed 10,000")
    check(decode(encode(10_000)) == 10_000, "10,000 decoder spot")
    palindromes = 0
    by_len = {1: 0, 2: 0, 3: 0}
    for n in range(1, 10_001):
        tokens = encode(n).split("-")
        if tokens == tokens[::-1]:
            palindromes += 1
            by_len[len(tokens)] = by_len.get(len(tokens), 0) + 1
    check(palindromes == 301, f"palindromes = {palindromes}")
    check(by_len[1] == 38 and by_len[2] == 38 and by_len[3] == 225, f"by_len {by_len}")

    print("codec: zero refused; 1..=1000 round-trip")
    print("repunit: 1..10 ok")
    print("range: 1..4 min/max/count; boundary 5..13")
    print(f"palindromes: {palindromes} {by_len}")
    print("limits: 16 tokens; random 20,000 u64 round-trips")
    print("result: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
