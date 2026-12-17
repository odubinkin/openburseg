---
id: "202612171350-8JVNWD"
title: "Integrate controls and set OpenBurseg 0.3.0"
result_summary: "Integrate controls into local main and verify OpenBurseg 0.3.0"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612171347-V0D340"
tags:
  - "code"
verify:
  - "CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser"
  - "RUSTDOCFLAGS=\"-D rustdoc::broken_intra_doc_links\" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items"
  - "cargo metadata --offline --locked --no-deps --format-version 1"
  - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
  - "git merge-base --is-ancestor controls main && git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T13:50:55.656Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T13:56:32.568Z"
  updated_by: "CODER"
  note: "Integrate controls into local main and verify OpenBurseg 0.3.0"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T13:56:22.395Z"
  updated_by: "EVALUATOR"
  note: "Local main includes the verified Modern controls and OpenBurseg 0.3.0."
  evaluated_sha: "4a642c27bfb177ef6d779e14c9fda15a04f6682b"
  blueprint_digest: "0cc3519937f664b89c2272d4912d2f8e5cb62f2ca978a82007fe2902172f6b2e"
  evidence_refs:
    - ".agentplane/tasks/202612171350-8JVNWD/README.md"
    - ".agentplane/tasks/202612171350-8JVNWD/quality/20261217-135622395-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171350-8JVNWD/quality/20261217-135622395-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171350-8JVNWD/quality/20261217-135622395-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171350-8JVNWD/blueprint/resolved-snapshot.json"
    - "4a642c27bfb177ef6d779e14c9fda15a04f6682b"
    - "target/8JVNWD-public.log"
    - "target/8JVNWD-rustdoc.log"
    - "target/8JVNWD-merge.log"
  findings:
    - "Version 0.3.0 matches Cargo metadata, the manifest and the lockfile."
    - "The unchanged CI commands passed locally and main advanced by fast-forward to the verified candidate."
commit:
  hash: "4a642c27bfb177ef6d779e14c9fda15a04f6682b"
  message: "📦 8JVNWD code: set OpenBurseg package version to 0.3.0"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Local main contains the Modern mouse changes and OpenBurseg 0.3.0. Public native tests, Chromium, coverage, and strict Rustdoc all passed on macOS."
events:
  -
    type: "status"
    at: "2026-12-17T13:52:21.297Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T13:56:13.872Z"
    author: "CODER"
    state: "ok"
    note: "OpenBurseg 0.3.0 passed the local Source quality checks and local main was fast-forwarded to the verified controls commit."
  -
    type: "verify"
    at: "2026-12-17T13:56:32.568Z"
    author: "CODER"
    state: "ok"
    note: "Integrate controls into local main and verify OpenBurseg 0.3.0"
  -
    type: "status"
    at: "2026-12-17T13:56:32.709Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Local main contains the Modern mouse changes and OpenBurseg 0.3.0. Public native tests, Chromium, coverage, and strict Rustdoc all passed on macOS."
