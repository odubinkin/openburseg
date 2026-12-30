---
id: "202612230923-QXEGX6"
title: "Share campaign battlefield UI and controls with multiplayer"
result_summary: "verified-202612230923-QXEGX6"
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
  updated_at: "2026-12-23T09:23:56.886Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T09:37:36.668Z"
  updated_by: "CODER"
  note: "verified-202612230923-QXEGX6"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T09:37:28.402Z"
  updated_by: "EVALUATOR"
  note: "Campaign presentation and gesture handling consume filtered seats on both paths."
  evaluated_sha: "d1264020e6c0e945f37fa89a22d7d125f47f2863"
  blueprint_digest: "9ef2a319696ca77405f8cc619aba799d2fbc30216e336ebf4d93529bb67a871f"
  evidence_refs:
    - ".agentplane/tasks/202612230923-QXEGX6/README.md"
    - ".agentplane/tasks/202612230923-QXEGX6/quality/20261223-093728402-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230923-QXEGX6/quality/20261223-093728402-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230923-QXEGX6/quality/20261223-093728402-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230923-QXEGX6/blueprint/resolved-snapshot.json"
    - "src/world/network_tests.rs"
    - "src/bin/host/seat.rs"
    - "d1264020e6c0"
  findings:
    - "Roster changes retain selection only for surviving handles. Production choices leave simulation mutations to the authority."
commit:
  hash: "d1264020e6c0e945f37fa89a22d7d125f47f2863"
  message: "🎮 QXEGX6 code: share campaign rendering and input with multiplayer seats"
comments:
  -
    author: "CODER"
    body: "Start: Share the live campaign rendering and input paths with filtered multiplayer seats and verify offline."
  -
    author: "CODER"
    body: "Verified: verified-202612230923-QXEGX6. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T09:24:02.948Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Share the live campaign rendering and input paths with filtered multiplayer seats and verify offline."
  -
    type: "verify"
    at: "2026-12-23T09:37:28.106Z"
    author: "CODER"
    state: "ok"
    note: "Offline workspace and graphical tests passed (844 passed, 109 ignored). Native and wasm graphical checks, formatting, and whitespace checks passed. Reviewed host and guest dispatch. Manual multiplayer graphics not exercised."
  -
    type: "verify"
    at: "2026-12-23T09:37:36.668Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612230923-QXEGX6"
  -
    type: "status"
    at: "2026-12-23T09:37:36.760Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612230923-QXEGX6. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T09:37:36.761Z"
doc_updated_by: "CODER"
description: "Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions."
sections:
  Summary: |-
    Share campaign battlefield UI and controls with multiplayer

    Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions.
  Scope: |-
    - In scope: Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions.
    - Out of scope: unrelated refactors not required for "Share campaign battlefield UI and controls with multiplayer".
  Plan: "Adapt filtered seat data for campaign rendering and input, route commands via semantic orders, remove duplicate live field UI and verify offline."
  Verify Steps: |-
    1. Run cargo test --offline --lib --bins and check network projection, order mapping and campaign UI regressions.
    2. Run cargo fmt --check and git diff --check for touched Rust sources.
    3. Inspect host and guest call paths for shared controls, filtered visibility and session actions.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T09:37:28.106Z — VERIFY — ok

    By: CODER

    Note: Offline workspace and graphical tests passed (844 passed, 109 ignored). Native and wasm graphical checks, formatting, and whitespace checks passed. Reviewed host and guest dispatch. Manual multiplayer graphics not exercised.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:37:27.842Z, excerpt_hash=sha256:c57bd3537a6b53a03d22f01bda50f83e28683fca25f55f61c9673584c94df7fe

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230923-QXEGX6/blueprint/resolved-snapshot.json
    - old_digest: 9ef2a319696ca77405f8cc619aba799d2fbc30216e336ebf4d93529bb67a871f
    - current_digest: 9ef2a319696ca77405f8cc619aba799d2fbc30216e336ebf4d93529bb67a871f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230923-QXEGX6

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230923-QXEGX6
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T09:37:36.668Z — VERIFY — ok

    By: CODER

    Note: verified-202612230923-QXEGX6
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:37:28.158Z, excerpt_hash=sha256:c57bd3537a6b53a03d22f01bda50f83e28683fca25f55f61c9673584c94df7fe

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230923-QXEGX6/blueprint/resolved-snapshot.json
    - old_digest: 9ef2a319696ca77405f8cc619aba799d2fbc30216e336ebf4d93529bb67a871f
    - current_digest: 9ef2a319696ca77405f8cc619aba799d2fbc30216e336ebf4d93529bb67a871f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230923-QXEGX6

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230923-QXEGX6 --result verified-202612230923-QXEGX6 --commit 4a6560fee94e66396b843308ffa8df587f500403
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
    Evidence: 776 passed, 46 ignored. Host and replica campaign rasters match over ten ticks. Tests cover hidden actors, compacted groups and yard panel submission.
    Scope: replica projection, campaign UI, network commands and workspace regressions.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 68 passed, 63 ignored by the existing suite.
    Scope: host navigation, rendering and control regression coverage.

    Command: cargo check --offline --features graphical --bin openburseg && cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: both builds succeeded. Existing relay deprecation warning remains.
    Scope: desktop and WebAssembly gameplay paths. Reviewed guest and authority dispatch, filtered data and session overlays. No manual two-client graphical session. Local UI uses a display-only World rebuilt on roster changes, with no gameplay scheduler. Campaign and network order execution remain separate.

    Command: cargo fmt --check && git diff --check
    Result: pass
    Evidence: no formatting or whitespace errors.
    Scope: changed Rust code.
