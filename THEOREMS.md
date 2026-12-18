# Theorems — zero-free base-38 names

**Status:** **PROVED** — paper proofs plus finite code checks. **Not Lean.**
**Not ESTABLISHED** — no external independent replication yet.

A `k`-token name is a sequence of `k` digits from `1..=38`. Its value is

```text
V(d_1, …, d_k) = d_1·38^{k−1} + … + d_k.
```

The all-ones name is `R_k = (38^k − 1)/37`.

## T1 — Repunit

The smallest `k`-token name is the all-ones name.

*Proof.* Every digit is at least 1, so
`V(d_1, …, d_k) ≥ 38^{k−1} + … + 1 = R_k`. The all-ones name attains `R_k`
and is a valid `k`-token name. ∎

**Check:** the public oracle checks the minimum over all `k`-token tuples for `k=1..4`; the Rust test checks `R_k` and that `R_k−1` has fewer tokens; `k=5..10` is the low boundary; 0 failures.

## T2 — Range

The `k`-token names fill exactly `[R_k, R_{k+1} − 1]`, with no gap and no
duplicate.

*Proof.* The minimum is `R_k` (T1). The maximum is all-`38`:
`38·(38^k − 1)/37 = R_{k+1} − 1`. There are `38^k` names, and the interval
has `(R_{k+1} − 1) − R_k + 1 = 38^k` values, so it is enough to prove
distinctness. Suppose two `k`-token names first differ at position `j`.
The difference from that position is at least `38^{k−j}`; the remaining
`k−j` digits can contribute at most
`37(38^{k−j−1} + … + 1) = 38^{k−j} − 1`. The difference cannot be zero, so
the names are distinct. ∎

**Check:** the public oracle checks min/max/count over all tuples `k=1..4` and the low/high boundary `k=5..10`; the Rust test checks the per-value token count, the high all-38s and that `R_k−1` has fewer tokens; 0 failures.

## T3 — Palindromes

There are **301** token-level palindromic names ≤10,000: `38 + 38 + 225`.

*Proof.* `R_4 = 56,355 > 10,000`, so only `k = 1, 2, 3` occur. A one-token
palindrome is any of the 38 digits. A two-token palindrome has equal tokens:
38. For three tokens `a b a`, `1,445a + 38b ≤ 10,000`: for `a=1..5` there
are 190 pairs, for `a=6` there are 35, total 225. The total is 301. ∎

**Check:** exhaustive `n = 1..10,000`; `{1: 38, 2: 38, 3: 225}`; total 301;
`R_4 = 56,355 > 10,000`; the 10,000 decoder spot; 0 failures.

## The zero rule

Zero has no name. The codec's honest door is
`try_from_u64(0) -> None`; there is no `from_u64(0) -> [1]` sentinel and no
unchecked `to_u64`. The value 1 is the name `01`, not zero. The staging
extraction is **SUPPORTED**: no normal dependencies, 6/6 codec tests,
the repunit/range/301 checks.

## What this does not show

- Not Lean; the three proofs are paper proofs plus finite code checks.
- Not ESTABLISHED; that needs external independent replication.
- No BCS, `weave-num`, gate or `wide_b38` claim.
- The house migration (11 December 2026) removed the old compatibility
  sentinel and unchecked fold; the house now uses the honest zero-free doors
  as well.

## Code checks

- The crate's unit tests: zero refusal, 1..=1000 round-trips, invalid digits,
  repunit `k=1..10`, range `k=1..4`, and 301 palindromes.
- `oracle/zero_free.py` — the independent Python encoder/decoder and the same
  three checks.

## Boundary

Paper proofs plus finite checks. Not Lean, not ESTABLISHED.
