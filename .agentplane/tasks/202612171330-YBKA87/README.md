---
id: "202612171330-YBKA87"
title: "Restore Source quality CI"
status: "DOING"
priority: "high"
owner: "CODER"
revision: 6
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
  updated_at: "2026-12-17T13:38:10.609Z"
  updated_by: "CODER"
  note: "Source quality, public tests, Chromium smoke checks, coverage artifact generation, and strict workspace Rustdoc all pass locally on macOS."
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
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
doc_version: 3
doc_updated_at: "2026-12-17T13:38:10.699Z"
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

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: ""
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

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
