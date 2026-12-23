---
id: "202612230945-17HGF1"
title: "Restore multiplayer animations and placement feedback"
result_summary: "Restore multiplayer animation and placement feedback on owned concrete"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T09:45:48.463Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T09:51:53.255Z"
  updated_by: "CODER"
  note: "Restore multiplayer animation and placement feedback on owned concrete"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T09:51:44.715Z"
  updated_by: "EVALUATOR"
  note: "Filtered observations preserve sprite and foundation inputs. The seat display follows host timing without stepping gameplay."
  evaluated_sha: "538f5be8d4ce711fafb550b93f88c9b19c77a9a9"
  blueprint_digest: "387bdf6936efa488aa30ed1abd33e48f6525aff2dd02362ec91e5d81330ddc99"
  evidence_refs:
    - ".agentplane/tasks/202612230945-17HGF1/README.md"
    - ".agentplane/tasks/202612230945-17HGF1/quality/20261223-095144715-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230945-17HGF1/quality/20261223-095144715-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230945-17HGF1/quality/20261223-095144715-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230945-17HGF1/blueprint/resolved-snapshot.json"
    - "src/world/network_tests.rs"
    - "src/world/control/seat.rs"
  findings:
    - "Verified changing foundation ownership through stream deltas and actual cursor selection. Compared terrain animation with 95 ticks of the authority."
commit:
  hash: "538f5be8d4ce711fafb550b93f88c9b19c77a9a9"
  message: "🎮 17HGF1 code: restore multiplayer sprite animation and owned foundation feedback"
comments:
  -
    author: "CODER"
    body: "Start: Restore campaign animation and placement semantics on filtered multiplayer seats with focused regression coverage."
  -
    author: "CODER"
    body: "Verified: Restore multiplayer animation and placement feedback on owned concrete. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T09:45:48.859Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Restore campaign animation and placement semantics on filtered multiplayer seats with focused regression coverage."
  -
    type: "verify"
    at: "2026-12-23T09:51:44.396Z"
    author: "CODER"
    state: "ok"
    note: "847 passed, 109 ignored across offline workspace and graphical suites. Desktop and wasm checks passed. Host and guest terrain phases, sprite transitions, foundation ownership and cursor selectors verified."
  -
    type: "verify"
    at: "2026-12-23T09:51:53.255Z"
    author: "CODER"
    state: "ok"
    note: "Restore multiplayer animation and placement feedback on owned concrete"
  -
    type: "status"
    at: "2026-12-23T09:51:53.350Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Restore multiplayer animation and placement feedback on owned concrete. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T09:51:53.351Z"
doc_updated_by: "CODER"
description: "Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state."
sections:
  Summary: |-
    Restore multiplayer animations and placement feedback

    Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state.
  Scope: |-
    - In scope: Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state.
    - Out of scope: unrelated refactors not required for "Restore multiplayer animations and placement feedback".
  Plan: "Project observed terrain ownership. Restore unit descriptors and campaign visual clocks for live seats and replay. Compare host placement to replica feedback and test animation changes offline."
  Verify Steps: |-
    1. Run cargo test --offline --lib --bins for network wire round trips, visual timing, unit sprite updates and authoritative placement comparisons.
    2. Run cargo check --offline --features graphical --bin openburseg for desktop and with --target wasm32-unknown-unknown for browser compatibility.
    3. Run cargo fmt --check and git diff --check.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T09:51:44.396Z — VERIFY — ok

    By: CODER

    Note: 847 passed, 109 ignored across offline workspace and graphical suites. Desktop and wasm checks passed. Host and guest terrain phases, sprite transitions, foundation ownership and cursor selectors verified.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:51:44.101Z, excerpt_hash=sha256:0f4b7818bdaab4b32142a79662e67dc6feba420f0b076b76111e18aa60053663

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230945-17HGF1/blueprint/resolved-snapshot.json
    - old_digest: 387bdf6936efa488aa30ed1abd33e48f6525aff2dd02362ec91e5d81330ddc99
    - current_digest: 387bdf6936efa488aa30ed1abd33e48f6525aff2dd02362ec91e5d81330ddc99
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230945-17HGF1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230945-17HGF1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T09:51:53.255Z — VERIFY — ok

    By: CODER

    Note: Restore multiplayer animation and placement feedback on owned concrete
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:51:44.447Z, excerpt_hash=sha256:0f4b7818bdaab4b32142a79662e67dc6feba420f0b076b76111e18aa60053663

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230945-17HGF1/blueprint/resolved-snapshot.json
    - old_digest: 387bdf6936efa488aa30ed1abd33e48f6525aff2dd02362ec91e5d81330ddc99
    - current_digest: 387bdf6936efa488aa30ed1abd33e48f6525aff2dd02362ec91e5d81330ddc99
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230945-17HGF1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230945-17HGF1 --result verified-202612230945-17HGF1 --commit 50cf3f06c0a4e954904c6e4f7d7a7aad712e4364
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo test --offline --lib --bins
    Result: pass
    Evidence: 779 passed, 46 ignored. Compared 95 live host ticks to replica terrain phases. Verified tank body, turret and firing state, flag restoration, repeated draws, seeks and actual placement cursor changes under ownership-only deltas.
    Scope: authority, snapshot and event stream, campaign rendering and placement. Initial synthetic fixture required the concrete class and a fully observed footprint. A footprint crossing the fog boundary may still differ from authority because unobserved terrain stays private.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 68 passed, 63 ignored.
    Scope: graphical host regressions. No manual two-client session.

    Command: cargo check --offline --features graphical --bin openburseg && cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: both targets compiled. Existing relay provider warning remains.
    Scope: desktop and WebAssembly. Schema 2 requires matching peers and rejects schema 1 recordings.

    Command: cargo fmt --check && git diff --check
    Result: pass
    Evidence: no errors.
    Scope: Rust formatting and patch whitespace.
