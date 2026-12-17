---
id: "202612171330-YBKA87"
title: "Restore Source quality CI"
result_summary: "verified-202612171330-YBKA87"
status: "DONE"
priority: "high"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser"
  - "RUSTDOCFLAGS=\"-D rustdoc::broken_intra_doc_links\" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items"
  - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T13:30:43.618Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T13:38:48.704Z"
  updated_by: "CODER"
  note: "verified-202612171330-YBKA87"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T13:38:29.503Z"
  updated_by: "EVALUATOR"
  note: "The reported Source quality failure is fixed and the documented local CI checks pass."
  evaluated_sha: "40d38259b1639f61828a771f8f231098f445b6da"
  blueprint_digest: "42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3"
  evidence_refs:
    - ".agentplane/tasks/202612171330-YBKA87/README.md"
    - ".agentplane/tasks/202612171330-YBKA87/quality/20261217-133829503-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171330-YBKA87/quality/20261217-133829503-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171330-YBKA87/quality/20261217-133829503-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171330-YBKA87/blueprint/resolved-snapshot.json"
    - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
    - "target/ci-public-YBKA87.log"
    - "target/ci-rustdoc-YBKA87.log"
  findings:
    - "The source checker reports zero violations. The diff adds Rustdoc and expands two enum variants to document their fields."
    - "All public Rust tests, Chromium smoke tests, coverage reports and strict workspace Rustdoc passed on macOS."
commit:
  hash: "75f9a93379f5b4fe2eb203822bc5408440c8cba9"
  message: "✅ YBKA87 task: record Source quality verification evidence"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612171330-YBKA87. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-17T13:30:48.514Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T13:38:10.609Z"
    author: "CODER"
    state: "ok"
    note: "Source quality, public tests, Chromium smoke checks, coverage artifact generation, and strict workspace Rustdoc all pass locally on macOS."
  -
    type: "verify"
    at: "2026-12-17T13:38:35.780Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612171330-YBKA87"
  -
    type: "verify"
    at: "2026-12-17T13:38:48.704Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612171330-YBKA87"
  -
    type: "status"
    at: "2026-12-17T13:38:48.901Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612171330-YBKA87. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-17T13:38:48.901Z"
doc_updated_by: "CODER"
description: "Complete missing Rustdoc reported by the Source quality workflow and verify the public checks."
sections:
  Summary: |-
    Restore Source quality CI

    Complete missing Rustdoc reported by the Source quality workflow and verify the public checks.
  Scope: |-
    - In scope: Complete missing Rustdoc reported by the Source quality workflow and verify the public checks.
    - Out of scope: unrelated refactors not required for "Restore Source quality CI".
  Plan: "Match the failing GitHub source-check step against the current checkout, document the flagged Rust APIs and internal helpers, run the public CI checks with cached dependencies, and record the results and commit."
  Verify Steps: |-
    1. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero source layout and Rustdoc violations.
    2. Run `CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser`. Expect all public native and browser checks to pass and both coverage summaries to be present.
    3. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items`. Expect successful workspace documentation generation with strict links.
    4. Run `git diff --check` and inspect the source diff. Expect only Rustdoc additions without whitespace errors.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T13:38:10.609Z — VERIFY — ok

    By: CODER

    Note: Source quality, public tests, Chromium smoke checks, coverage artifact generation, and strict workspace Rustdoc all pass locally on macOS.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:30:48.514Z, excerpt_hash=sha256:e7f82c7b00bf75bb3082c74a2a2ba50275b6d2996104d76b8131bbbb6abe5064

    Details:

    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass. Evidence: 1,002 project paths, 290 production Rust files and 95 test-only Rust files checked with zero violations. Scope: source layout and Rustdoc.

    Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser
    Result: pass. Evidence: 781 Rust tests and five provenance tests passed, Chromium smoke checks passed, and both public coverage summaries were generated at 86.7132% native line coverage. Scope: public data-free tests, release WebAssembly packaging and coverage artifacts on macOS.

    Command: RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
    Result: pass. Evidence: workspace documentation generated. Scope: strict intra-doc links.

    Command: git diff --check
    Result: pass. Evidence: reviewed 28 files and compared the source before and after removing Rustdoc, whitespace, and the two optional trailing enum field commas. Scope: source diff.

    GitHub Actions was not rerun. The attached run reported 471 violations, and every diagnostic shown in the attachment matched the local baseline by path and message. The current checkout initially reported 548 violations.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171330-YBKA87/blueprint/resolved-snapshot.json
    - old_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
    - current_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171330-YBKA87

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171330-YBKA87
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-17T13:38:35.780Z — VERIFY — ok

    By: CODER

    Note: verified-202612171330-YBKA87
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:38:10.699Z, excerpt_hash=sha256:e7f82c7b00bf75bb3082c74a2a2ba50275b6d2996104d76b8131bbbb6abe5064

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171330-YBKA87/blueprint/resolved-snapshot.json
    - old_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
    - current_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171330-YBKA87

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612171330-YBKA87 --result verified-202612171330-YBKA87 --commit 40d38259b1639f61828a771f8f231098f445b6da
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-17T13:38:48.704Z — VERIFY — ok

    By: CODER

    Note: verified-202612171330-YBKA87
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:38:36.326Z, excerpt_hash=sha256:e7f82c7b00bf75bb3082c74a2a2ba50275b6d2996104d76b8131bbbb6abe5064

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171330-YBKA87/blueprint/resolved-snapshot.json
    - old_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
    - current_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171330-YBKA87

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612171330-YBKA87 --result verified-202612171330-YBKA87 --commit 75f9a93379f5b4fe2eb203822bc5408440c8cba9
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
  Findings: ""
extensions:
  implementation_commit:
    hash: "40d38259b1639f61828a771f8f231098f445b6da"
    message: "📝 YBKA87 code: complete Rustdoc for Source quality CI"
id_source: "generated"
---
## Summary

Restore Source quality CI

Complete missing Rustdoc reported by the Source quality workflow and verify the public checks.

## Scope

- In scope: Complete missing Rustdoc reported by the Source quality workflow and verify the public checks.
- Out of scope: unrelated refactors not required for "Restore Source quality CI".

## Plan

Match the failing GitHub source-check step against the current checkout, document the flagged Rust APIs and internal helpers, run the public CI checks with cached dependencies, and record the results and commit.

## Verify Steps

1. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero source layout and Rustdoc violations.
2. Run `CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser`. Expect all public native and browser checks to pass and both coverage summaries to be present.
3. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items`. Expect successful workspace documentation generation with strict links.
4. Run `git diff --check` and inspect the source diff. Expect only Rustdoc additions without whitespace errors.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T13:38:10.609Z — VERIFY — ok

