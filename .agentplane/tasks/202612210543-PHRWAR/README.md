---
id: "202612210543-PHRWAR"
title: "Fix Rust source documentation CI violations"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 7
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and require zero source-check violations."
  - "Run `git diff --check` and inspect the patch to confirm both Rust files change only in documentation comments."
plan_approval:
  state: "approved"
  updated_at: "2026-12-21T05:43:36.289Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-21T05:44:15.670Z"
  updated_by: "CODER"
  note: "Offline CI source-check passed with zero violations across 1106 project paths. Git diff --check passed and patch inspection confirmed documentation-only Rust changes."
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
events:
  -
    type: "status"
    at: "2026-12-21T05:43:42.316Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-21T05:44:15.670Z"
    author: "CODER"
    state: "ok"
    note: "Offline CI source-check passed with zero violations across 1106 project paths. Git diff --check passed and patch inspection confirmed documentation-only Rust changes."
doc_version: 3
doc_updated_at: "2026-12-21T05:44:15.729Z"
doc_updated_by: "CODER"
description: "Document WaveOut pause and restart parameters and results and the own-base attack preference result."
sections:
  Summary: "Resolve the five Rust documentation violations reported by the source-quality CI job."
  Scope: "Update documentation comments for waveOutPause and waveOutRestart in src/bin/audio_output/desktop/windows.rs and attack_own_base in src/bin/host/settings.rs."
  Plan: "Add the five missing documentation entries in the two reported Rust files. Verify with the offline CI source checker and git diff --check."
  Verify Steps: |-
    1. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and require zero violations.
    2. Run `git diff --check` and inspect the patch to confirm both Rust files change only in documentation comments.
  Verification: |-
    - Command: `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`
      Result: pass.
      Evidence: exit 0; checked 1106 project paths, including 291 production and 96 test-only Rust files.
      Scope: repository-wide source quality.
    - Command: `git diff --check` and `git diff -- src/bin/audio_output/desktop/windows.rs src/bin/host/settings.rs`
      Result: pass.
      Evidence: no whitespace errors; the Rust patch changes only documentation comments.
      Scope: the two modified Rust files.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-21T05:44:15.670Z — VERIFY — ok

    By: CODER

    Note: Offline CI source-check passed with zero violations across 1106 project paths. Git diff --check passed and patch inspection confirmed documentation-only Rust changes.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T05:44:12.500Z, excerpt_hash=sha256:ea2aa1cbaa4818174ad83d0e37711d11d9dade943bcd3d6890e661d381db8ca5

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612210543-PHRWAR/blueprint/resolved-snapshot.json
    - old_digest: 24a9cc2c9989f22778f91b7665eebc1dfe97b7f72b8f15b42706659b55e5845e
    - current_digest: 24a9cc2c9989f22778f91b7665eebc1dfe97b7f72b8f15b42706659b55e5845e
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612210543-PHRWAR

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612210543-PHRWAR
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the task's documentation comment changes."
  Findings: "The source checker reports two missing parameter descriptions and three missing return descriptions."
id_source: "generated"
---
## Summary

Resolve the five Rust documentation violations reported by the source-quality CI job.

## Scope

Update documentation comments for waveOutPause and waveOutRestart in src/bin/audio_output/desktop/windows.rs and attack_own_base in src/bin/host/settings.rs.

## Plan

Add the five missing documentation entries in the two reported Rust files. Verify with the offline CI source checker and git diff --check.

## Verify Steps

1. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and require zero violations.
2. Run `git diff --check` and inspect the patch to confirm both Rust files change only in documentation comments.

## Verification

- Command: `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`
  Result: pass.
  Evidence: exit 0; checked 1106 project paths, including 291 production and 96 test-only Rust files.
  Scope: repository-wide source quality.
- Command: `git diff --check` and `git diff -- src/bin/audio_output/desktop/windows.rs src/bin/host/settings.rs`
  Result: pass.
  Evidence: no whitespace errors; the Rust patch changes only documentation comments.
  Scope: the two modified Rust files.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-21T05:44:15.670Z — VERIFY — ok

By: CODER

Note: Offline CI source-check passed with zero violations across 1106 project paths. Git diff --check passed and patch inspection confirmed documentation-only Rust changes.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T05:44:12.500Z, excerpt_hash=sha256:ea2aa1cbaa4818174ad83d0e37711d11d9dade943bcd3d6890e661d381db8ca5

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612210543-PHRWAR/blueprint/resolved-snapshot.json
- old_digest: 24a9cc2c9989f22778f91b7665eebc1dfe97b7f72b8f15b42706659b55e5845e
- current_digest: 24a9cc2c9989f22778f91b7665eebc1dfe97b7f72b8f15b42706659b55e5845e
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612210543-PHRWAR

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612210543-PHRWAR
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the task's documentation comment changes.

## Findings

The source checker reports two missing parameter descriptions and three missing return descriptions.
