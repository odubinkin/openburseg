---
id: "202612300626-0B0QPF"
title: "Restore mouse map navigation during replay playback"
result_summary: "Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 13
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T06:26:39.962Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T06:28:56.355Z"
  updated_by: "CODER"
  note: "Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T06:28:48.000Z"
  updated_by: "EVALUATOR"
  note: "Replay camera now handles edge motion and fractional drags independently of playback timing."
  evaluated_sha: "83219e626d2cd577e3de47b8467db9a651d2434f"
  blueprint_digest: "8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897"
  evidence_refs:
    - ".agentplane/tasks/202612300626-0B0QPF/README.md"
    - ".agentplane/tasks/202612300626-0B0QPF/quality/20261230-062848000-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300626-0B0QPF/quality/20261230-062848000-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300626-0B0QPF/quality/20261230-062848000-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300626-0B0QPF/blueprint/resolved-snapshot.json"
    - "src/bin/multiplayer/input.rs"
    - "src/bin/host/seat.rs"
  findings:
    - "Projected view rejects margins and toolbar. Left button capture suppresses edge scroll. No order dispatch changed."
commit:
  hash: "83219e626d2cd577e3de47b8467db9a651d2434f"
  message: "🐛 0B0QPF code: restore replay mouse edge scrolling and preserve slow drags"
comments:
  -
    author: "CODER"
    body: "Start: Trace playback mouse handling and restore spectator navigation with regression coverage."
  -
    author: "CODER"
    body: "Verified: Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T06:26:40.590Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Trace playback mouse handling and restore spectator navigation with regression coverage."
  -
    type: "verify"
    at: "2026-12-30T06:28:36.804Z"
    author: "CODER"
    state: "ok"
    note: |-
      Command: cargo test --offline --features graphical --bin openburseg replay. Result: pass. Evidence: 3 passed. Scope: replay input and timing.
      Command: cargo test --offline --features graphical --bin openburseg --quiet. Result: pass. Evidence: 92 passed, 63 ignored. Scope: graphical client.
      Command: cargo check --offline --features graphical --bin openburseg. Result: pass. Evidence: dev build finished. Scope: production playback.
      Command: git diff --check. Result: pass. Evidence: no whitespace errors. Scope: reviewed camera-only changes.
  -
    type: "verify"
    at: "2026-12-30T06:28:41.485Z"
    author: "CODER"
    state: "ok"
    note: "Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed."
  -
    type: "verify"
    at: "2026-12-30T06:28:48.577Z"
    author: "CODER"
    state: "ok"
    note: "Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed."
  -
    type: "verify"
    at: "2026-12-30T06:28:56.355Z"
    author: "CODER"
    state: "ok"
    note: "Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed."
  -
    type: "status"
    at: "2026-12-30T06:28:56.460Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T06:28:56.461Z"
doc_updated_by: "CODER"
description: "Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only."
sections:
  Summary: |-
    Restore mouse map navigation during replay playback

    Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only.
  Scope: |-
    - In scope: Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only.
    - Out of scope: unrelated refactors not required for "Restore mouse map navigation during replay playback".
  Plan: "Trace replay input and rendering, restore mouse navigation without affecting gameplay, add regression coverage and verify offline."
  Verify Steps: |-
    1. Run cargo test --offline --features graphical --bin openburseg replay to check playback navigation and replay controls.
    2. Run git diff --check and inspect camera input isolation from simulation commands.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T06:28:36.804Z — VERIFY — ok

    By: CODER

    Note: Command: cargo test --offline --features graphical --bin openburseg replay. Result: pass. Evidence: 3 passed. Scope: replay input and timing.
    Command: cargo test --offline --features graphical --bin openburseg --quiet. Result: pass. Evidence: 92 passed, 63 ignored. Scope: graphical client.
    Command: cargo check --offline --features graphical --bin openburseg. Result: pass. Evidence: dev build finished. Scope: production playback.
    Command: git diff --check. Result: pass. Evidence: no whitespace errors. Scope: reviewed camera-only changes.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:28:32.177Z, excerpt_hash=sha256:a53492bbb0b9310427bb8606ae63a568423c43a75b24e9950c8090e57bb9e48d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300626-0B0QPF/blueprint/resolved-snapshot.json
    - old_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
    - current_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300626-0B0QPF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300626-0B0QPF
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T06:28:41.485Z — VERIFY — ok

    By: CODER

    Note: Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:28:36.864Z, excerpt_hash=sha256:a53492bbb0b9310427bb8606ae63a568423c43a75b24e9950c8090e57bb9e48d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300626-0B0QPF/blueprint/resolved-snapshot.json
    - old_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
    - current_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300626-0B0QPF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300626-0B0QPF --result verified-202612300626-0B0QPF --commit 83219e626d2cd577e3de47b8467db9a651d2434f
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T06:28:48.577Z — VERIFY — ok

    By: CODER

    Note: Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:28:41.543Z, excerpt_hash=sha256:a53492bbb0b9310427bb8606ae63a568423c43a75b24e9950c8090e57bb9e48d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300626-0B0QPF/blueprint/resolved-snapshot.json
    - old_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
    - current_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300626-0B0QPF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300626-0B0QPF --result verified-202612300626-0B0QPF --commit 83219e626d2cd577e3de47b8467db9a651d2434f
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T06:28:56.355Z — VERIFY — ok

    By: CODER

    Note: Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:28:48.633Z, excerpt_hash=sha256:a53492bbb0b9310427bb8606ae63a568423c43a75b24e9950c8090e57bb9e48d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300626-0B0QPF/blueprint/resolved-snapshot.json
    - old_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
    - current_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300626-0B0QPF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300626-0B0QPF --result verified-202612300626-0B0QPF --commit 282c4543aa3e76a7a7d2d542de8a5983e328b67f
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
  Findings: "Replay skipped the live edge policy and rounded each frame independently. Camera deltas now retain fractional motion and exclude captured input from edge scrolling. No simulation commands were added. No interactive playback check was performed. The commit hook required code scope instead of replay, corrected in the subject."