id_source: "generated"
---
## Summary

Share campaign battlefield UI and controls with multiplayer

Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions.

## Scope

- In scope: Render filtered seats through campaign presentation, share input and dispatch semantic network orders while retaining session actions.
- Out of scope: unrelated refactors not required for "Share campaign battlefield UI and controls with multiplayer".

## Plan

Adapt filtered seat data for campaign rendering and input, route commands via semantic orders, remove duplicate live field UI and verify offline.

## Verify Steps

1. Run cargo test --offline --lib --bins and check network projection, order mapping and campaign UI regressions.
2. Run cargo fmt --check and git diff --check for touched Rust sources.
3. Inspect host and guest call paths for shared controls, filtered visibility and session actions.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T09:37:28.106Z — VERIFY — ok

By: CODER

Note: Offline workspace and graphical tests passed (844 passed, 109 ignored). Native and wasm graphical checks, formatting, and whitespace checks passed. Reviewed host and guest dispatch. Manual multiplayer graphics not exercised.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:37:27.842Z, excerpt_hash=sha256:c57bd3537a6b53a03d22f01bda50f83e28683fca25f55f61c9673584c94df7fe

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230923-QXEGX6/blueprint/resolved-snapshot.json
- old_digest: 9ef2a319696ca77405f8cc619aba799d2fbc30216e336ebf4d93529bb67a871f
- current_digest: 9ef2a319696ca77405f8cc619aba799d2fbc30216e336ebf4d93529bb67a871f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230923-QXEGX6

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230923-QXEGX6
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T09:37:36.668Z — VERIFY — ok

By: CODER

Note: verified-202612230923-QXEGX6
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T09:37:28.158Z, excerpt_hash=sha256:c57bd3537a6b53a03d22f01bda50f83e28683fca25f55f61c9673584c94df7fe

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230923-QXEGX6/blueprint/resolved-snapshot.json
- old_digest: 9ef2a319696ca77405f8cc619aba799d2fbc30216e336ebf4d93529bb67a871f
- current_digest: 9ef2a319696ca77405f8cc619aba799d2fbc30216e336ebf4d93529bb67a871f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230923-QXEGX6

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230923-QXEGX6 --result verified-202612230923-QXEGX6 --commit 4a6560fee94e66396b843308ffa8df587f500403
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
Evidence: 776 passed, 46 ignored. Host and replica campaign rasters match over ten ticks. Tests cover hidden actors, compacted groups and yard panel submission.
Scope: replica projection, campaign UI, network commands and workspace regressions.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 68 passed, 63 ignored by the existing suite.
Scope: host navigation, rendering and control regression coverage.

Command: cargo check --offline --features graphical --bin openburseg && cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: both builds succeeded. Existing relay deprecation warning remains.
Scope: desktop and WebAssembly gameplay paths. Reviewed guest and authority dispatch, filtered data and session overlays. No manual two-client graphical session. Local UI uses a display-only World rebuilt on roster changes, with no gameplay scheduler. Campaign and network order execution remain separate.

Command: cargo fmt --check && git diff --check
Result: pass
Evidence: no formatting or whitespace errors.
Scope: changed Rust code.
