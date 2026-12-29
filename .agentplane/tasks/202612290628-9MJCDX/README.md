---
id: "202612290628-9MJCDX"
title: "Unify battlefield rules with pinned campaign parity in eight stages"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T06:37:11.840Z"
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
  -
    author: "CODER"
    body: "Blocked: The mandatory workspace test fails on 406 pre-existing source-check violations in 39 files, independently reproduced on 0fa5868. Awaiting scope decision."
  -
    author: "CODER"
    body: "Start: Repair the approved source-check baseline before paired migration."
events:
  -
    type: "status"
    at: "2026-12-29T06:28:18.669Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Establish paired baseline before changing battlefield rules."
  -
    type: "status"
    at: "2026-12-29T06:35:45.471Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The mandatory workspace test fails on 406 pre-existing source-check violations in 39 files, independently reproduced on 0fa5868. Awaiting scope decision."
  -
    type: "status"
    at: "2026-12-29T06:37:12.251Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Repair the approved source-check baseline before paired migration."
doc_version: 3
doc_updated_at: "2026-12-29T06:37:12.251Z"
doc_updated_by: "CODER"
description: "Execute docs/specs/refactoring-06.md changes 01 through 08 sequentially on network with independent commits and main comparisons."
sections:
  Summary: |-
    Unify battlefield rules with pinned campaign parity in eight stages

    Execute docs/specs/refactoring-06.md changes 01 through 08 sequentially on network with independent commits and main comparisons.
  Scope: "Campaign and network adapters, simulation rules, protocol, test harnesses and parity report per refactoring-06. Preserve menu and campaign formats."
  Plan: "Before 01, fix all 406 baseline source-check violations in a separate non-behavioral commit as explicitly approved. Then execute 01 paired baseline and S1-S4, 02 S2 fix and A, 03 repair/orders, 04 wire, 05 production/selection/targets, 06 checkout, 07 palace/policies separately, 08 full comparison and caller table. Verify every slice."
  Verify Steps: "After each slice compare to 624b6e8 per A, run paired cases per B, python3 -B tools/provenance.py public, cargo test --locked -p openburseg --lib scheduler::replay_tests, cargo test --locked -p openburseg --lib world::network_tests, cargo test --locked --workspace. Require nonempty filters and all exit gates in docs/specs/refactoring-06.md."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "Command: cargo test --locked --workspace. Result: fail. Evidence: openburseg-source-check reported 431 issues on the first run. After correcting observer documentation, cargo test --locked -p openburseg-source-check checks_the_real_inventory_and_reports_failed_git_queries reports exactly the same 406 diagnostics as an isolated git archive of 0fa5868 with a fresh local index. Scope: 400 missing Rustdoc entries and six oversized files across 39 pre-existing paths. Fixing these requires scope approval. Command: python3 -B tools/provenance.py public. Result: pass. Evidence: authored Join literal accepted. Scope: public source inventory. Command: cargo test --locked -p openburseg --lib scheduler::replay_tests. Result: pass. Evidence: 8 passed. Scope: synthetic campaign replay. Command: cargo test --locked -p openburseg --lib world::network_tests. Result: pass. Evidence: 55 passed, 3 ignored. Scope: default network tests."
id_source: "generated"
---
## Summary

Unify battlefield rules with pinned campaign parity in eight stages

Execute docs/specs/refactoring-06.md changes 01 through 08 sequentially on network with independent commits and main comparisons.

## Scope

Campaign and network adapters, simulation rules, protocol, test harnesses and parity report per refactoring-06. Preserve menu and campaign formats.

## Plan

Before 01, fix all 406 baseline source-check violations in a separate non-behavioral commit as explicitly approved. Then execute 01 paired baseline and S1-S4, 02 S2 fix and A, 03 repair/orders, 04 wire, 05 production/selection/targets, 06 checkout, 07 palace/policies separately, 08 full comparison and caller table. Verify every slice.

## Verify Steps

After each slice compare to 624b6e8 per A, run paired cases per B, python3 -B tools/provenance.py public, cargo test --locked -p openburseg --lib scheduler::replay_tests, cargo test --locked -p openburseg --lib world::network_tests, cargo test --locked --workspace. Require nonempty filters and all exit gates in docs/specs/refactoring-06.md.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --locked --workspace. Result: fail. Evidence: openburseg-source-check reported 431 issues on the first run. After correcting observer documentation, cargo test --locked -p openburseg-source-check checks_the_real_inventory_and_reports_failed_git_queries reports exactly the same 406 diagnostics as an isolated git archive of 0fa5868 with a fresh local index. Scope: 400 missing Rustdoc entries and six oversized files across 39 pre-existing paths. Fixing these requires scope approval. Command: python3 -B tools/provenance.py public. Result: pass. Evidence: authored Join literal accepted. Scope: public source inventory. Command: cargo test --locked -p openburseg --lib scheduler::replay_tests. Result: pass. Evidence: 8 passed. Scope: synthetic campaign replay. Command: cargo test --locked -p openburseg --lib world::network_tests. Result: pass. Evidence: 55 passed, 3 ignored. Scope: default network tests.
