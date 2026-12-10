# Contributing to `bcs60`

Thanks for looking. This is a research crate, not a product: correctness with
evidence comes first. The short version:

**Code is welcome. Claims need receipts.**

## What this crate is

`bcs60` is the exact base-60 rational lane of the BALANCED38 number-system
family. It is a **research preview** at 0.1.0; the exact core has no normal
dependencies (`no_std` + `alloc`). The published `balanced38` / `libb38` pair
and `wide_b38` are different lanes; `weave-num` and the gate are separate.

## What is welcome

- Bug reports with a minimal reproduction.
- Counterexamples to T1–T4 or to the crate's limits.
- Tests, especially against the independent Python `fractions` lane.
- Documentation fixes and examples.
- Independent replications of the 65,536-row corpus or the 1,000-row
  termination check.
- Small, focused fixes.

## What needs a conversation first

Open an issue before writing code if you want to:

- change arithmetic, normalization, the canonical zero/sign rules, or the
  public API;
- add a normal dependency (the exact core has none, by design);
- add the `Traced` provenance layer or the `sqrt`/`ln`/`exp`/`cos`/`sin`
  methods (outside 0.1.0; they would be a feature with its own design);
- change a theorem, a label, or a receipt;
- add a benchmark or a performance claim.

## What is not accepted

- Silent `u128` wraps. Overflow must panic `BCS overflow`, not wrap.
- Calling an `Approx` window exact.
- Weakening, renaming, or deleting a theorem in `THEOREMS.md` or its tests.
- Editing a historical result or receipt; corrections go in a new errata.
- Adding a provenance/trace narrative or private project names.
- Adding normal dependencies to the exact core.
- “Fixing” the canonical zero to a negative zero, or dropping the sign bit.

## Reporting a bug

Use the bug template and include:

1. the exact command;
2. `rustc --version` and `cargo --version`;
3. the smallest `BCS` input that shows the problem;
4. expected and actual output;
5. the commit or version.

If the bug is an arithmetic or flag error, say whether you checked the
independent Python `fractions` lane (`oracle/theorems.py` /
`tests/theorems.tsv`).

## Reporting a counterexample

Use the counterexample template. Quote the claim and its receipt, give the
value, the command, and the output. A counterexample is a gift: if it holds,
we publish an errata and credit you. If it does not, we show the run that
refutes it.

## Pull requests

- One change per PR. Small is better.
- From the repository root:

  ```sh
  cargo build --locked --no-default-features
  cargo test --locked --features std
  cargo run --example exactness
  cargo doc --no-deps
  cargo package --offline
  ```

  The theorem test reads `tests/theorems.tsv`; regenerate it with
  `python3 oracle/theorems.py` if you change the corpus or the flag law.
- For an arithmetic, canonical-form or flag change, include:
  - the Python `Fraction` row that changes (or the new row);
  - a negative control (a case that must fail);
  - a note on whether the theorem proofs still hold.
- Sign off your commits with `git commit -s` (Developer Certificate of
  Origin). There is no CLA.
- Keep the diff focused; do not reformat unrelated code.

## The two-lane rule

The Rust lane (`bcs60`) and the independent Python lane (`fractions`) stay
separate. The Python lane generates the expected rows; the Rust lane must
match them. Do not make the Rust compute the Python's expected answer, or the
Python call the Rust engine. The test data is `tests/theorems.tsv`.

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
