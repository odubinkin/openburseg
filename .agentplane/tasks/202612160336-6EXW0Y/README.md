---
id: "202612160336-6EXW0Y"
title: "Fix the capture coverage exclusion in public CI"
result_summary: "verified-202612160336-6EXW0Y"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo run --locked --offline -p openburseg-source-check"
  - "git diff --check"
  - "python3 tools/test_coverage.py public --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T03:36:33.025Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T03:39:13.862Z"
  updated_by: "CODER"
  note: "verified-202612160336-6EXW0Y"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T03:38:59.989Z"
  updated_by: "EVALUATOR"
  note: "The capture coverage exclusion is restricted to the unreachable error return, and public coverage reports completed on Linux and macOS."
  evaluated_sha: "6769e5dda315dfd1b560819a3d4a9823dfbc6144"
  blueprint_digest: "1567d9e14dd9ed420cf9832495ee0a895b969ae1e21b4aa2f621e5e5c116ab41"
  evidence_refs:
    - ".agentplane/tasks/202612160336-6EXW0Y/README.md"
    - ".agentplane/tasks/202612160336-6EXW0Y/quality/20261216-033859989-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160336-6EXW0Y/quality/20261216-033859989-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160336-6EXW0Y/quality/20261216-033859989-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160336-6EXW0Y/blueprint/resolved-snapshot.json"
    - "src/world/construction/lifecycle.rs:699"
    - "target/coverage/capture-linux-public.log"
    - "target/coverage/capture-public.log"
    - "Source layout and Rustdoc checks and git diff --check passed."
  findings:
    - "Reviewed the capture diff. The explicit error return preserves propagation, and both LCOV reports count the call while recording zero hits on the excluded return."
commit:
  hash: "c450d8dbdfc8945ee68a13fbec4fca935ff38bcf"
  message: "🧩 6EXW0Y task: record coverage verification and quality review"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612160336-6EXW0Y. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-16T03:36:38.642Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T03:38:41.296Z"
    author: "CODER"
    state: "ok"
    note: "Public offline coverage completed on Linux and macOS. Both LCOV reports count 11 hits on the capture call and zero on the excluded error return. Source check and git diff --check passed."
  -
    type: "verify"
    at: "2026-12-16T03:39:13.862Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612160336-6EXW0Y"
  -
    type: "status"
    at: "2026-12-16T03:39:13.997Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612160336-6EXW0Y. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-16T03:39:13.997Z"
doc_updated_by: "CODER"
description: "Separate the building capture reveal error return from the successful call so LLVM coverage can count the call consistently while retaining the unreachable error return exclusion."
sections:
  Summary: "Fix the coverage reporting failure after a successful building capture."
  Scope: "Change the error propagation and exclusion placement in src/world/construction/lifecycle.rs. Keep the coverage checker strict and preserve capture behavior."
  Plan: "Split the capture reveal error return from the successful call, retain the justified exclusion on the error return, and verify public coverage and source quality offline."
  Verify Steps: |-
    1. Run `python3 tools/test_coverage.py public --offline` and confirm it writes the public coverage report without rejecting the capture exclusion.
    2. Run `cargo run --locked --offline -p openburseg-source-check` and verify source layout and Rustdoc checks pass.
    3. Run `git diff --check` to detect patch whitespace errors.
  Verification: |-
    Pending execution.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T03:38:41.296Z — VERIFY — ok

    By: CODER

    Note: Public offline coverage completed on Linux and macOS. Both LCOV reports count 11 hits on the capture call and zero on the excluded error return. Source check and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:38:41.046Z, excerpt_hash=sha256:cb9799012e0dbd20cd6620e0fcabaa73d02b8a04737cc811e5fe346b081632b0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160336-6EXW0Y/blueprint/resolved-snapshot.json
    - old_digest: 1567d9e14dd9ed420cf9832495ee0a895b969ae1e21b4aa2f621e5e5c116ab41
    - current_digest: 1567d9e14dd9ed420cf9832495ee0a895b969ae1e21b4aa2f621e5e5c116ab41
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160336-6EXW0Y

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160336-6EXW0Y
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T03:39:13.862Z — VERIFY — ok

    By: CODER

    Note: verified-202612160336-6EXW0Y
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:38:41.349Z, excerpt_hash=sha256:cb9799012e0dbd20cd6620e0fcabaa73d02b8a04737cc811e5fe346b081632b0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160336-6EXW0Y/blueprint/resolved-snapshot.json
    - old_digest: 1567d9e14dd9ed420cf9832495ee0a895b969ae1e21b4aa2f621e5e5c116ab41
    - current_digest: 1567d9e14dd9ed420cf9832495ee0a895b969ae1e21b4aa2f621e5e5c116ab41
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160336-6EXW0Y

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612160336-6EXW0Y --result verified-202612160336-6EXW0Y --commit c450d8dbdfc8945ee68a13fbec4fca935ff38bcf
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped source change to restore the previous capture expression and marker."
  Findings: |-
    Linux CI counted the marked question-mark line as covered. The previous macOS report assigned it zero hits. Both fresh reports count 11 hits on the capture call at line 703 and zero on the error return at line 704.

    - Command: `python3 tools/test_coverage.py public --offline` in the cached Linux container with the network disabled and empty asset and ROM mounts.
      Result: pass. Evidence: 672 tests passed, 85.9815% line coverage, and 333 excluded lines. Scope: public Linux suite and coverage report.
    - Command: `LLVM_COV="$(xcrun --find llvm-cov)" LLVM_PROFDATA="$(xcrun --find llvm-profdata)" python3 tools/test_coverage.py public --offline`.
      Result: pass. Evidence: 676 tests passed and 86.1032% line coverage. Scope: public macOS suite and coverage report. The first invocation lacked LLVM tools on PATH, so the successful retry used the installed Apple LLVM tools.
    - Command: `cargo run --locked --offline -p openburseg-source-check`.
      Result: pass. Evidence: checked 408 project paths, including 228 production Rust files. Scope: source layout and Rustdoc.
    - Command: `git diff --check`.
      Result: pass. Evidence: no diagnostics. Scope: patch whitespace.