doc_version: 3
doc_updated_at: "2026-12-17T13:56:32.709Z"
doc_updated_by: "CODER"
description: "Advance local main to the verified controls branch with the OpenBurseg package version set to 0.3.0."
sections:
  Summary: |-
    Integrate the controls work into local main at OpenBurseg 0.3.0.

    Version notes
    - Modern mouse controls support click selection, drag selection, group orders and right-click cancellation. The handedness setting swaps the mouse buttons. Classic controls remain available.
    - The live HUD displays the group size and selection markers, indicates radar coverage, and shows the command cursor while units are selected.
    - Source quality checks pass with the Rustdoc added to the display, audit and controls code.
  Scope: |-
    - In scope: Advance local main to the verified controls branch with the OpenBurseg package version set to 0.3.0.
    - Out of scope: unrelated refactors not required for "Integrate controls and set OpenBurseg 0.3.0".
  Plan: "Local version plan for OpenBurseg 0.3.0, with no tag or publication. Wait for the Modern mouse task, update the two Cargo version declarations, run the local Source quality workflow and check the integrated change notes. Fast-forward local main only once the version and checks pass."
  Verify Steps: |-
    1. Run `cargo metadata --offline --locked --no-deps --format-version 1`. Check that the openburseg package is 0.3.0 and the lockfile resolves with the same version.
    2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero violations.
    3. Run `CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser`. Expect public tests and Chromium smoke checks to pass and both coverage summaries to exist.
    4. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items`. Expect successful generation with strict intra-doc links.
    5. Run `git merge-base --is-ancestor controls main && git diff --check`. Confirm the verified controls changes are in local main, the package version is 0.3.0, and the working tree is clean at closure.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T13:56:13.872Z — VERIFY — ok

    By: CODER

    Note: OpenBurseg 0.3.0 passed the local Source quality checks and local main was fast-forwarded to the verified controls commit.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:52:21.297Z, excerpt_hash=sha256:8c4f58acfab4f087d8cc75f3c06190c1fa55c77dc81b6cb709e77ed5fb4ffa81

    Details:

    Command: cargo metadata --offline --locked --no-deps --format-version 1
    Result: pass. Evidence: the package, manifest and lockfile each report 0.3.0.

    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass. Evidence: 290 production and 95 test-only Rust files with zero violations.

    Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser
    Result: pass. Evidence: 781 Rust tests, five Python provenance tests, WebAssembly release packaging, Chromium smoke checks and both coverage summaries. Native line coverage was 86.7253%. Scope: public CI checks on macOS.

    Command: RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
    Result: pass. Evidence: workspace documentation generated with strict intra-doc links.

    Command: git merge --ff-only controls
    Result: pass. Evidence: main advanced from 91bb250 to 4a642c2. Git verified controls ancestry, clean whitespace and an empty working tree after merging. Publication scope: local main only.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171350-8JVNWD/blueprint/resolved-snapshot.json
    - old_digest: 0cc3519937f664b89c2272d4912d2f8e5cb62f2ca978a82007fe2902172f6b2e
    - current_digest: 0cc3519937f664b89c2272d4912d2f8e5cb62f2ca978a82007fe2902172f6b2e
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171350-8JVNWD

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171350-8JVNWD
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-17T13:56:32.568Z — VERIFY — ok

    By: CODER

    Note: Integrate controls into local main and verify OpenBurseg 0.3.0
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:56:13.942Z, excerpt_hash=sha256:8c4f58acfab4f087d8cc75f3c06190c1fa55c77dc81b6cb709e77ed5fb4ffa81

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171350-8JVNWD/blueprint/resolved-snapshot.json
    - old_digest: 0cc3519937f664b89c2272d4912d2f8e5cb62f2ca978a82007fe2902172f6b2e
    - current_digest: 0cc3519937f664b89c2272d4912d2f8e5cb62f2ca978a82007fe2902172f6b2e
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171350-8JVNWD

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612171350-8JVNWD --result verified-202612171350-8JVNWD --commit 9ddfc833cdecaff5c01dc83fa334647f16bc8f4a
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
id_source: "generated"
---
## Summary

Integrate the controls work into local main at OpenBurseg 0.3.0.

Version notes
- Modern mouse controls support click selection, drag selection, group orders and right-click cancellation. The handedness setting swaps the mouse buttons. Classic controls remain available.
- The live HUD displays the group size and selection markers, indicates radar coverage, and shows the command cursor while units are selected.
- Source quality checks pass with the Rustdoc added to the display, audit and controls code.

## Scope

- In scope: Advance local main to the verified controls branch with the OpenBurseg package version set to 0.3.0.
- Out of scope: unrelated refactors not required for "Integrate controls and set OpenBurseg 0.3.0".

## Plan

Local version plan for OpenBurseg 0.3.0, with no tag or publication. Wait for the Modern mouse task, update the two Cargo version declarations, run the local Source quality workflow and check the integrated change notes. Fast-forward local main only once the version and checks pass.

## Verify Steps

1. Run `cargo metadata --offline --locked --no-deps --format-version 1`. Check that the openburseg package is 0.3.0 and the lockfile resolves with the same version.
2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Expect zero violations.
3. Run `CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser`. Expect public tests and Chromium smoke checks to pass and both coverage summaries to exist.
4. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items`. Expect successful generation with strict intra-doc links.
5. Run `git merge-base --is-ancestor controls main && git diff --check`. Confirm the verified controls changes are in local main, the package version is 0.3.0, and the working tree is clean at closure.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T13:56:13.872Z — VERIFY — ok

By: CODER

Note: OpenBurseg 0.3.0 passed the local Source quality checks and local main was fast-forwarded to the verified controls commit.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:52:21.297Z, excerpt_hash=sha256:8c4f58acfab4f087d8cc75f3c06190c1fa55c77dc81b6cb709e77ed5fb4ffa81

Details:

Command: cargo metadata --offline --locked --no-deps --format-version 1
Result: pass. Evidence: the package, manifest and lockfile each report 0.3.0.

Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
Result: pass. Evidence: 290 production and 95 test-only Rust files with zero violations.

Command: CARGO_NET_OFFLINE=true python3 tools/test_coverage.py public --browser
Result: pass. Evidence: 781 Rust tests, five Python provenance tests, WebAssembly release packaging, Chromium smoke checks and both coverage summaries. Native line coverage was 86.7253%. Scope: public CI checks on macOS.

Command: RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --locked --workspace --all-features --no-deps --document-private-items
Result: pass. Evidence: workspace documentation generated with strict intra-doc links.

Command: git merge --ff-only controls
Result: pass. Evidence: main advanced from 91bb250 to 4a642c2. Git verified controls ancestry, clean whitespace and an empty working tree after merging. Publication scope: local main only.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171350-8JVNWD/blueprint/resolved-snapshot.json
- old_digest: 0cc3519937f664b89c2272d4912d2f8e5cb62f2ca978a82007fe2902172f6b2e
- current_digest: 0cc3519937f664b89c2272d4912d2f8e5cb62f2ca978a82007fe2902172f6b2e
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171350-8JVNWD

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171350-8JVNWD
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-17T13:56:32.568Z — VERIFY — ok

By: CODER

Note: Integrate controls into local main and verify OpenBurseg 0.3.0
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:56:13.942Z, excerpt_hash=sha256:8c4f58acfab4f087d8cc75f3c06190c1fa55c77dc81b6cb709e77ed5fb4ffa81

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171350-8JVNWD/blueprint/resolved-snapshot.json
- old_digest: 0cc3519937f664b89c2272d4912d2f8e5cb62f2ca978a82007fe2902172f6b2e
- current_digest: 0cc3519937f664b89c2272d4912d2f8e5cb62f2ca978a82007fe2902172f6b2e
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171350-8JVNWD

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612171350-8JVNWD --result verified-202612171350-8JVNWD --commit 9ddfc833cdecaff5c01dc83fa334647f16bc8f4a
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