id_source: "generated"
---
## Summary

Restore mouse map navigation during replay playback

Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only.

## Scope

- In scope: Allow spectator camera movement with the mouse while keeping replay gameplay controls read-only.
- Out of scope: unrelated refactors not required for "Restore mouse map navigation during replay playback".

## Plan

Trace replay input and rendering, restore mouse navigation without affecting gameplay, add regression coverage and verify offline.

## Verify Steps

1. Run cargo test --offline --features graphical --bin openburseg replay to check playback navigation and replay controls.
2. Run git diff --check and inspect camera input isolation from simulation commands.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T06:28:36.804Z — VERIFY — ok

By: CODER

Note: Command: cargo test --offline --features graphical --bin openburseg replay. Result: pass. Evidence: 3 passed. Scope: replay input and timing.
Command: cargo test --offline --features graphical --bin openburseg --quiet. Result: pass. Evidence: 92 passed, 63 ignored. Scope: graphical client.
Command: cargo check --offline --features graphical --bin openburseg. Result: pass. Evidence: dev build finished. Scope: production playback.
Command: git diff --check. Result: pass. Evidence: no whitespace errors. Scope: reviewed camera-only changes.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:28:32.177Z, excerpt_hash=sha256:a53492bbb0b9310427bb8606ae63a568423c43a75b24e9950c8090e57bb9e48d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300626-0B0QPF/blueprint/resolved-snapshot.json
- old_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
- current_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300626-0B0QPF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300626-0B0QPF
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T06:28:41.485Z — VERIFY — ok

By: CODER

Note: Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:28:36.864Z, excerpt_hash=sha256:a53492bbb0b9310427bb8606ae63a568423c43a75b24e9950c8090e57bb9e48d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300626-0B0QPF/blueprint/resolved-snapshot.json
- old_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
- current_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300626-0B0QPF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300626-0B0QPF --result verified-202612300626-0B0QPF --commit 83219e626d2cd577e3de47b8467db9a651d2434f
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T06:28:48.577Z — VERIFY — ok

By: CODER

Note: Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:28:41.543Z, excerpt_hash=sha256:a53492bbb0b9310427bb8606ae63a568423c43a75b24e9950c8090e57bb9e48d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300626-0B0QPF/blueprint/resolved-snapshot.json
- old_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
- current_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300626-0B0QPF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300626-0B0QPF --result verified-202612300626-0B0QPF --commit 83219e626d2cd577e3de47b8467db9a651d2434f
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T06:28:56.355Z — VERIFY — ok

By: CODER

Note: Restored mouse edge scrolling and slow dragging in replays. Graphical client checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:28:48.633Z, excerpt_hash=sha256:a53492bbb0b9310427bb8606ae63a568423c43a75b24e9950c8090e57bb9e48d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300626-0B0QPF/blueprint/resolved-snapshot.json
- old_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
- current_digest: 8f6762ce2eee7db5fe7778f0386563b3dcf155ad1d79edd19be80352ea2f3897
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300626-0B0QPF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300626-0B0QPF --result verified-202612300626-0B0QPF --commit 282c4543aa3e76a7a7d2d542de8a5983e328b67f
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

Replay skipped the live edge policy and rounded each frame independently. Camera deltas now retain fractional motion and exclude captured input from edge scrolling. No simulation commands were added. No interactive playback check was performed. The commit hook required code scope instead of replay, corrected in the subject.
