---
id: "202612260615-KC7SY1"
title: "Clickable HUD portraits and adaptive field cursor"
result_summary: "OpenBurseg 0.4.5 adds clickable portraits, quick production and optional adaptive pixel cursors enabled by default."
status: "DONE"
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
  updated_at: "2026-12-26T06:15:24.806Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-26T06:24:05.950Z"
  updated_by: "CODER"
  note: "OpenBurseg 0.4.5 adds clickable portraits, quick production and optional adaptive pixel cursors enabled by default."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-26T06:23:51.435Z"
  updated_by: "EVALUATOR"
  note: "The local 0.4.5 update satisfies the approved mouse, cursor and packaging scope."
  evaluated_sha: "5b7f258503cc9bdbafee33340a418d2fdd788209"
  blueprint_digest: "440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1"
  evidence_refs:
    - ".agentplane/tasks/202612260615-KC7SY1/README.md"
    - ".agentplane/tasks/202612260615-KC7SY1/quality/20261226-062351435-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612260615-KC7SY1/quality/20261226-062351435-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612260615-KC7SY1/quality/20261226-062351435-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612260615-KC7SY1/blueprint/resolved-snapshot.json"
    - "cargo test --offline --lib --bins --features graphical"
    - "git show --stat 5b7f258503cc"
  findings:
    - "Both layouts and handedness paths use published geometry. Synthetic tests verify deployment, production, entry, movement, attack and stock fallback."
commit:
  hash: "5b7f258503cc9bdbafee33340a418d2fdd788209"
  message: "🖱️ KC7SY1 code: enable HUD portrait shortcuts and adaptive cursors in OpenBurseg 0.4.5"
comments:
  -
    author: "CODER"
    body: "Start: Implement the approved HUD shortcuts and adaptive cursor using synthetic checks."
  -
    author: "CODER"
    body: "Verified: OpenBurseg 0.4.5 adds clickable portraits, quick production and optional adaptive pixel cursors enabled by default.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-26T06:15:25.479Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved HUD shortcuts and adaptive cursor using synthetic checks."
  -
    type: "verify"
    at: "2026-12-26T06:23:45.009Z"
    author: "CODER"
    state: "ok"
    note: "Command: cargo test --offline --lib --bins. Result: pass. Evidence: 748 passed, 41 ignored. Scope: default workspace. Command: cargo test --offline --lib --bins --features graphical. Result: pass. Evidence: 818 passed, 104 ignored. Scope: synthetic HUD, MCV, entry, targeting, production, controls and persistence. Command: cargo check --offline --features graphical --bin openburseg. Result: pass. Evidence: dev build finished. Scope: native host. Command: git diff --check and git diff --cached --check and git diff --cached --numstat. Result: pass. Evidence: only Rust and Cargo changes, both package versions 0.4.5. Scope: whitespace, version and ROM exclusion."
  -
    type: "verify"
    at: "2026-12-26T06:23:57.629Z"
    author: "CODER"
    state: "ok"
    note: "Passed cargo test --offline --lib --bins (748) and cargo test --offline --lib --bins --features graphical (818), cargo check --offline --features graphical --bin openburseg, git diff --check and staged source review. Cargo versions match at 0.4.5, only original pixel masks added."
  -
    type: "verify"
    at: "2026-12-26T06:24:05.950Z"
    author: "CODER"
    state: "ok"
    note: "OpenBurseg 0.4.5 adds clickable portraits, quick production and optional adaptive pixel cursors enabled by default."
  -
    type: "status"
    at: "2026-12-26T06:24:06.045Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: OpenBurseg 0.4.5 adds clickable portraits, quick production and optional adaptive pixel cursors enabled by default.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-26T06:24:06.045Z"
doc_updated_by: "CODER"
description: "Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs."
sections:
  Summary: |-
    Clickable HUD portraits and adaptive field cursor

    Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs.
  Scope: |-
    - In scope: Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs.
    - Out of scope: unrelated refactors not required for "Clickable HUD portraits and adaptive field cursor".
  Plan: "Wire selection and product HUD clicks, use contextual orders for adaptive art and persist a default-on toggle. Update package to 0.4.5 locally without publishing. Test synthetic scenarios and inspect staged scope."
  Verify Steps: |-
    1. Run cargo test --offline --lib --bins including synthetic HUD, cursor and preference checks. Expect passing tests.
    2. Check version parity in Cargo.toml and Cargo.lock, git diff --check and staged paths for ROM-free scope.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-26T06:23:45.009Z — VERIFY — ok

    By: CODER

    Note: Command: cargo test --offline --lib --bins. Result: pass. Evidence: 748 passed, 41 ignored. Scope: default workspace. Command: cargo test --offline --lib --bins --features graphical. Result: pass. Evidence: 818 passed, 104 ignored. Scope: synthetic HUD, MCV, entry, targeting, production, controls and persistence. Command: cargo check --offline --features graphical --bin openburseg. Result: pass. Evidence: dev build finished. Scope: native host. Command: git diff --check and git diff --cached --check and git diff --cached --numstat. Result: pass. Evidence: only Rust and Cargo changes, both package versions 0.4.5. Scope: whitespace, version and ROM exclusion.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:23:44.735Z, excerpt_hash=sha256:4a42213d2e73b76a41ea4e74fa5a843292193d35256db5607c5167fac6368a00

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260615-KC7SY1/blueprint/resolved-snapshot.json
    - old_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
    - current_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612260615-KC7SY1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612260615-KC7SY1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-26T06:23:57.629Z — VERIFY — ok

    By: CODER

    Note: Passed cargo test --offline --lib --bins (748) and cargo test --offline --lib --bins --features graphical (818), cargo check --offline --features graphical --bin openburseg, git diff --check and staged source review. Cargo versions match at 0.4.5, only original pixel masks added.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:23:45.062Z, excerpt_hash=sha256:4a42213d2e73b76a41ea4e74fa5a843292193d35256db5607c5167fac6368a00

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260615-KC7SY1/blueprint/resolved-snapshot.json
    - old_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
    - current_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612260615-KC7SY1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612260615-KC7SY1 --result verified-202612260615-KC7SY1 --commit 5b7f258503cc9bdbafee33340a418d2fdd788209
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-26T06:24:05.950Z — VERIFY — ok

    By: CODER

    Note: OpenBurseg 0.4.5 adds clickable portraits, quick production and optional adaptive pixel cursors enabled by default.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:23:57.683Z, excerpt_hash=sha256:4a42213d2e73b76a41ea4e74fa5a843292193d35256db5607c5167fac6368a00

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260615-KC7SY1/blueprint/resolved-snapshot.json
    - old_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
    - current_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612260615-KC7SY1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612260615-KC7SY1 --result verified-202612260615-KC7SY1 --commit 60cbf0b4bf31595712e74865ed3cd8b7274dd0a0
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
  Findings: "The secondary portrait uses the standard idle producer shortcut. Repeated clicks leave the current order intact. Both pixel masks are authored source. The initial mouse test expected a permanent attack cursor. Synthetic tests now verify the self-selection square and disabled stock targeting separately. A test requiring visibility setup was placed with the world controls to keep private APIs intact. Native ROM-dependent and audio-device cases remain ignored by the harness."
