---
id: "202612170718-ERHRS6"
title: "Build the three-path battlefield comparison"
result_summary: "verified-202612170718-ERHRS6"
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
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline -p openburseg --lib scheduler::replay_tests"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:41.043Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T07:26:35.384Z"
  updated_by: "CODER"
  note: "verified-202612170718-ERHRS6"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T07:26:05.650Z"
  updated_by: "EVALUATOR"
  note: "Reviewed authored comparison and first-mismatch detection across all three paths."
  evaluated_sha: "efc016af165c5147c530e8c9f154ef405a9f60b8"
  blueprint_digest: "0eb96d121e91bec5a18221d943c824cda327dd608716ba610dc5cdd36acf0584"
  evidence_refs:
    - ".agentplane/tasks/202612170718-ERHRS6/README.md"
    - ".agentplane/tasks/202612170718-ERHRS6/quality/20261217-072605650-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170718-ERHRS6/quality/20261217-072605650-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170718-ERHRS6/quality/20261217-072605650-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170718-ERHRS6/blueprint/resolved-snapshot.json"
    - "Desktop locked release audit, eight semantic replay tests, provenance scan, and reviewed staged paths"
  findings:
    - "CPU comparison uses an independent pixel compositor and pins observations. The audit explicitly records the old reload coverage issue for the projection task."
commit:
  hash: "374fae0ecf1cbb72bc6174cf33c4bcf16cfdc9b7"
  message: "🧩 ERHRS6 task: record battlefield audit verification"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612170718-ERHRS6. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-17T07:18:47.762Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T07:25:51.559Z"
    author: "CODER"
    state: "ok"
    note: "Locked offline scheduler replay tests (8), audit unit test, release desktop audit, public provenance (385 paths), and diff checks passed. The audit compared 120 observations, 8,601,600 shared and 11,673,600 extra samples, traced 12 scroll observations and one each for panel, restore and reload, and detected all five injected faults."
  -
    type: "verify"
    at: "2026-12-17T07:26:17.362Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612170718-ERHRS6"
  -
    type: "verify"
    at: "2026-12-17T07:26:35.384Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612170718-ERHRS6"
  -
    type: "status"
    at: "2026-12-17T07:26:35.516Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612170718-ERHRS6. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-17T07:26:35.517Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 01. Pin publications across independent Classic and Extended histories and exercise the software and GPU oracles, transition coverage counters and mutation detection."
sections:
  Summary: "Refactoring 04 block 01. Pin publications across independent Classic and Extended histories and exercise the software and GPU oracles, transition coverage counters and mutation detection."
  Scope: "examples/render_audit.rs and examples/render_audit, test-support scheduler and independent software reference, rendering audit docs and public provenance inventory. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Require 120 observations from both histories with actual scroll, panel, in-memory restore and reload. Compare logical camera, display tick, events and replay. Compare Classic RGBA and unfiltered aligned world pixels and HUD. Test mutations for omission, phase shift, tile priority, camera origin and an extra stale tile. Record justified radar and terrain baseline changes separately."
  Verify Steps: |-
    Require 120 observations from both histories with actual scroll, panel, in-memory restore and reload. Compare logical camera, display tick, events and replay. Compare Classic RGBA and unfiltered aligned world pixels and HUD. Test mutations for omission, phase shift, tile priority, camera origin and an extra stale tile. Record justified radar and terrain baseline changes separately.

    - `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
    - `cargo test --locked --offline --features graphical,test-support --example render_audit`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: |-
    Command: cargo test --locked --offline -p openburseg --lib scheduler::replay_tests
    Result: pass
    Evidence: 8 tests. Scope: semantic and published replay.

    Command: cargo test --locked --offline --features graphical,test-support --example render_audit
    Result: pass
    Evidence: readback channel and coordinate check. Scope: audit unit tests.

    Command: cargo run --locked --offline --release --features graphical,test-support --example render_audit
    Result: pass
    Evidence: 120 observations, 8,601,600 shared and 11,673,600 extra samples, five detected faults. Scope: desktop GPU parity, Classic transfer and indexed layers, HUD, screen boundaries, and effects.

    Command: python3 -B tools/provenance.py public
    Result: pass
    Evidence: 385 source paths. Scope: source inventory including all examples.

    Command: git diff --check and git diff --cached --check
    Result: pass
    Evidence: implementation diff and staged patch reviewed. Scope: intended task paths and data boundary.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T07:26:17.362Z — VERIFY — ok

    By: CODER

    Note: verified-202612170718-ERHRS6
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:26:05.218Z, excerpt_hash=sha256:86cab2526c5c2d04ffcc6ba3a16469145b3fa6a0e5ac37ebc5a0918aae165de1

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-ERHRS6/blueprint/resolved-snapshot.json
    - old_digest: 0eb96d121e91bec5a18221d943c824cda327dd608716ba610dc5cdd36acf0584
    - current_digest: 0eb96d121e91bec5a18221d943c824cda327dd608716ba610dc5cdd36acf0584
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170718-ERHRS6

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170718-ERHRS6 --result verified-202612170718-ERHRS6 --commit efc016af165c5147c530e8c9f154ef405a9f60b8
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-17T07:26:35.384Z — VERIFY — ok

    By: CODER

    Note: verified-202612170718-ERHRS6
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:26:17.412Z, excerpt_hash=sha256:86cab2526c5c2d04ffcc6ba3a16469145b3fa6a0e5ac37ebc5a0918aae165de1

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-ERHRS6/blueprint/resolved-snapshot.json
    - old_digest: 0eb96d121e91bec5a18221d943c824cda327dd608716ba610dc5cdd36acf0584
    - current_digest: 0eb96d121e91bec5a18221d943c824cda327dd608716ba610dc5cdd36acf0584
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170718-ERHRS6

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170718-ERHRS6 --result verified-202612170718-ERHRS6 --commit 374fae0ecf1cbb72bc6174cf33c4bcf16cfdc9b7
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "The first unpadded audit run after reload diverged at observation 82, Extended world color, world location (567, 615). The baseline coverage request can retain the previous camera across a 36-pixel move. The aligned comparison uses two cells of overscan until block 04 fixes ordinary capture and tests reload without overscan. Expanded per-family and window qualification are covered by blocks 06 and 08."
extensions:
  implementation_commit:
    hash: "efc016af165c5147c530e8c9f154ef405a9f60b8"
    message: "✨ ERHRS6 code: compare all battlefield rendering paths"
id_source: "generated"
---
## Summary

Refactoring 04 block 01. Pin publications across independent Classic and Extended histories and exercise the software and GPU oracles, transition coverage counters and mutation detection.

## Scope

examples/render_audit.rs and examples/render_audit, test-support scheduler and independent software reference, rendering audit docs and public provenance inventory. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Require 120 observations from both histories with actual scroll, panel, in-memory restore and reload. Compare logical camera, display tick, events and replay. Compare Classic RGBA and unfiltered aligned world pixels and HUD. Test mutations for omission, phase shift, tile priority, camera origin and an extra stale tile. Record justified radar and terrain baseline changes separately.

## Verify Steps

Require 120 observations from both histories with actual scroll, panel, in-memory restore and reload. Compare logical camera, display tick, events and replay. Compare Classic RGBA and unfiltered aligned world pixels and HUD. Test mutations for omission, phase shift, tile priority, camera origin and an extra stale tile. Record justified radar and terrain baseline changes separately.

- `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
- `cargo test --locked --offline --features graphical,test-support --example render_audit`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Command: cargo test --locked --offline -p openburseg --lib scheduler::replay_tests
Result: pass
Evidence: 8 tests. Scope: semantic and published replay.

