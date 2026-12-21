---
id: "202612211208-0K4MPZ"
title: "Implement network skirmishes and cross-platform replication"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-21T12:08:31.646Z"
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
    body: "Start: Implement the approved seven network milestones in order, using synthetic test data and preserving campaign behavior."
events:
  -
    type: "status"
    at: "2026-12-21T12:08:33.950Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved seven network milestones in order, using synthetic test data and preserving campaign behavior."
doc_version: 3
doc_updated_at: "2026-12-21T12:08:33.950Z"
doc_updated_by: "CODER"
description: "Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests."
sections:
  Summary: |-
    Implement network skirmishes and cross-platform replication

    Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests.
  Scope: |-
    - In scope: Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests.
    - Out of scope: unrelated refactors not required for "Implement network skirmishes and cross-platform replication".
  Plan: "Build seat projections and replicas, independent host skirmishes, command and event processing, snapshot recovery, LAN rooms and bot, standalone relay and browser guest. Integrate presentation, replay, tests, performance measurements and documentation per docs/specs/network.md. Use authored synthetic fixtures only."
  Verify Steps: |-
    1. Run cargo test --locked -p openburseg --lib scheduler::replay_tests and cargo test --locked -p openburseg --lib world::scripts with unchanged campaign baselines.
    2. Run cargo test --locked -p openburseg --lib including synthetic network tests and verify the section 8 matrix, native and WASM builds, LAN and relay isolation, recovery, replay and performance against docs/specs/network.md.
    3. Inspect git status and diffs for private resources and unintentional changes.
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

Implement network skirmishes and cross-platform replication

Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests.

## Scope

- In scope: Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests.
- Out of scope: unrelated refactors not required for "Implement network skirmishes and cross-platform replication".

## Plan

Build seat projections and replicas, independent host skirmishes, command and event processing, snapshot recovery, LAN rooms and bot, standalone relay and browser guest. Integrate presentation, replay, tests, performance measurements and documentation per docs/specs/network.md. Use authored synthetic fixtures only.

## Verify Steps

1. Run cargo test --locked -p openburseg --lib scheduler::replay_tests and cargo test --locked -p openburseg --lib world::scripts with unchanged campaign baselines.
2. Run cargo test --locked -p openburseg --lib including synthetic network tests and verify the section 8 matrix, native and WASM builds, LAN and relay isolation, recovery, replay and performance against docs/specs/network.md.
3. Inspect git status and diffs for private resources and unintentional changes.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
