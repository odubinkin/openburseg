---
id: "202612180444-ZT80ZN"
title: "Persist desktop fullscreen mode and bump OpenBurseg to 0.3.4"
result_summary: "verified-202612180444-ZT80ZN"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo check --offline --locked -p openburseg --features graphical --bin openburseg"
  - "cargo test --offline --locked -p openburseg --features graphical"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-18T04:44:23.864Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-18T04:51:55.879Z"
  updated_by: "CODER"
  note: "verified-202612180444-ZT80ZN"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-18T04:51:39.495Z"
  updated_by: "EVALUATOR"
  note: "Desktop mode switching, INI persistence, and version 0.3.4 are verified for the game targets."
  evaluated_sha: "81aba065e5e82a99a11c14ce2bb607f78f0a6e70"
  blueprint_digest: "98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87"
  evidence_refs:
    - ".agentplane/tasks/202612180444-ZT80ZN/README.md"
    - ".agentplane/tasks/202612180444-ZT80ZN/quality/20261218-045139495-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612180444-ZT80ZN/quality/20261218-045139495-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612180444-ZT80ZN/quality/20261218-045139495-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612180444-ZT80ZN/blueprint/resolved-snapshot.json"
    - "target/window-mode-bins-final.log"
    - "target/window-mode-all-final.log"
    - "target/window-mode-build-final.log"
    - "target/window-mode-web-final.log"
  findings:
    - "The title and pause Graphics menus toggle the desktop window mode. Tests cover both INI values, startup defaults, and a simulated macOS fullscreen transition. The native game links and browser target checks."
    - "The all-target test invocation still fails in baseline render_audit code, whose files are unchanged. The library and game test targets passed independently."
commit:
  hash: "7075c6eb9e099e02709b038bedb9c1d0889e4284"
  message: "✅ ZT80ZN task: record fullscreen verification and quality review"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612180444-ZT80ZN. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-18T04:44:27.241Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-18T04:51:25.840Z"
    author: "CODER"
    state: "ok"
    note: "Desktop and browser checks passed, including the linked desktop binary and 788 library/binary tests. The full test command is blocked by the pre-existing render_audit example errors documented in Findings."
  -
    type: "verify"
    at: "2026-12-18T04:51:29.938Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612180444-ZT80ZN"
  -
    type: "verify"
    at: "2026-12-18T04:51:43.025Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612180444-ZT80ZN"
  -
    type: "verify"
    at: "2026-12-18T04:51:55.879Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612180444-ZT80ZN"
  -
    type: "status"
    at: "2026-12-18T04:51:56.013Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612180444-ZT80ZN. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-18T04:51:56.014Z"
doc_updated_by: "CODER"
description: "Add native fullscreen control to Graphics and persist window mode in settings.ini. Bump the game version after implementing and verifying window behavior."
sections:
  Summary: "Add a persistent desktop window mode control and prepare OpenBurseg 0.3.4."
  Scope: "Graphics menu, desktop window integration, settings.ini, related regression coverage, and the game package version. No publishing."
  Plan: "Implement and verify desktop window mode, then bump the game package and lockfile to 0.3.4 and verify again."
  Verify Steps: |-
    1. Run `cargo test --offline --locked -p openburseg --features graphical` for menu input, both window modes, and fallback when the INI key is absent.
    2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` to check the production desktop entry point.
    3. Run `git diff --check` and review Git status and package version metadata.
  Verification: |-
    Pending.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-18T04:51:25.840Z — VERIFY — ok

    By: CODER

    Note: Desktop and browser checks passed, including the linked desktop binary and 788 library/binary tests. The full test command is blocked by the pre-existing render_audit example errors documented in Findings.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:51:19.277Z, excerpt_hash=sha256:d041ebbe8f18a9f78118249f7230ecabcefa6159d49c6b780a473a2de1e33190

    Details:

    Pass: cargo test --offline --locked -p openburseg --features graphical --lib --bins; cargo check --offline --locked -p openburseg --features graphical --bin openburseg; cargo build --offline --locked -p openburseg --features graphical --bin openburseg; cargo check --offline --locked -p openburseg --target wasm32-unknown-unknown --features graphical --bin openburseg; cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check; git diff --check; ap doctor; node .agentplane/policy/check-routing.mjs. Package manifest and lockfile agree on 0.3.4.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180444-ZT80ZN/blueprint/resolved-snapshot.json
    - old_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
    - current_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612180444-ZT80ZN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612180444-ZT80ZN
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-18T04:51:29.938Z — VERIFY — ok

    By: CODER

    Note: verified-202612180444-ZT80ZN
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:51:25.890Z, excerpt_hash=sha256:d041ebbe8f18a9f78118249f7230ecabcefa6159d49c6b780a473a2de1e33190

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180444-ZT80ZN/blueprint/resolved-snapshot.json
    - old_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
    - current_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612180444-ZT80ZN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612180444-ZT80ZN --result verified-202612180444-ZT80ZN --commit 81aba065e5e82a99a11c14ce2bb607f78f0a6e70
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-18T04:51:43.025Z — VERIFY — ok

    By: CODER

    Note: verified-202612180444-ZT80ZN
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:51:29.989Z, excerpt_hash=sha256:d041ebbe8f18a9f78118249f7230ecabcefa6159d49c6b780a473a2de1e33190

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180444-ZT80ZN/blueprint/resolved-snapshot.json
    - old_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
    - current_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612180444-ZT80ZN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612180444-ZT80ZN --result verified-202612180444-ZT80ZN --commit 81aba065e5e82a99a11c14ce2bb607f78f0a6e70
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-18T04:51:55.879Z — VERIFY — ok

    By: CODER

    Note: verified-202612180444-ZT80ZN
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:51:43.080Z, excerpt_hash=sha256:d041ebbe8f18a9f78118249f7230ecabcefa6159d49c6b780a473a2de1e33190

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180444-ZT80ZN/blueprint/resolved-snapshot.json
    - old_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
    - current_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612180444-ZT80ZN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612180444-ZT80ZN --result verified-202612180444-ZT80ZN --commit 7075c6eb9e099e02709b038bedb9c1d0889e4284
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped feature changes and package version bump. Older builds ignore an unknown INI key."
  Findings: |-
    - Command: `cargo test --offline --locked -p openburseg --features graphical`
    - Result: fail
    - Evidence: `render_audit` has four existing compile errors because its zoom example still passes numeric deltas and omits the fifth argument to `complete_observation`. Both files match the base commit.
    - Scope: the example prevented this invocation from reaching the tests. The game and library targets were verified separately.
    - The actual macOS green window button was not exercised in a live GUI. Automated coverage checks observed native transitions and their persistence, and the desktop binary links successfully.
extensions:
  implementation_commit:
    hash: "81aba065e5e82a99a11c14ce2bb607f78f0a6e70"
    message: "✨ ZT80ZN code: persist fullscreen mode and bump version to 0.3.4"
id_source: "generated"
---
## Summary

Add a persistent desktop window mode control and prepare OpenBurseg 0.3.4.

## Scope

Graphics menu, desktop window integration, settings.ini, related regression coverage, and the game package version. No publishing.

## Plan

Implement and verify desktop window mode, then bump the game package and lockfile to 0.3.4 and verify again.

## Verify Steps

1. Run `cargo test --offline --locked -p openburseg --features graphical` for menu input, both window modes, and fallback when the INI key is absent.
2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg` to check the production desktop entry point.
3. Run `git diff --check` and review Git status and package version metadata.

