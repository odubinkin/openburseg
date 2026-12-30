---
id: "202612300640-JD54PS"
title: "Localize game timestamps and improve macOS fullscreen and pointer behavior"
result_summary: "Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 15
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T06:41:06.449Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T06:47:40.746Z"
  updated_by: "CODER"
  note: "Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T06:47:28.707Z"
  updated_by: "EVALUATOR"
  note: "Approved game UI changes verified on native and browser targets."
  evaluated_sha: "fa70a771f8ce4377f2a73d4453f02816a3d044bc"
  blueprint_digest: "bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5"
  evidence_refs:
    - ".agentplane/tasks/202612300640-JD54PS/README.md"
    - ".agentplane/tasks/202612300640-JD54PS/quality/20261230-064728707-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300640-JD54PS/quality/20261230-064728707-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300640-JD54PS/quality/20261230-064728707-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json"
    - "cargo test --features graphical --lib --bin openburseg"
    - "src/bin/host/window.m"
  findings:
    - "Save serialization and replay keys remain unchanged. Local calendar regression and simulated AppKit reset passed."
commit:
  hash: "fa70a771f8ce4377f2a73d4453f02816a3d044bc"
  message: "🎮 JD54PS code: show local dates and keep macOS chrome and cursor off the playfield"
comments:
  -
    author: "CODER"
    body: "Start: implement local calendar labels and macOS game window fixes."
  -
    author: "CODER"
    body: "Blocked: commit-msg requires the code scope on the implementation commit."
  -
    author: "CODER"
    body: "Start: use the required code scope for the verified implementation."
  -
    author: "CODER"
    body: "Verified: Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T06:41:13.360Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement local calendar labels and macOS game window fixes."
  -
    type: "status"
    at: "2026-12-30T06:47:01.113Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: commit-msg requires the code scope on the implementation commit."
  -
    type: "status"
    at: "2026-12-30T06:47:09.107Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: use the required code scope for the verified implementation."
  -
    type: "verify"
    at: "2026-12-30T06:47:13.994Z"
    author: "CODER"
    state: "ok"
    note: "Native build and wasm check passed. 959 tests passed, 120 ignored by default. AppKit probe verified simulated focus and cursor reset. Browser dates checked in Node. Additional source audit reports existing unrelated docs warnings."
  -
    type: "verify"
    at: "2026-12-30T06:47:18.642Z"
    author: "CODER"
    state: "ok"
    note: "Localized save and replay display without changing stored Unix timestamps, shortened Continue and implemented macOS fullscreen presentation and transparent system cursor recovery."
  -
    type: "verify"
    at: "2026-12-30T06:47:29.239Z"
    author: "CODER"
    state: "ok"
    note: "Localized save and replay display without changing stored Unix timestamps, shortened Continue and implemented macOS fullscreen presentation and transparent system cursor recovery."
  -
    type: "verify"
    at: "2026-12-30T06:47:33.290Z"
    author: "CODER"
    state: "ok"
    note: "Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor."
  -
    type: "verify"
    at: "2026-12-30T06:47:40.746Z"
    author: "CODER"
    state: "ok"
    note: "Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor."
  -
    type: "status"
    at: "2026-12-30T06:47:41.087Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T06:47:41.087Z"
doc_updated_by: "CODER"
description: "Show local save and replay dates, shorten Continue and suppress macOS system UI and duplicate pointers during play."
sections:
  Summary: "Improve local game timestamps, menu text and native macOS presentation."
  Scope: "Save and replay labels on native and web, Continue choice, macOS fullscreen and game pointer. Preserve stored timestamps and OS preferences."
  Plan: "Localize save and replay dates without altering storage, shorten Continue, scope macOS presentation and cursor recovery, and test native and browser paths."
  Verify Steps: |-
    - cargo test --features graphical --lib --bin openburseg (local date and native state regression coverage)
    - cargo build --features graphical --bin openburseg (native linkage)
    - cargo check --target wasm32-unknown-unknown --features graphical --bin openburseg (browser path)
    - git diff --check
  Verification: |-
    Pending CODER checks.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T06:47:13.994Z — VERIFY — ok

    By: CODER

    Note: Native build and wasm check passed. 959 tests passed, 120 ignored by default. AppKit probe verified simulated focus and cursor reset. Browser dates checked in Node. Additional source audit reports existing unrelated docs warnings.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:09.107Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
    - old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300640-JD54PS

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300640-JD54PS
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T06:47:18.642Z — VERIFY — ok

    By: CODER

    Note: Localized save and replay display without changing stored Unix timestamps, shortened Continue and implemented macOS fullscreen presentation and transparent system cursor recovery.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:14.049Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
    - old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300640-JD54PS

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300640-JD54PS --result verified-202612300640-JD54PS --commit fa70a771f8ce4377f2a73d4453f02816a3d044bc
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T06:47:29.239Z — VERIFY — ok

    By: CODER

    Note: Localized save and replay display without changing stored Unix timestamps, shortened Continue and implemented macOS fullscreen presentation and transparent system cursor recovery.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:18.694Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
    - old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300640-JD54PS

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300640-JD54PS --result verified-202612300640-JD54PS --commit fa70a771f8ce4377f2a73d4453f02816a3d044bc
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T06:47:33.290Z — VERIFY — ok

    By: CODER

    Note: Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:29.293Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
    - old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300640-JD54PS

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300640-JD54PS --result verified-202612300640-JD54PS --commit fa70a771f8ce4377f2a73d4453f02816a3d044bc
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T06:47:40.746Z — VERIFY — ok

    By: CODER

    Note: Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:33.343Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
    - old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300640-JD54PS

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300640-JD54PS --result verified-202612300640-JD54PS --commit 65dd6497fa82bdf07aef9e4067070496d35eac93
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit. No save migration is needed."
  Findings: |-
    The commit hook required scope code instead of game. Retain the same implementation allowlist and correct the subject.
    - Command: cargo test --features graphical --lib --bin openburseg
    - Result: pass
    - Evidence: 959 passed, 120 ignored by default, zero failures. Includes winter, summer, leap day and year rollover.
    - Scope: library, graphical host and extractor.
    - Command: cargo build --features graphical --bin openburseg
    - Result: pass
    - Evidence: native binary linked on macOS arm64. AppKit probe simulated focus, fullscreen, cursor replacement and exit successfully. Physical Dock hover was not exercised.
    - Scope: graphical desktop.
    - Command: cargo check --target wasm32-unknown-unknown --features graphical --bin openburseg
    - Result: pass
    - Evidence: browser target checked. Node tested the browser calendar in America/New_York.
    - Scope: browser.
    - Command: git diff --check
    - Result: pass
    - Evidence: no whitespace errors.
    - Scope: task files.
    - Command: target/cargo/debug/openburseg-source-check
    - Result: fail
    - Evidence: seven existing documentation diagnostics in unchanged src/bin/multiplayer/input.rs, lines 369 and 373.
    - Scope: additional repository-wide inspection.
