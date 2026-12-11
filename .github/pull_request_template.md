## What changed

## Why

## Does this change a claim or a theorem?

- [ ] No — code, tests, or docs only
- [ ] Yes — claim/theorem and receipt:

If yes, link the proof/check and the updated `THEOREMS.md`. A theorem change
without a new proof and check is not merged.

## Receipt

Paste the commands and the tail of the output:

```text
$ cargo test --locked
...
```

- [ ] `cargo build --locked`
- [ ] `cargo test --locked`
- [ ] `python3 oracle/zero_free.py`
- [ ] `cargo package --offline`

## Zero / names

- [ ] zero still refused (`try_from_u64(0) -> None`)
- [ ] no `from_u64` sentinel added
- [ ] `checked_to_u64` still the only fold
- [ ] digits still `1..=38`, ≤16 tokens
- [ ] negative control included

## Dependencies

- [ ] no normal dependencies added

## Checklist

- [ ] one change, focused diff
- [ ] commits signed off (`git commit -s`)
- [ ] no secrets, no absolute paths
- [ ] docs updated if behavior changed
