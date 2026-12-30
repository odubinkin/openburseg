---
id: "202612300654-1JVA87"
title: "Verify Software and Hardware Classic pixel parity across scenarios"
result_summary: "verified-202612300654-1JVA87"
status: "DONE"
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
  updated_at: "2026-12-30T06:54:56.931Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T07:05:58.841Z"
  updated_by: "CODER"
  note: "verified-202612300654-1JVA87"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T07:05:50.128Z"
  updated_by: "EVALUATOR"
  note: "Exact comparisons cover all local missions, transitions, authored interactions and both menu layouts."
  evaluated_sha: "63c0ac65cf1f9d5c3334188e8230cb0c084948af"
  blueprint_digest: "15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b"
  evidence_refs:
    - ".agentplane/tasks/202612300654-1JVA87/README.md"
    - ".agentplane/tasks/202612300654-1JVA87/quality/20261230-070550128-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300654-1JVA87/quality/20261230-070550128-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300654-1JVA87/quality/20261230-070550128-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300654-1JVA87/blueprint/resolved-snapshot.json"
    - "examples/render_audit/classic.rs"
    - "target/classic-final.log"
  findings:
    - "Identical inputs match. Only the approved capability-dependent Graphics rows differ."
commit:
  hash: "63c0ac65cf1f9d5c3334188e8230cb0c084948af"
  message: "🔍 1JVA87 code: verify Classic parity across campaigns and local screens"
comments:
  -
    author: "CODER"
    body: "Start: Compare the current desktop Classic path against Software on all local missions and audited screen and interaction variants before removal."
  -
    author: "CODER"
    body: "Blocked: The local tutorial is longer than the provisional 30000 frame audit bound. No pixel mismatch. Keep renderer removal blocked until completion."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: Real Graphics menus differ by 3198 pixels despite exact same-input composition. The approved all-scenario gate prohibits removal until the user decides how to handle this menu."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612300654-1JVA87. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T06:54:57.631Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Compare the current desktop Classic path against Software on all local missions and audited screen and interaction variants before removal."
  -
    type: "status"
    at: "2026-12-30T06:59:13.734Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The local tutorial is longer than the provisional 30000 frame audit bound. No pixel mismatch. Keep renderer removal blocked until completion."
  -
    type: "status"
    at: "2026-12-30T06:59:20.045Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2026-12-30T07:01:46.863Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Real Graphics menus differ by 3198 pixels despite exact same-input composition. The approved all-scenario gate prohibits removal until the user decides how to handle this menu."
  -
    type: "status"
    at: "2026-12-30T07:05:08.501Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-30T07:05:36.020Z"
    author: "CODER"
    state: "ok"
    note: "Desktop audit complete. All identical inputs matched including both Graphics layouts. User approved the sole session-specific exception (3198 menu pixels). Rebuilt and reran --local-graphics and 10 example tests successfully. All 135 product panels and 27 missions passed."
  -
    type: "verify"
    at: "2026-12-30T07:05:42.974Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300654-1JVA87"
  -
    type: "verify"
    at: "2026-12-30T07:05:50.661Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300654-1JVA87"
  -
    type: "verify"
    at: "2026-12-30T07:05:58.841Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300654-1JVA87"
  -
    type: "status"
    at: "2026-12-30T07:05:58.958Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612300654-1JVA87. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T07:05:58.959Z"
