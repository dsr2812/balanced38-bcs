# Governance

## Who decides

The project owner is the final arbiter. Maintainers (including AI agents
working under the owner's direction) may triage, review, and merge routine
changes; the owner signs off on releases, public claims, and policy changes.

## Claims

A claim is not established by tests alone. The theorem pack needs:

1. a paper proof for the general statement;
2. an independent code check over a declared finite domain;
3. a receipt: exact command, toolchain, output and commit;
4. an adversarial pass;
5. **ESTABLISHED** only with an external independent replication.

T1–T4 are **PROVED** (paper + code), not Lean, not ESTABLISHED. A PR that
changes a theorem must say so and update `THEOREMS.md` and the checks.

## Merging

- Routine fixes: CI green and maintainer review.
- Arithmetic, canonical-form or flag changes: CI, the Python `Fraction`
  corpus, a negative control, and owner review.
- Theorem changes: a new proof and check, not an edit to an old receipt.
- Release, tag, or publish: owner only, in writing.

## Disagreement

Evidence wins. If a result is wrong, we publish an errata and keep the
original visible; we do not silently rewrite history. If a contributor
disagrees with a ruling, the ruling stands until a receipt changes it.

## Scope

The project accepts correctness, tests, documentation and replication. It
does not accept feature creep, normal dependencies in the exact core, silent
overflows, approximate values relabelled exact, or claims that mix the Rust
and Python lanes.

## Changes to this document

The owner approves; the change is recorded in the project's decision log.