extensions:
  implementation_commit:
    hash: "6769e5dda315dfd1b560819a3d4a9823dfbc6144"
    message: "🧩 6EXW0Y code: isolate the capture coverage exclusion"
id_source: "generated"
---
## Summary

Fix the coverage reporting failure after a successful building capture.

## Scope

Change the error propagation and exclusion placement in src/world/construction/lifecycle.rs. Keep the coverage checker strict and preserve capture behavior.

## Plan

Split the capture reveal error return from the successful call, retain the justified exclusion on the error return, and verify public coverage and source quality offline.

## Verify Steps

1. Run `python3 tools/test_coverage.py public --offline` and confirm it writes the public coverage report without rejecting the capture exclusion.
2. Run `cargo run --locked --offline -p openburseg-source-check` and verify source layout and Rustdoc checks pass.
3. Run `git diff --check` to detect patch whitespace errors.

## Verification

Pending execution.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T03:38:41.296Z — VERIFY — ok

By: CODER

Note: Public offline coverage completed on Linux and macOS. Both LCOV reports count 11 hits on the capture call and zero on the excluded error return. Source check and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:38:41.046Z, excerpt_hash=sha256:cb9799012e0dbd20cd6620e0fcabaa73d02b8a04737cc811e5fe346b081632b0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160336-6EXW0Y/blueprint/resolved-snapshot.json
- old_digest: 1567d9e14dd9ed420cf9832495ee0a895b969ae1e21b4aa2f621e5e5c116ab41
- current_digest: 1567d9e14dd9ed420cf9832495ee0a895b969ae1e21b4aa2f621e5e5c116ab41
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160336-6EXW0Y

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160336-6EXW0Y
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T03:39:13.862Z — VERIFY — ok

By: CODER

Note: verified-202612160336-6EXW0Y
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T03:38:41.349Z, excerpt_hash=sha256:cb9799012e0dbd20cd6620e0fcabaa73d02b8a04737cc811e5fe346b081632b0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160336-6EXW0Y/blueprint/resolved-snapshot.json
- old_digest: 1567d9e14dd9ed420cf9832495ee0a895b969ae1e21b4aa2f621e5e5c116ab41
- current_digest: 1567d9e14dd9ed420cf9832495ee0a895b969ae1e21b4aa2f621e5e5c116ab41
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160336-6EXW0Y

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612160336-6EXW0Y --result verified-202612160336-6EXW0Y --commit c450d8dbdfc8945ee68a13fbec4fca935ff38bcf
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped source change to restore the previous capture expression and marker.

## Findings

Linux CI counted the marked question-mark line as covered. The previous macOS report assigned it zero hits. Both fresh reports count 11 hits on the capture call at line 703 and zero on the error return at line 704.

- Command: `python3 tools/test_coverage.py public --offline` in the cached Linux container with the network disabled and empty asset and ROM mounts.
  Result: pass. Evidence: 672 tests passed, 85.9815% line coverage, and 333 excluded lines. Scope: public Linux suite and coverage report.
- Command: `LLVM_COV="$(xcrun --find llvm-cov)" LLVM_PROFDATA="$(xcrun --find llvm-profdata)" python3 tools/test_coverage.py public --offline`.
  Result: pass. Evidence: 676 tests passed and 86.1032% line coverage. Scope: public macOS suite and coverage report. The first invocation lacked LLVM tools on PATH, so the successful retry used the installed Apple LLVM tools.
- Command: `cargo run --locked --offline -p openburseg-source-check`.
  Result: pass. Evidence: checked 408 project paths, including 228 production Rust files. Scope: source layout and Rustdoc.
- Command: `git diff --check`.
  Result: pass. Evidence: no diagnostics. Scope: patch whitespace.