By: CODER

Note: Source quality, public tests, Chromium smoke checks, coverage artifact generation, and strict workspace Rustdoc all pass locally on macOS.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:30:48.514Z, excerpt_hash=sha256:e7f82c7b00bf75bb3082c74a2a2ba50275b6d2996104d76b8131bbbb6abe5064

Details:

Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
Result: pass. Evidence: 1,002 project paths, 290 production Rust files and 95 test-only Rust files checked with zero violations. Scope: source layout and Rustdoc.

Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser
Result: pass. Evidence: 781 Rust tests and five provenance tests passed, Chromium smoke checks passed, and both public coverage summaries were generated at 86.7132% native line coverage. Scope: public data-free tests, release WebAssembly packaging and coverage artifacts on macOS.

Command: RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
Result: pass. Evidence: workspace documentation generated. Scope: strict intra-doc links.

Command: git diff --check
Result: pass. Evidence: reviewed 28 files and compared the source before and after removing Rustdoc, whitespace, and the two optional trailing enum field commas. Scope: source diff.

GitHub Actions was not rerun. The attached run reported 471 violations, and every diagnostic shown in the attachment matched the local baseline by path and message. The current checkout initially reported 548 violations.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171330-YBKA87/blueprint/resolved-snapshot.json
- old_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
- current_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171330-YBKA87

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171330-YBKA87
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-17T13:38:35.780Z — VERIFY — ok

By: CODER

Note: verified-202612171330-YBKA87
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:38:10.699Z, excerpt_hash=sha256:e7f82c7b00bf75bb3082c74a2a2ba50275b6d2996104d76b8131bbbb6abe5064

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171330-YBKA87/blueprint/resolved-snapshot.json
- old_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
- current_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171330-YBKA87

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612171330-YBKA87 --result verified-202612171330-YBKA87 --commit 40d38259b1639f61828a771f8f231098f445b6da
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-17T13:38:48.704Z — VERIFY — ok

By: CODER

Note: verified-202612171330-YBKA87
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:38:36.326Z, excerpt_hash=sha256:e7f82c7b00bf75bb3082c74a2a2ba50275b6d2996104d76b8131bbbb6abe5064

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171330-YBKA87/blueprint/resolved-snapshot.json
- old_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
- current_digest: 42b363fc357c196ee94a64f5613fec286c43b9edf866370dc65c4f3d16e7a3e3
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171330-YBKA87

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612171330-YBKA87 --result verified-202612171330-YBKA87 --commit 75f9a93379f5b4fe2eb203822bc5408440c8cba9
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
