# Security policy

## Supported versions

`bi38` 0.1.x is the current release. It is a 0.x research preview; fixes
land on the main branch.

## Reporting a vulnerability

Use GitHub's private vulnerability reporting on this repository. Do not open
a public issue.

Include:

- the commit or version;
- the exact command and the name/input;
- what happened and what you expected;
- the impact: a zero name, an out-of-range digit accepted, a wrap, a parse
  failure, or a wrong range/palindrome count;
- whether the independent Python lane agrees.

## Scope

In scope: zero refusal, digit validation, name display/parse, `checked_to_u64`
behaviour, the 16-token limit, and supply-chain issues (the codec has no
normal dependencies).

Out of scope: the house compatibility sentinel; the gate; BCS;
performance claims; the `u64` limit as such (it is documented).

## Response

Best effort, no SLA. We will confirm receipt, reproduce, and publish an
errata if the report holds. Please do not include secrets or private data in
a report.
