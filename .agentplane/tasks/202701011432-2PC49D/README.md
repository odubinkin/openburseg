---
id: "202701011432-2PC49D"
title: "Raise shared structure capacity to 1024 and widen building counts"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 17
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2027-01-01T14:33:00.564Z"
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
    body: "Start: Implement approved shared capacity, counter and compatibility changes with tests."
  -
    author: "CODER"
    body: "Blocked: Existing scenario roster fixture generates too few sites to cover the new boundary. Expand it within the approved test plan."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: Command: cargo test --offline --lib large_bases. Result: fail. Evidence: E0502. Scope: release the test host asset borrow before building projections."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: Command: cargo test --offline --lib. Result: fail. Evidence: network::qualification::parity matched both simulations but differed from the rules 13 digest after the rules 14 bump. Scope: refresh the versioned wire trace and rerun."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: Command: ap commit with world scope. Result: fail. Evidence: commit-msg requires code scope for this task. Scope: retry with code scope."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2027-01-01T14:33:00.945Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved shared capacity, counter and compatibility changes with tests."
  -
    type: "status"
    at: "2027-01-01T14:35:37.048Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Existing scenario roster fixture generates too few sites to cover the new boundary. Expand it within the approved test plan."
  -
    type: "status"
    at: "2027-01-01T14:35:49.888Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2027-01-01T14:36:41.406Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Command: cargo test --offline --lib large_bases. Result: fail. Evidence: E0502. Scope: release the test host asset borrow before building projections."
  -
    type: "status"
    at: "2027-01-01T14:36:41.971Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2027-01-01T14:39:24.377Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Command: cargo test --offline --lib. Result: fail. Evidence: network::qualification::parity matched both simulations but differed from the rules 13 digest after the rules 14 bump. Scope: refresh the versioned wire trace and rerun."
  -
    type: "status"
    at: "2027-01-01T14:39:25.630Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2027-01-01T14:41:10.153Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Command: ap commit with world scope. Result: fail. Evidence: commit-msg requires code scope for this task. Scope: retry with code scope."
  -
    type: "status"
    at: "2027-01-01T14:41:10.962Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
doc_version: 3
doc_updated_at: "2027-01-01T14:41:10.962Z"
doc_updated_by: "CODER"
description: "Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries."
sections:
  Summary: |-
    Raise shared structure capacity to 1024 and widen building counts

    Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries.
  Scope: |-
    - In scope: Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries.
    - Out of scope: unrelated refactors not required for "Raise shared structure capacity to 1024 and widen building counts".
  Plan: "Widen counts, preserve legacy slots and saves, expand the shared pool and validate campaign and network boundaries."
  Verify Steps: "Run cargo test --offline --lib for shared world capacity, network and save regressions. Run git diff --check for whitespace."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo test --offline --lib. Result: fail. Evidence: scenario_roster_skips_structures_beyond_the_general_admission_limit only generated 121 sites. Scope: update test map to exercise the approved 1024 boundary.
    Command: cargo test --offline --lib large_bases. Result: fail. Evidence: E0502. Scope: release the test host asset borrow before building projections.
    Command: cargo test --offline --lib. Result: fail. Evidence: network::qualification::parity matched both simulations but differed from the rules 13 digest after the rules 14 bump. Scope: refresh the versioned wire trace and rerun.
    Command: ap commit with world scope. Result: fail. Evidence: commit-msg requires code scope for this task. Scope: retry with code scope.
id_source: "generated"
---
## Summary

Raise shared structure capacity to 1024 and widen building counts

Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries.

## Scope

- In scope: Support 1024 ordinary structures in campaign and multiplayer, preserve special structures and legacy saves, test boundaries.
- Out of scope: unrelated refactors not required for "Raise shared structure capacity to 1024 and widen building counts".

## Plan

Widen counts, preserve legacy slots and saves, expand the shared pool and validate campaign and network boundaries.

## Verify Steps

Run cargo test --offline --lib for shared world capacity, network and save regressions. Run git diff --check for whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --offline --lib. Result: fail. Evidence: scenario_roster_skips_structures_beyond_the_general_admission_limit only generated 121 sites. Scope: update test map to exercise the approved 1024 boundary.
Command: cargo test --offline --lib large_bases. Result: fail. Evidence: E0502. Scope: release the test host asset borrow before building projections.
Command: cargo test --offline --lib. Result: fail. Evidence: network::qualification::parity matched both simulations but differed from the rules 13 digest after the rules 14 bump. Scope: refresh the versioned wire trace and rerun.
Command: ap commit with world scope. Result: fail. Evidence: commit-msg requires code scope for this task. Scope: retry with code scope.
