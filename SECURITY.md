# Security policy

## Supported versions

`bcs60` 0.1.x is the current release. It is a 0.x research preview; fixes
land on the main branch.

## Reporting a vulnerability

Use GitHub's private vulnerability reporting on this repository. Do not open
a public issue.

Include:

- the commit or version;
- the exact command and the input;
- what happened and what you expected;
- the impact: panic, wrong result, wrong exactness flag, hang, or a canonical
  form failure;
- whether the independent Python `fractions` lane agrees.

## Scope

In scope: arithmetic correctness, canonical form (reduction, sign, zero),
exactness flags, overflow behaviour, digit/display failures, and supply-chain
issues (the exact core has no normal dependencies).

Out of scope: approximation or performance claims; the `u128` bound as such
(it is documented); results computed by the Python lane and attributed to the
Rust; the omitted `Traced`/transcendental features.

## Response

Best effort, no SLA. We will confirm receipt, reproduce, and publish an
errata if the report holds. Please do not include secrets or private data in
a report.