id_source: "generated"
---
## Summary

Improve local game timestamps, menu text and native macOS presentation.

## Scope

Save and replay labels on native and web, Continue choice, macOS fullscreen and game pointer. Preserve stored timestamps and OS preferences.

## Plan

Localize save and replay dates without altering storage, shorten Continue, scope macOS presentation and cursor recovery, and test native and browser paths.

## Verify Steps

- cargo test --features graphical --lib --bin openburseg (local date and native state regression coverage)
- cargo build --features graphical --bin openburseg (native linkage)
- cargo check --target wasm32-unknown-unknown --features graphical --bin openburseg (browser path)
- git diff --check

## Verification

Pending CODER checks.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T06:47:13.994Z — VERIFY — ok

By: CODER

Note: Native build and wasm check passed. 959 tests passed, 120 ignored by default. AppKit probe verified simulated focus and cursor reset. Browser dates checked in Node. Additional source audit reports existing unrelated docs warnings.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:09.107Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
- old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300640-JD54PS

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300640-JD54PS
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T06:47:18.642Z — VERIFY — ok

By: CODER

Note: Localized save and replay display without changing stored Unix timestamps, shortened Continue and implemented macOS fullscreen presentation and transparent system cursor recovery.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:14.049Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
- old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300640-JD54PS

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300640-JD54PS --result verified-202612300640-JD54PS --commit fa70a771f8ce4377f2a73d4453f02816a3d044bc
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T06:47:29.239Z — VERIFY — ok

By: CODER

Note: Localized save and replay display without changing stored Unix timestamps, shortened Continue and implemented macOS fullscreen presentation and transparent system cursor recovery.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:18.694Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
- old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300640-JD54PS

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300640-JD54PS --result verified-202612300640-JD54PS --commit fa70a771f8ce4377f2a73d4453f02816a3d044bc
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T06:47:33.290Z — VERIFY — ok

By: CODER

Note: Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:29.293Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
- old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300640-JD54PS

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300640-JD54PS --result verified-202612300640-JD54PS --commit fa70a771f8ce4377f2a73d4453f02816a3d044bc
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T06:47:40.746Z — VERIFY — ok

By: CODER

Note: Show local dates, shorten Continue, suppress macOS fullscreen chrome and recover the hidden cursor.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:47:33.343Z, excerpt_hash=sha256:6eaa1c25b5a85063521401786c07ed6f2ee681b820a998c121d644065799157c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300640-JD54PS/blueprint/resolved-snapshot.json
- old_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- current_digest: bb4d8f26d75a91b15bee5924b902b9b436a0dbd165773a573c3576a13c1e17f5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300640-JD54PS

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300640-JD54PS --result verified-202612300640-JD54PS --commit 65dd6497fa82bdf07aef9e4067070496d35eac93
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit. No save migration is needed.

## Findings

The commit hook required scope code instead of game. Retain the same implementation allowlist and correct the subject.
- Command: cargo test --features graphical --lib --bin openburseg
- Result: pass
- Evidence: 959 passed, 120 ignored by default, zero failures. Includes winter, summer, leap day and year rollover.
- Scope: library, graphical host and extractor.
- Command: cargo build --features graphical --bin openburseg
- Result: pass
- Evidence: native binary linked on macOS arm64. AppKit probe simulated focus, fullscreen, cursor replacement and exit successfully. Physical Dock hover was not exercised.
- Scope: graphical desktop.
- Command: cargo check --target wasm32-unknown-unknown --features graphical --bin openburseg
- Result: pass
- Evidence: browser target checked. Node tested the browser calendar in America/New_York.
- Scope: browser.
- Command: git diff --check
- Result: pass
- Evidence: no whitespace errors.
- Scope: task files.
- Command: target/cargo/debug/openburseg-source-check
- Result: fail
- Evidence: seven existing documentation diagnostics in unchanged src/bin/multiplayer/input.rs, lines 369 and 373.
- Scope: additional repository-wide inspection.
