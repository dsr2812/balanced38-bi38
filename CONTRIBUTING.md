# Contributing to `bi38`

Thanks for looking. This is a research crate, not a product: correctness with
evidence comes first. The short version:

**Code is welcome. Claims need receipts. Zero is not a name.**

## What this crate is

`bi38` is the zero-free bijective base-38 name codec of the BALANCED38
number-system family. It is a 0.1.0 research preview; the exact core has no
normal dependencies (`no_std` + `alloc`). The house migration (11 December
2026) removed the old compatibility `from_u64(0) -> [1]` sentinel and
unchecked `to_u64`; this crate keeps the honest zero-free doors.

## What is welcome

- Bug reports with a minimal reproduction.
- Counterexamples to T1–T3 or to the zero rule.
- Tests, especially against the independent Python lane.
- Documentation fixes and examples.
- Independent replications of the repunit/range/301 checks.
- Small, focused fixes.

## What needs a conversation first

Open an issue before writing code if you want to:

- change the zero rule, the digit range, the canonical form, or the public
  API;
- add a normal dependency (the codec has none, by design);
- change a theorem or a receipt;
- touch other repositories (the house migration is separate).

## What is not accepted

- Any zero name, or a `from_u64(0) -> [1]` compatibility sentinel in this
  crate.
- An unchecked `to_u64`; `checked_to_u64` is the only fold.
- Digits outside `1..=38`, an empty name, or more than 16 tokens.
- Normal dependencies in the codec.
- Weakening, renaming, or deleting a theorem in `THEOREMS.md` or its tests.
- Editing a historical result or receipt; corrections go in a new errata.
- Private project names, provenance narratives, or gate/BCS coupling.

## Reporting a bug

Use the bug template and include:

1. the exact command;
2. `rustc --version` and `cargo --version`;
3. the smallest name or `u64` that shows the problem;
4. expected and actual output;
5. the commit or version.

If it is a name/value error, say whether you checked the independent Python
lane (`oracle/zero_free.py`).

## Reporting a counterexample

Use the counterexample template. Quote the claim and its receipt, give the
name/value, the command, and the output. A counterexample is a gift: if it
holds, we publish an errata and credit you. If it does not, we show the run
that refutes it.

## Pull requests

- One change per PR. Small is better.
- From the repository root:

  ```sh
  cargo build --locked
  cargo test --locked
  python3 oracle/zero_free.py
  cargo package --offline
  ```

- For a name/range/zero change, include the Python row that changes (or the
  new row) and a negative control (a case that must fail).
- Sign off your commits with `git commit -s` (Developer Certificate of
  Origin). There is no CLA.
- Keep the diff focused; do not reformat unrelated code.

## The two-lane rule

The Rust lane (`bi38`) and the independent Python lane (`oracle/zero_free.py`)
stay separate. The Python lane encodes/decodes independently and checks the
repunit/range/palindrome claims; the Rust lane must match. Do not make one
compute the other's expected answer.

## Labels and response

Maintainers label issues `bug`, `claim`, `needs-receipt`, `owner-decision`,
or `good-first-issue`. Response is best effort; there is no SLA. A claim or
counterexample gets priority over a feature request.

## Security

Do not open a public issue for a vulnerability. See `SECURITY.md`.

## License

MIT. By contributing, you agree your contribution is licensed under MIT and
that you have the right to submit it. AI-assisted contributions are allowed;
disclose the tool if it matters, but the receipt is the test.