## Verification

Pending.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-18T04:51:25.840Z — VERIFY — ok

By: CODER

Note: Desktop and browser checks passed, including the linked desktop binary and 788 library/binary tests. The full test command is blocked by the pre-existing render_audit example errors documented in Findings.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:51:19.277Z, excerpt_hash=sha256:d041ebbe8f18a9f78118249f7230ecabcefa6159d49c6b780a473a2de1e33190

Details:

Pass: cargo test --offline --locked -p openburseg --features graphical --lib --bins; cargo check --offline --locked -p openburseg --features graphical --bin openburseg; cargo build --offline --locked -p openburseg --features graphical --bin openburseg; cargo check --offline --locked -p openburseg --target wasm32-unknown-unknown --features graphical --bin openburseg; cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check; git diff --check; ap doctor; node .agentplane/policy/check-routing.mjs. Package manifest and lockfile agree on 0.3.4.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180444-ZT80ZN/blueprint/resolved-snapshot.json
- old_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
- current_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612180444-ZT80ZN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612180444-ZT80ZN
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-18T04:51:29.938Z — VERIFY — ok

By: CODER

Note: verified-202612180444-ZT80ZN
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:51:25.890Z, excerpt_hash=sha256:d041ebbe8f18a9f78118249f7230ecabcefa6159d49c6b780a473a2de1e33190

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180444-ZT80ZN/blueprint/resolved-snapshot.json
- old_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
- current_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612180444-ZT80ZN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612180444-ZT80ZN --result verified-202612180444-ZT80ZN --commit 81aba065e5e82a99a11c14ce2bb607f78f0a6e70
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-18T04:51:43.025Z — VERIFY — ok

By: CODER

Note: verified-202612180444-ZT80ZN
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:51:29.989Z, excerpt_hash=sha256:d041ebbe8f18a9f78118249f7230ecabcefa6159d49c6b780a473a2de1e33190

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180444-ZT80ZN/blueprint/resolved-snapshot.json
- old_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
- current_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612180444-ZT80ZN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612180444-ZT80ZN --result verified-202612180444-ZT80ZN --commit 81aba065e5e82a99a11c14ce2bb607f78f0a6e70
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-18T04:51:55.879Z — VERIFY — ok

By: CODER

Note: verified-202612180444-ZT80ZN
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:51:43.080Z, excerpt_hash=sha256:d041ebbe8f18a9f78118249f7230ecabcefa6159d49c6b780a473a2de1e33190

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180444-ZT80ZN/blueprint/resolved-snapshot.json
- old_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
- current_digest: 98ae04e755c99715c730992cb47013a7adb5f46ff486edac167abade09b0eb87
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612180444-ZT80ZN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612180444-ZT80ZN --result verified-202612180444-ZT80ZN --commit 7075c6eb9e099e02709b038bedb9c1d0889e4284
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped feature changes and package version bump. Older builds ignore an unknown INI key.

## Findings

- Command: `cargo test --offline --locked -p openburseg --features graphical`
- Result: fail
- Evidence: `render_audit` has four existing compile errors because its zoom example still passes numeric deltas and omits the fifth argument to `complete_observation`. Both files match the base commit.
- Scope: the example prevented this invocation from reaching the tests. The game and library targets were verified separately.
- The actual macOS green window button was not exercised in a live GUI. Automated coverage checks observed native transitions and their persistence, and the desktop binary links successfully.