id_source: "generated"
---
## Summary

Clickable HUD portraits and adaptive field cursor

Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs.

## Scope

- In scope: Route portrait shortcuts, persist adaptive targeting with original pixel artwork, bump OpenBurseg to 0.4.5 and verify with synthetic inputs.
- Out of scope: unrelated refactors not required for "Clickable HUD portraits and adaptive field cursor".

## Plan

Wire selection and product HUD clicks, use contextual orders for adaptive art and persist a default-on toggle. Update package to 0.4.5 locally without publishing. Test synthetic scenarios and inspect staged scope.

## Verify Steps

1. Run cargo test --offline --lib --bins including synthetic HUD, cursor and preference checks. Expect passing tests.
2. Check version parity in Cargo.toml and Cargo.lock, git diff --check and staged paths for ROM-free scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-26T06:23:45.009Z — VERIFY — ok

By: CODER

Note: Command: cargo test --offline --lib --bins. Result: pass. Evidence: 748 passed, 41 ignored. Scope: default workspace. Command: cargo test --offline --lib --bins --features graphical. Result: pass. Evidence: 818 passed, 104 ignored. Scope: synthetic HUD, MCV, entry, targeting, production, controls and persistence. Command: cargo check --offline --features graphical --bin openburseg. Result: pass. Evidence: dev build finished. Scope: native host. Command: git diff --check and git diff --cached --check and git diff --cached --numstat. Result: pass. Evidence: only Rust and Cargo changes, both package versions 0.4.5. Scope: whitespace, version and ROM exclusion.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:23:44.735Z, excerpt_hash=sha256:4a42213d2e73b76a41ea4e74fa5a843292193d35256db5607c5167fac6368a00

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260615-KC7SY1/blueprint/resolved-snapshot.json
- old_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
- current_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612260615-KC7SY1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612260615-KC7SY1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-26T06:23:57.629Z — VERIFY — ok

By: CODER

Note: Passed cargo test --offline --lib --bins (748) and cargo test --offline --lib --bins --features graphical (818), cargo check --offline --features graphical --bin openburseg, git diff --check and staged source review. Cargo versions match at 0.4.5, only original pixel masks added.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:23:45.062Z, excerpt_hash=sha256:4a42213d2e73b76a41ea4e74fa5a843292193d35256db5607c5167fac6368a00

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260615-KC7SY1/blueprint/resolved-snapshot.json
- old_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
- current_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612260615-KC7SY1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612260615-KC7SY1 --result verified-202612260615-KC7SY1 --commit 5b7f258503cc9bdbafee33340a418d2fdd788209
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-26T06:24:05.950Z — VERIFY — ok

By: CODER

Note: OpenBurseg 0.4.5 adds clickable portraits, quick production and optional adaptive pixel cursors enabled by default.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-26T06:23:57.683Z, excerpt_hash=sha256:4a42213d2e73b76a41ea4e74fa5a843292193d35256db5607c5167fac6368a00

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612260615-KC7SY1/blueprint/resolved-snapshot.json
- old_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
- current_digest: 440f5f702423954f2b11cbb268fb5b70dd988edd66a99ed1a595e1c6784078f1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612260615-KC7SY1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612260615-KC7SY1 --result verified-202612260615-KC7SY1 --commit 60cbf0b4bf31595712e74865ed3cd8b7274dd0a0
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

The secondary portrait uses the standard idle producer shortcut. Repeated clicks leave the current order intact. Both pixel masks are authored source. The initial mouse test expected a permanent attack cursor. Synthetic tests now verify the self-selection square and disabled stock targeting separately. A test requiring visibility setup was placed with the world controls to keep private APIs intact. Native ROM-dependent and audio-device cases remain ignored by the harness.