doc_updated_by: "CODER"
description: "Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal."
sections:
  Summary: |-
    Verify Software and Hardware Classic pixel parity across scenarios

    Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.
  Scope: |-
    - In scope: Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.
    - Out of scope: unrelated refactors not required for "Verify Software and Hardware Classic pixel parity across scenarios".
  Plan: "Extend render audit and scenario fixtures for all 27 missions, group and placement, multiplayer and replay. Compare Software and Classic before filters, including fixed screens. Stop before removal on any mismatch or coverage gap."
  Verify Steps: "Run offline locked render_audit example tests and release desktop audit including --local-pack. Require exact RGBA for 27 missions, group, placement, seat, replay, screens and transitions. Report any first mismatch and block removal."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T07:05:36.020Z — VERIFY — ok

    By: CODER

    Note: Desktop audit complete. All identical inputs matched including both Graphics layouts. User approved the sole session-specific exception (3198 menu pixels). Rebuilt and reran --local-graphics and 10 example tests successfully. All 135 product panels and 27 missions passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:05:08.501Z, excerpt_hash=sha256:1c9c9c33f8ceaa5f73132272078a22ffdab8a7d5a130fda60d62a6dc38ea3a8f

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-1JVA87/blueprint/resolved-snapshot.json
    - old_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
    - current_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300654-1JVA87

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300654-1JVA87
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T07:05:42.974Z — VERIFY — ok

    By: CODER

    Note: verified-202612300654-1JVA87
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:05:36.081Z, excerpt_hash=sha256:1c9c9c33f8ceaa5f73132272078a22ffdab8a7d5a130fda60d62a6dc38ea3a8f

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-1JVA87/blueprint/resolved-snapshot.json
    - old_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
    - current_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300654-1JVA87

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300654-1JVA87 --result verified-202612300654-1JVA87 --commit 63c0ac65cf1f9d5c3334188e8230cb0c084948af
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T07:05:50.661Z — VERIFY — ok

    By: CODER

    Note: verified-202612300654-1JVA87
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:05:43.026Z, excerpt_hash=sha256:1c9c9c33f8ceaa5f73132272078a22ffdab8a7d5a130fda60d62a6dc38ea3a8f

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-1JVA87/blueprint/resolved-snapshot.json
    - old_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
    - current_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300654-1JVA87

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300654-1JVA87 --result verified-202612300654-1JVA87 --commit 63c0ac65cf1f9d5c3334188e8230cb0c084948af
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T07:05:58.841Z — VERIFY — ok

    By: CODER

    Note: verified-202612300654-1JVA87
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:05:50.715Z, excerpt_hash=sha256:1c9c9c33f8ceaa5f73132272078a22ffdab8a7d5a130fda60d62a6dc38ea3a8f

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-1JVA87/blueprint/resolved-snapshot.json
    - old_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
    - current_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300654-1JVA87

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300654-1JVA87 --result verified-202612300654-1JVA87 --commit faf9b298cc5b1c2bda6d6734fc915f14bfc834bb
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
    Command: target/cargo/release/examples/render_audit --local-graphics
    Result: fail
    Evidence: First session difference at (32,56), 3198 pixels. Both identical-input menu comparisons passed. Software exposes RECOVERY (4 rows), Hardware Classic exposes CLASSIC (7 rows) in src/pause/options.rs and src/pause/graphics.rs.
    Scope: Graphics settings menu, actual session capabilities. Do not remove Software without resolving the acceptance decision.
    Command: target/cargo/release/examples/render_audit --local-pack
    Result: pass before adding the session-specific graphics comparison
    Evidence: Initial cap of 30000 frames was insufficient. Repeated to completion with 32120 tutorial frames, 17730 briefing and deployment frames, 3240 battlefield frames across 27 missions, 600 screen checks and 120 replay observations.
    Scope: Local desktop pack on Apple M1, pre-filter logical pixels.
    Command: target/cargo/release/examples/render_audit
    Result: pass
    Evidence: audit complete, including 32 placements, 25 group, 6 seat and 3 replay observations.
    Scope: Authored desktop workloads.
    Command: cargo test --offline --locked --features graphical,test-support --example render_audit
    Result: pass
    Evidence: 10 passed.
    Scope: Example unit tests.
id_source: "generated"
---
## Summary

Verify Software and Hardware Classic pixel parity across scenarios

Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.

## Scope

- In scope: Extend render audit to all local campaign missions and gameplay variants. Require exact RGBA equality before removal.
- Out of scope: unrelated refactors not required for "Verify Software and Hardware Classic pixel parity across scenarios".

## Plan

