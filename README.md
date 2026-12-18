# `bi38`

[![CI](https://github.com/dsr2812/balanced38-bi38/actions/workflows/ci.yml/badge.svg)](https://github.com/dsr2812/balanced38-bi38/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/bi38.svg)](https://crates.io/crates/bi38)
[![docs.rs](https://docs.rs/bi38/badge.svg)](https://docs.rs/bi38)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Zero-free bijective base-38 names.

A `Bi38` is a non-empty digit string with digits `1..=38`. Names display as
two-digit tokens joined by hyphens: `01` is 1, `38` is 38, `01-01` is 39.
**Zero has no name.** The type cannot represent it.

## Example

```rust
use bi38::Bi38;

assert_eq!(Bi38::try_from_u64(0), None);

let one = Bi38::try_from_u64(1).expect("one has a name");
assert_eq!(one.to_string(), "01");
assert_eq!(one.checked_to_u64(), Some(1));

let thirty_nine = Bi38::try_from_u64(39).expect("39 has a name");
assert_eq!(thirty_nine.to_string(), "01-01");
assert_eq!(thirty_nine.checked_to_u64(), Some(39));

let parsed: Bi38 = "01-01".parse().expect("the name is valid");
assert_eq!(parsed, thirty_nine);
```

## The zero rule

- `try_from_u64(0)` returns `None`.
- There is **no** `from_u64(0) -> [1]` sentinel.
- `checked_to_u64` is the only fold to `u64`; it refuses wide or invalid
  values instead of wrapping.
- `new`/`from_slice` reject the empty name, digit `0`, digit `39`, and more
  than 16 tokens.

The house `Bi38` migration (11 December 2026) removed the old compatibility
`from_u64(0) -> [1]` sentinel and unchecked `to_u64`; house callers use
`try_from_u64`/`checked_to_u64` with explicit zero handling. This crate keeps
that honest zero-free rule.

## The three theorems

1. **Repunit** — the smallest `k`-token name is the all-ones name, value
   `R_k = (38^k − 1)/37`.
2. **Range** — the `k`-token names fill exactly `[R_k, R_{k+1} − 1]`, with no
   gap and no duplicate.
3. **Palindromes** — there are **301** token-level palindromic names
   ≤10,000: `38 + 38 + 225`.

The proofs and the finite checks are in `THEOREMS.md`. The label is
**PROVED** (paper + code), **not Lean**, **not ESTABLISHED**.

## Limits

- No zero value exists; the type is zero-free by construction.
- At most 16 tokens; `checked_to_u64` is defined for values that fit a
  `u64` (at most 13 tokens).
- `no_std` with `alloc`; **no normal dependencies**.
- The digits are stored big-endian; `Display` writes two-digit tokens.

## What this is not

- Not `bcs60` (exact base-60 rationals), `wide_b38` (wide integers), or the
  gate.
- Not the house sentinel type; no `from_u64` zero collision.
- No `Traced` provenance, no gate result, no private estate material.
- No Lean formalization and no external replication: **PROVED**, not
  **ESTABLISHED**.

## Tests

```sh
cargo build --locked
cargo test --locked
cargo run --example names
cargo package --offline
```

The suite is **12/12**: six unit tests (zero refusal, small round-trips,
invalid digits, repunit k=1..10, range k=1..4, the **301** palindromes and
wide/parse limits) plus six integration coverage tests (exhaustive
single/two-token names, repunit/range/u64/13-token boundaries, 100,000
deterministic random u64 round-trips, parser/constructor refusal matrix and
wide/16-token limits). The independent Python lane `oracle/zero_free.py` is
included in the crate tarball and also checks boundaries, random values and
token limits.

## Contributing

Read `CONTRIBUTING.md` first. Zero is not a name; claims need receipts.
Report vulnerabilities privately per `SECURITY.md`, not in a public issue.
Governance is in `GOVERNANCE.md`.

## License

MIT.
