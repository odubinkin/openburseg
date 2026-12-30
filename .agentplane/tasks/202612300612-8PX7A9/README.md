---
id: "202612300612-8PX7A9"
title: "Restore source quality checks and manual CI runs"
result_summary: "Resolved 34 source violations and enabled manual Source quality runs."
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
  updated_at: "2026-12-30T06:13:23.181Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T06:18:30.190Z"
  updated_by: "CODER"
  note: "verified-202612300612-8PX7A9"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T06:18:29.599Z"
  updated_by: "EVALUATOR"
  note: "All 34 local findings resolved without changing gameplay or reducing validation. Manual dispatch is additive."
  evaluated_sha: "8ee659320569a92e82778601b1f9ab799745b9b1"
  blueprint_digest: "1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1"
  evidence_refs:
    - ".agentplane/tasks/202612300612-8PX7A9/README.md"
    - ".agentplane/tasks/202612300612-8PX7A9/quality/20261230-061829599-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300612-8PX7A9/quality/20261230-061829599-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300612-8PX7A9/quality/20261230-061829599-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300612-8PX7A9/blueprint/resolved-snapshot.json"
    - "8ee6593"
    - "target/coverage/public/summary.txt"
    - "cargo run --locked --target-dir target/source-check -p openburseg-source-check"
  findings:
    - "All 21 parity test bodies matched the original. Five moved tests passed including asset cases. Public coverage, browser checks and documentation passed."
commit:
  hash: "8ee659320569a92e82778601b1f9ab799745b9b1"
  message: "🛠️ 8PX7A9 code: restore source quality checks and enable manual CI dispatch"
comments:
  -
    author: "CODER"
    body: "Start: Repair the source validator failures confirmed by GitHub Actions and provide manual dispatch."
  -
    author: "CODER"
    body: "Verified: Source quality passes locally with all browser, coverage, Rustdoc and aircraft checks."
events:
  -
    type: "status"
    at: "2026-12-30T06:13:23.606Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Repair the source validator failures confirmed by GitHub Actions and provide manual dispatch."
  -
    type: "verify"
    at: "2026-12-30T06:18:17.239Z"
    author: "CODER"
    state: "ok"
    note: "Zero source-check violations. YAML triggers validated, 953 Rust tests passed, Chromium checks and Rustdoc passed. All five aircraft regressions passed with local assets."
  -
    type: "verify"
    at: "2026-12-30T06:18:22.567Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300612-8PX7A9"
  -
    type: "verify"
    at: "2026-12-30T06:18:30.190Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300612-8PX7A9"
  -
    type: "status"
    at: "2026-12-30T06:18:36.988Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Source quality passes locally with all browser, coverage, Rustdoc and aircraft checks."
doc_version: 3
doc_updated_at: "2026-12-30T06:18:36.989Z"
doc_updated_by: "CODER"
description: "Resolve 34 source validator findings, diagnose Actions and enable manual quality checks."
sections:
  Summary: |-
    Restore source quality checks and manual CI runs

    Resolve 34 source validator findings, diagnose Actions and enable manual quality checks.
  Scope: |-
    - In scope: Resolve 34 source validator findings, diagnose Actions and enable manual quality checks.
    - Out of scope: unrelated refactors not required for "Restore source quality checks and manual CI runs".
  Plan: "Inspect failed Actions logs, split parity tests and shorten redundant visibility documentation, complete Rustdoc, enable manual dispatch, and validate locally."
  Verify Steps: |-
    1. Run cargo run --locked --target-dir target/source-check -p openburseg-source-check and expect zero violations.
    2. Check workflow YAML for push, pull_request and workflow_dispatch and run git diff --check.
    3. Run public browser coverage and the CI documentation build. Record environmental limits and test results.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T06:18:17.239Z — VERIFY — ok

    By: CODER

    Note: Zero source-check violations. YAML triggers validated, 953 Rust tests passed, Chromium checks and Rustdoc passed. All five aircraft regressions passed with local assets.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:18:16.432Z, excerpt_hash=sha256:a3b01bc1664b6b3f9f664f19d9c9a1e151e4e8e9a4c337f22ef8d3528ef7a1fe

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300612-8PX7A9/blueprint/resolved-snapshot.json
    - old_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
    - current_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300612-8PX7A9

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300612-8PX7A9
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T06:18:22.567Z — VERIFY — ok

    By: CODER

    Note: verified-202612300612-8PX7A9
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:18:17.362Z, excerpt_hash=sha256:a3b01bc1664b6b3f9f664f19d9c9a1e151e4e8e9a4c337f22ef8d3528ef7a1fe

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300612-8PX7A9/blueprint/resolved-snapshot.json
    - old_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
    - current_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300612-8PX7A9

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300612-8PX7A9 --result verified-202612300612-8PX7A9 --commit 8ee659320569a92e82778601b1f9ab799745b9b1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T06:18:30.190Z — VERIFY — ok

    By: CODER

    Note: verified-202612300612-8PX7A9
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:18:22.642Z, excerpt_hash=sha256:a3b01bc1664b6b3f9f664f19d9c9a1e151e4e8e9a4c337f22ef8d3528ef7a1fe

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300612-8PX7A9/blueprint/resolved-snapshot.json
    - old_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
    - current_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300612-8PX7A9

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300612-8PX7A9 --result verified-202612300612-8PX7A9 --commit 8ee659320569a92e82778601b1f9ab799745b9b1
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
    GitHub Actions run 52687224201 started on push and failed with 47 findings. The current checkout had 34. Manual dispatch becomes available once the workflow reaches main. No remote writes performed. Existing dead_code warnings remain in renderer builds.
    - Command: cargo run --locked --target-dir target/source-check -p openburseg-source-check
      Result: pass. Evidence: 1607 paths, zero findings. Scope: layout and documentation.
    - Command: git diff HEAD^ HEAD --check
      Result: pass. Evidence: no whitespace errors. Scope: nine changed files. Ruby YAML parsing confirmed push, pull_request and workflow_dispatch.
    - Command: cargo test --locked -p openburseg --lib network_tests::parity::aircraft:: -- --include-ignored
      Result: pass. Evidence: 5 passed. Scope: moved tests including stock assets.
    - Command: python3 tools/test_coverage.py public --browser
      Result: pass. Evidence: 953 Rust tests passed, 85.5509% line coverage, both browser inventories and Chromium checks passed. Scope: public CI suite on macOS.
    - Command: RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --locked --workspace --all-features --no-deps --document-private-items
      Result: pass. Evidence: documentation generated. Scope: workspace.