Extend render audit and scenario fixtures for all 27 missions, group and placement, multiplayer and replay. Compare Software and Classic before filters, including fixed screens. Stop before removal on any mismatch or coverage gap.

## Verify Steps

Run offline locked render_audit example tests and release desktop audit including --local-pack. Require exact RGBA for 27 missions, group, placement, seat, replay, screens and transitions. Report any first mismatch and block removal.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T07:05:36.020Z — VERIFY — ok

By: CODER

Note: Desktop audit complete. All identical inputs matched including both Graphics layouts. User approved the sole session-specific exception (3198 menu pixels). Rebuilt and reran --local-graphics and 10 example tests successfully. All 135 product panels and 27 missions passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:05:08.501Z, excerpt_hash=sha256:1c9c9c33f8ceaa5f73132272078a22ffdab8a7d5a130fda60d62a6dc38ea3a8f

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-1JVA87/blueprint/resolved-snapshot.json
- old_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
- current_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300654-1JVA87

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300654-1JVA87
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T07:05:42.974Z — VERIFY — ok

By: CODER

Note: verified-202612300654-1JVA87
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:05:36.081Z, excerpt_hash=sha256:1c9c9c33f8ceaa5f73132272078a22ffdab8a7d5a130fda60d62a6dc38ea3a8f

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-1JVA87/blueprint/resolved-snapshot.json
- old_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
- current_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300654-1JVA87

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300654-1JVA87 --result verified-202612300654-1JVA87 --commit 63c0ac65cf1f9d5c3334188e8230cb0c084948af
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T07:05:50.661Z — VERIFY — ok

By: CODER

Note: verified-202612300654-1JVA87
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:05:43.026Z, excerpt_hash=sha256:1c9c9c33f8ceaa5f73132272078a22ffdab8a7d5a130fda60d62a6dc38ea3a8f

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-1JVA87/blueprint/resolved-snapshot.json
- old_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
- current_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300654-1JVA87

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300654-1JVA87 --result verified-202612300654-1JVA87 --commit 63c0ac65cf1f9d5c3334188e8230cb0c084948af
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T07:05:58.841Z — VERIFY — ok

By: CODER

Note: verified-202612300654-1JVA87
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:05:50.715Z, excerpt_hash=sha256:1c9c9c33f8ceaa5f73132272078a22ffdab8a7d5a130fda60d62a6dc38ea3a8f

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300654-1JVA87/blueprint/resolved-snapshot.json
- old_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
- current_digest: 15efa1ac031afca1fdbf00830dbceb7d3b890fd1932798cfa9c06405f5c8fc4b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300654-1JVA87

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300654-1JVA87 --result verified-202612300654-1JVA87 --commit faf9b298cc5b1c2bda6d6734fc915f14bfc834bb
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

Command: target/cargo/release/examples/render_audit --local-graphics
Result: fail
Evidence: First session difference at (32,56), 3198 pixels. Both identical-input menu comparisons passed. Software exposes RECOVERY (4 rows), Hardware Classic exposes CLASSIC (7 rows) in src/pause/options.rs and src/pause/graphics.rs.
Scope: Graphics settings menu, actual session capabilities. Do not remove Software without resolving the acceptance decision.
Command: target/cargo/release/examples/render_audit --local-pack
Result: pass before adding the session-specific graphics comparison
Evidence: Initial cap of 30000 frames was insufficient. Repeated to completion with 32120 tutorial frames, 17730 briefing and deployment frames, 3240 battlefield frames across 27 missions, 600 screen checks and 120 replay observations.
Scope: Local desktop pack on Apple M1, pre-filter logical pixels.
Command: target/cargo/release/examples/render_audit
Result: pass
Evidence: audit complete, including 32 placements, 25 group, 6 seat and 3 replay observations.
Scope: Authored desktop workloads.
Command: cargo test --offline --locked --features graphical,test-support --example render_audit
Result: pass
Evidence: 10 passed.
Scope: Example unit tests.