Command: cargo test --locked --offline --features graphical,test-support --example render_audit
Result: pass
Evidence: readback channel and coordinate check. Scope: audit unit tests.

Command: cargo run --locked --offline --release --features graphical,test-support --example render_audit
Result: pass
Evidence: 120 observations, 8,601,600 shared and 11,673,600 extra samples, five detected faults. Scope: desktop GPU parity, Classic transfer and indexed layers, HUD, screen boundaries, and effects.

Command: python3 -B tools/provenance.py public
Result: pass
Evidence: 385 source paths. Scope: source inventory including all examples.

Command: git diff --check and git diff --cached --check
Result: pass
Evidence: implementation diff and staged patch reviewed. Scope: intended task paths and data boundary.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T07:26:17.362Z — VERIFY — ok

By: CODER

Note: verified-202612170718-ERHRS6
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:26:05.218Z, excerpt_hash=sha256:86cab2526c5c2d04ffcc6ba3a16469145b3fa6a0e5ac37ebc5a0918aae165de1

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-ERHRS6/blueprint/resolved-snapshot.json
- old_digest: 0eb96d121e91bec5a18221d943c824cda327dd608716ba610dc5cdd36acf0584
- current_digest: 0eb96d121e91bec5a18221d943c824cda327dd608716ba610dc5cdd36acf0584
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170718-ERHRS6

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170718-ERHRS6 --result verified-202612170718-ERHRS6 --commit efc016af165c5147c530e8c9f154ef405a9f60b8
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-17T07:26:35.384Z — VERIFY — ok

By: CODER

Note: verified-202612170718-ERHRS6
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:26:17.412Z, excerpt_hash=sha256:86cab2526c5c2d04ffcc6ba3a16469145b3fa6a0e5ac37ebc5a0918aae165de1

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-ERHRS6/blueprint/resolved-snapshot.json
- old_digest: 0eb96d121e91bec5a18221d943c824cda327dd608716ba610dc5cdd36acf0584
- current_digest: 0eb96d121e91bec5a18221d943c824cda327dd608716ba610dc5cdd36acf0584
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170718-ERHRS6

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170718-ERHRS6 --result verified-202612170718-ERHRS6 --commit 374fae0ecf1cbb72bc6174cf33c4bcf16cfdc9b7
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files.

## Findings

The first unpadded audit run after reload diverged at observation 82, Extended world color, world location (567, 615). The baseline coverage request can retain the previous camera across a 36-pixel move. The aligned comparison uses two cells of overscan until block 04 fixes ordinary capture and tests reload without overscan. Expanded per-family and window qualification are covered by blocks 06 and 08.