id_source: "generated"
---
## Summary

Restore multiplayer animations and placement feedback

Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state.

## Scope

- In scope: Refresh campaign sprites and display clocks from seat updates, replicate observed terrain ownership and test placement against authoritative state.
- Out of scope: unrelated refactors not required for "Restore multiplayer animations and placement feedback".

## Plan

Project observed terrain ownership. Restore unit descriptors and campaign visual clocks for live seats and replay. Compare host placement to replica feedback and test animation changes offline.

## Verify Steps

1. Run cargo test --offline --lib --bins for network wire round trips, visual timing, unit sprite updates and authoritative placement comparisons.
2. Run cargo check --offline --features graphical --bin openburseg for desktop and with --target wasm32-unknown-unknown for browser compatibility.
3. Run cargo fmt --check and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T09:51:44.396Z — VERIFY — ok

By: CODER

Note: 847 passed, 109 ignored across offline workspace and graphical suites. Desktop and wasm checks passed. Host and guest terrain phases, sprite transitions, foundation ownership and cursor selectors verified.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:51:44.101Z, excerpt_hash=sha256:0f4b7818bdaab4b32142a79662e67dc6feba420f0b076b76111e18aa60053663

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230945-17HGF1/blueprint/resolved-snapshot.json
- old_digest: 387bdf6936efa488aa30ed1abd33e48f6525aff2dd02362ec91e5d81330ddc99
- current_digest: 387bdf6936efa488aa30ed1abd33e48f6525aff2dd02362ec91e5d81330ddc99
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230945-17HGF1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230945-17HGF1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T09:51:53.255Z — VERIFY — ok

By: CODER

Note: Restore multiplayer animation and placement feedback on owned concrete
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:51:44.447Z, excerpt_hash=sha256:0f4b7818bdaab4b32142a79662e67dc6feba420f0b076b76111e18aa60053663

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230945-17HGF1/blueprint/resolved-snapshot.json
- old_digest: 387bdf6936efa488aa30ed1abd33e48f6525aff2dd02362ec91e5d81330ddc99
- current_digest: 387bdf6936efa488aa30ed1abd33e48f6525aff2dd02362ec91e5d81330ddc99
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230945-17HGF1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230945-17HGF1 --result verified-202612230945-17HGF1 --commit 50cf3f06c0a4e954904c6e4f7d7a7aad712e4364
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --offline --lib --bins
Result: pass
Evidence: 779 passed, 46 ignored. Compared 95 live host ticks to replica terrain phases. Verified tank body, turret and firing state, flag restoration, repeated draws, seeks and actual placement cursor changes under ownership-only deltas.
Scope: authority, snapshot and event stream, campaign rendering and placement. Initial synthetic fixture required the concrete class and a fully observed footprint. A footprint crossing the fog boundary may still differ from authority because unobserved terrain stays private.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 68 passed, 63 ignored.
Scope: graphical host regressions. No manual two-client session.

Command: cargo check --offline --features graphical --bin openburseg && cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: both targets compiled. Existing relay provider warning remains.
Scope: desktop and WebAssembly. Schema 2 requires matching peers and rejects schema 1 recordings.

Command: cargo fmt --check && git diff --check
Result: pass
Evidence: no errors.
Scope: Rust formatting and patch whitespace.
