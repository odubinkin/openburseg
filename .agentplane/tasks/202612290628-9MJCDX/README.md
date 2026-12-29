---
id: "202612290628-9MJCDX"
title: "Unify battlefield rules with pinned campaign parity in eight stages"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T06:28:18.024Z"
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
    body: "Start: Establish paired baseline before changing battlefield rules."
events:
  -
    type: "status"
    at: "2026-12-29T06:28:18.669Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Establish paired baseline before changing battlefield rules."
doc_version: 3
doc_updated_at: "2026-12-29T06:28:18.669Z"
doc_updated_by: "CODER"
description: "Execute docs/specs/refactoring-06.md changes 01 through 08 sequentially on network with independent commits and main comparisons."
sections:
  Summary: |-
    Unify battlefield rules with pinned campaign parity in eight stages

    Execute docs/specs/refactoring-06.md changes 01 through 08 sequentially on network with independent commits and main comparisons.
  Scope: "Campaign and network adapters, simulation rules, protocol, test harnesses and parity report per refactoring-06. Preserve menu and campaign formats."
  Plan: "01 paired baseline and S1-S4. 02 fix S2 and gate A. 03 repair and orders. 04 wire. 05 production, selection and targets. 06 checkout. 07 palace and policies separately. 08 full comparison and caller table. Commit and check each slice."
  Verify Steps: "After each slice compare to 624b6e8 per A, run paired cases per B, python3 -B tools/provenance.py public, cargo test --locked -p openburseg --lib scheduler::replay_tests, cargo test --locked -p openburseg --lib world::network_tests, cargo test --locked --workspace. Require nonempty filters and all exit gates in docs/specs/refactoring-06.md."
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

Unify battlefield rules with pinned campaign parity in eight stages

Execute docs/specs/refactoring-06.md changes 01 through 08 sequentially on network with independent commits and main comparisons.

## Scope

Campaign and network adapters, simulation rules, protocol, test harnesses and parity report per refactoring-06. Preserve menu and campaign formats.

## Plan

01 paired baseline and S1-S4. 02 fix S2 and gate A. 03 repair and orders. 04 wire. 05 production, selection and targets. 06 checkout. 07 palace and policies separately. 08 full comparison and caller table. Commit and check each slice.

## Verify Steps

After each slice compare to 624b6e8 per A, run paired cases per B, python3 -B tools/provenance.py public, cargo test --locked -p openburseg --lib scheduler::replay_tests, cargo test --locked -p openburseg --lib world::network_tests, cargo test --locked --workspace. Require nonempty filters and all exit gates in docs/specs/refactoring-06.md.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
