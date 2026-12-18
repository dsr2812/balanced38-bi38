# Changelog

## 0.1.1 — 18 December 2026

- Expanded coverage: exhaustive single/two-token names, repunit/range
  boundaries, u64 and 13-token overflow limits, 100,000 deterministic random
  u64 round-trips, parser/constructor refusal matrix and wide/16-token limits.
- The independent Python oracle `oracle/zero_free.py` is now included in the
  crate package and expanded with boundary, random and token-limit checks.
- Corrected documentation: the house `Bi38` migration (11 December 2026)
  already removed the old `from_u64(0) -> [1]` sentinel and unchecked
  `to_u64`; the crate keeps the honest zero-free doors.
- No public API, arithmetic, zero-rule or normal-dependency change.

## 0.1.0 — 11 December 2026

- Zero-free bijective base-38 names: non-empty digits `1..=38`, big-endian,
  hyphen display (`01`, `01-01`, `38-38`).
- `try_from_u64(0) -> None`; **no** `from_u64(0) -> [1]` sentinel.
- `checked_to_u64` only; no unchecked `to_u64`.
- `new`/`from_slice` validate the digits and the 16-token limit;
  `Display`/`FromStr` implement the hyphen names.
- `no_std` with `alloc`; **no normal dependencies**.
- Three zero-free theorems — repunit, range, 301 palindromes — **PROVED**
  (paper + code), not Lean, not ESTABLISHED. Checks: 6/6 crate tests,
  repunit `k=1..10`, range `k=1..4`, 301 palindromes.
- Limits: no zero; 16 tokens; `checked_to_u64` for values that fit a `u64`;
  the house compatibility sentinel is deliberately excluded.