id_source: "generated"
---
## Summary

Restore source quality checks and manual CI runs

Resolve 34 source validator findings, diagnose Actions and enable manual quality checks.

## Scope

- In scope: Resolve 34 source validator findings, diagnose Actions and enable manual quality checks.
- Out of scope: unrelated refactors not required for "Restore source quality checks and manual CI runs".

## Plan

Inspect failed Actions logs, split parity tests and shorten redundant visibility documentation, complete Rustdoc, enable manual dispatch, and validate locally.

## Verify Steps

1. Run cargo run --locked --target-dir target/source-check -p openburseg-source-check and expect zero violations.
2. Check workflow YAML for push, pull_request and workflow_dispatch and run git diff --check.
3. Run public browser coverage and the CI documentation build. Record environmental limits and test results.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T06:18:17.239Z — VERIFY — ok

By: CODER

Note: Zero source-check violations. YAML triggers validated, 953 Rust tests passed, Chromium checks and Rustdoc passed. All five aircraft regressions passed with local assets.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:18:16.432Z, excerpt_hash=sha256:a3b01bc1664b6b3f9f664f19d9c9a1e151e4e8e9a4c337f22ef8d3528ef7a1fe

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300612-8PX7A9/blueprint/resolved-snapshot.json
- old_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
- current_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300612-8PX7A9

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300612-8PX7A9
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T06:18:22.567Z — VERIFY — ok

By: CODER

Note: verified-202612300612-8PX7A9
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:18:17.362Z, excerpt_hash=sha256:a3b01bc1664b6b3f9f664f19d9c9a1e151e4e8e9a4c337f22ef8d3528ef7a1fe

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300612-8PX7A9/blueprint/resolved-snapshot.json
- old_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
- current_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300612-8PX7A9

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300612-8PX7A9 --result verified-202612300612-8PX7A9 --commit 8ee659320569a92e82778601b1f9ab799745b9b1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T06:18:30.190Z — VERIFY — ok

By: CODER

Note: verified-202612300612-8PX7A9
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T06:18:22.642Z, excerpt_hash=sha256:a3b01bc1664b6b3f9f664f19d9c9a1e151e4e8e9a4c337f22ef8d3528ef7a1fe

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300612-8PX7A9/blueprint/resolved-snapshot.json
- old_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
- current_digest: 1fdeaa59aa26742fe2202b9b00b65f7e73f0c796334518543f778baef354c1a1
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300612-8PX7A9

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300612-8PX7A9 --result verified-202612300612-8PX7A9 --commit 8ee659320569a92e82778601b1f9ab799745b9b1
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

GitHub Actions run 52687224201 started on push and failed with 47 findings. The current checkout had 34. Manual dispatch becomes available once the workflow reaches main. No remote writes performed. Existing dead_code warnings remain in renderer builds.
- Command: cargo run --locked --target-dir target/source-check -p openburseg-source-check
  Result: pass. Evidence: 1607 paths, zero findings. Scope: layout and documentation.
- Command: git diff HEAD^ HEAD --check
  Result: pass. Evidence: no whitespace errors. Scope: nine changed files. Ruby YAML parsing confirmed push, pull_request and workflow_dispatch.
- Command: cargo test --locked -p openburseg --lib network_tests::parity::aircraft:: -- --include-ignored
  Result: pass. Evidence: 5 passed. Scope: moved tests including stock assets.
- Command: python3 tools/test_coverage.py public --browser
  Result: pass. Evidence: 953 Rust tests passed, 85.5509% line coverage, both browser inventories and Chromium checks passed. Scope: public CI suite on macOS.
- Command: RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --locked --workspace --all-features --no-deps --document-private-items
  Result: pass. Evidence: documentation generated. Scope: workspace.
