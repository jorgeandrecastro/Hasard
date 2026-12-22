# Contributing to Hasard

Thank you for helping improve Hasard. Contributions should be understandable,
focused and verifiable. The contributor remains responsible for every change,
including code or text produced with assistance from an AI tool.

## Code and AI assistance

- Submit code you understand well enough to explain, review and maintain.
  Generated code is not exempt: inspect it, check it against the surrounding
  design, and test it before proposing it.
- Prefer writing the pull request title and description yourself. They should
  explain the problem and the solution in your own words, not read like an
  unreviewed generated summary.
- If AI helped create or revise code, tests, documentation or the pull request
  description, disclose what it helped produce. Name the relevant files or
  sections and describe the kind of assistance. For example:
  `AI assistance: drafted the initial test; I reviewed and ran it.`
- Simple spelling or grammar checks of your own writing do not need to be
  disclosed.
- You are responsible for correctness, licensing, attribution and any
  generated content included in your contribution. Do not submit code you
  cannot explain or have not reviewed.

## Automatically submitted pull requests

Pull requests opened autonomously by an AI agent, bot or other automation
without prior human review and validation are not accepted and may be closed
by the maintainers without a code review. AI tools may assist a contributor,
but a human author must read and understand the complete diff, perform the
relevant tests and take responsibility for the result. If hardware is
unavailable, disclose this and ask the maintainers how to proceed, as described
below.

A GitHub Action posts a reminder of these rules when a pull request is opened.
It does not verify human review or hardware tests and does not close pull
requests automatically.

## Keep pull requests focused

- Make each pull request address one coherent change. Keep unrelated fixes,
  formatting, refactors and features in separate pull requests.
- Prefer small, reviewable steps over a single large change. Split independent
  work; when changes depend on each other, explain that dependency and link the
  related pull requests.
- Include only the changes needed for the stated goal. Avoid drive-by edits
  that make it harder to understand or review the core change.
- Draft pull requests are welcome for work in progress or early design
  feedback. Clearly say what feedback or decision you are looking for.

## Write a useful pull request description

Write a concise description that lets someone understand and verify the change
without having to infer its purpose from the diff. Include:

- **Why:** the problem, use case or motivation.
- **What:** the behavior or API that changed, and any compatibility impact.
- **Validation:** the commands and tests run, their results, and any relevant
  hardware checks.
- **Author review:** confirm that you have read and understand the complete
  diff, including any AI-generated changes.
- **Limitations:** what could not be tested, what remains incomplete, or any
  known risk.
- **AI assistance:** if used to create or revise any part of the contribution,
  state what it was used for as described above.

Do not claim a test or hardware validation that was not performed. Keep the
description accurate as the pull request changes.

## Tests and hardware validation

- Run the most relevant tests and checks for the crate or example you changed.
  This repository contains separate crates rather than one root Cargo
  workspace; use the appropriate crate manifest, target and feature flags.
- For embedded code, build or check for the target architecture and feature
  combination affected by the change, in addition to any applicable host
  tests.
- Changes to hardware drivers, interrupts, timing, pin configuration or
  peripheral behavior must be tested on the relevant physical hardware before
  the pull request is considered ready to merge. Report the
  exact board or chip, relevant wiring/peripherals, test procedure or command,
  and observed result.
- If the required hardware is unavailable, state that explicitly in the pull
  request and describe what you did verify. Keep the hardware behavior marked
  as unvalidated and ask maintainers how to proceed; do not present a build or
  simulation as a hardware test.
- Documentation-only changes do not need code tests. Check that the links and
  commands you changed are valid.
- Wait for the pull request's CI checks and address failures. Mention any
  checks that could not be run locally.

## Formatting

Rust formatting uses nightly-only features configured in [`rustfmt.toml`](./rustfmt.toml).
Use nightly `rustfmt` for changed Rust files and inspect the resulting diff
before submitting it.
