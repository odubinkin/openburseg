---
id: "202612171347-V0D340"
title: "Restore primary click actions in Modern mouse controls"
status: "DOING"
priority: "high"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
  - "cargo test --offline --locked --all-features --bin openburseg host::tests::pointer"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T13:47:52.427Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "pending"
  updated_at: null
  updated_by: null
  note: null
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-17T13:47:58.873Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2026-12-17T13:47:58.873Z"
doc_updated_by: "CODER"
description: "Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness."
sections:
  Summary: |-
    Restore primary click actions in Modern mouse controls

    Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness.
  Scope: |-
    - In scope: Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness.
    - Out of scope: unrelated refactors not required for "Restore primary click actions in Modern mouse controls".
  Plan: "Use the primary click for selection and contextual orders in Modern controls and the secondary press for cancellation. Keep frame-latched gestures, the handedness preference, the drag box, and Classic input. Update the focused host tests and note the policy in the existing controls guide."
  Verify Steps: |-
    1. Run `cargo test --offline --locked --all-features --bin openburseg host::tests::pointer`. Check physical button mapping in both handedness modes, contextual orders, cancellation, selection and drag behavior, and displayed projection targeting.
    2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero source layout and Rustdoc violations.
    3. Run `git diff --check`. Expect no whitespace errors. The dependent version and integration task reruns public CI including the browser smoke checks.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: ""
id_source: "generated"
---
## Summary

Restore primary click actions in Modern mouse controls

Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness.

## Scope

- In scope: Route Modern mouse selection and contextual orders through the primary button and cancellation through the secondary button, retaining drag selection and handedness.
- Out of scope: unrelated refactors not required for "Restore primary click actions in Modern mouse controls".

## Plan

Use the primary click for selection and contextual orders in Modern controls and the secondary press for cancellation. Keep frame-latched gestures, the handedness preference, the drag box, and Classic input. Update the focused host tests and note the policy in the existing controls guide.

## Verify Steps

1. Run `cargo test --offline --locked --all-features --bin openburseg host::tests::pointer`. Check physical button mapping in both handedness modes, contextual orders, cancellation, selection and drag behavior, and displayed projection targeting.
2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero source layout and Rustdoc violations.
3. Run `git diff --check`. Expect no whitespace errors. The dependent version and integration task reruns public CI including the browser smoke checks.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
