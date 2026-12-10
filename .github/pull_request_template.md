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
$ cargo test --locked --features std
...
```

- [ ] `cargo build --locked --no-default-features`
- [ ] `cargo test --locked --features std`
- [ ] `cargo doc --no-deps`
- [ ] `cargo package --offline`
- [ ] `python3 oracle/theorems.py` regenerated `tests/theorems.tsv` (if the
      corpus or flag law changed)

## Arithmetic / canonical / flag changes

- [ ] Python `Fraction` rows updated
- [ ] negative control included
- [ ] no silent `u128` overflow
- [ ] zero/sign canonical form preserved

## Dependencies

- [ ] no normal dependencies added to the exact core

## Checklist

- [ ] one change, focused diff
- [ ] commits signed off (`git commit -s`)
- [ ] no secrets, no absolute paths
- [ ] docs updated if behavior changed
