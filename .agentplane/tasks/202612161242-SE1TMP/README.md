---
id: "202612161242-SE1TMP"
title: "Repair public CI coverage and bump OpenBurseg to 0.2.0"
result_summary: "Repaired CI coverage, cache isolation and browser WASM linkage. Local Ubuntu CI passed at 0.1.0 and 0.2.0."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 17
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo run --locked --target-dir target/source-check -p openburseg-source-check"
  - "cargo fetch --locked"
  - "python3 tools/test_coverage.py public --browser"
  - "RUSTDOCFLAGS=\"-D rustdoc::broken_intra_doc_links\" cargo doc --locked --workspace --all-features --no-deps --document-private-items"
  - "cargo metadata --locked --no-deps --format-version 1"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T12:56:07.382Z"
  updated_by: "ORCHESTRATOR"
  note: "User confirmed the workflow and browser WASM import changes after reviewing both failures."
verification:
  state: "ok"
  updated_at: "2026-12-16T13:01:05.888Z"
  updated_by: "CODER"
  note: "Repaired CI coverage, cache isolation and browser WASM linkage. Local Ubuntu CI passed at 0.1.0 and 0.2.0."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T13:00:53.167Z"
  updated_by: "EVALUATOR"
  note: "The CI workflow passes in local Ubuntu x86_64 both before and after the scoped OpenBurseg 0.2.0 bump."
  evaluated_sha: "52c4e1c503584b0828becaadd22d6526930c1172"
  blueprint_digest: "a6f20446ae5569e973d82ee10724e5f901fe2ba2fa7d1e1b7ad126b1e8af35f9"
  evidence_refs:
    - ".agentplane/tasks/202612161242-SE1TMP/README.md"
    - ".agentplane/tasks/202612161242-SE1TMP/quality/20261216-130053167-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161242-SE1TMP/quality/20261216-130053167-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161242-SE1TMP/quality/20261216-130053167-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161242-SE1TMP/blueprint/resolved-snapshot.json"
    - "target/local-ci/linux-0.1.0-clean.log"
    - "target/local-ci/linux-0.2.0.log"
    - "target/local-ci/coverage-0.2.0/summary.json"
    - "ap doctor"
    - "node .agentplane/policy/check-routing.mjs"
  findings:
    - "The complete coverage validator passed with 242 valid exclusions and two stale Palace annotations removed. Browser WASM linked against explicit env imports and passed the Playwright smoke test with an isolated source-check cache."
    - "The application version alone changed in Cargo metadata and the version bump passed the repeated full suite."
commit:
  hash: "74e405efe3e27b2e6e4c778693b532747a9a096e"
  message: "🧩 SE1TMP task: preserve verification and review"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Repaired CI coverage, cache isolation and browser WASM linkage. Local Ubuntu CI passed at 0.1.0 and 0.2.0.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-16T12:43:31.591Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T13:00:31.665Z"
    author: "CODER"
    state: "ok"
    note: "Local Ubuntu x86_64 CI passed at both 0.1.0 and 0.2.0. Each run passed 721 Rust tests, the browser and WASM checks, and Rustdoc, with 88.1051% native line coverage and no covered exclusions."
  -
    type: "verify"
    at: "2026-12-16T13:01:05.888Z"
    author: "CODER"
    state: "ok"
    note: "Repaired CI coverage, cache isolation and browser WASM linkage. Local Ubuntu CI passed at 0.1.0 and 0.2.0."
  -
    type: "status"
    at: "2026-12-16T13:01:06.022Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Repaired CI coverage, cache isolation and browser WASM linkage. Local Ubuntu CI passed at 0.1.0 and 0.2.0.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-16T13:01:06.023Z"
doc_updated_by: "CODER"
description: "Correct stale source coverage exclusions, validate all public CI checks in local Linux, then bump the application version to 0.2.0 and verify it again."
sections:
  Summary: |-
    Repair public CI coverage and bump OpenBurseg to 0.2.0

    Correct stale source coverage exclusions, validate all public CI checks in local Linux, then bump the application version to 0.2.0 and verify it again.
  Scope: "Correct stale coverage exclusions in palace.rs. Give the CI source checker a build directory separate from the guarded browser cache and explicitly declare two existing browser host import blocks under the env module. Run the Source quality checks in local Ubuntu x86_64 before and after bumping the openburseg application package to 0.2.0. Close locally."
  Plan: "Remove the two stale Palace annotations and address the two additional failures found by the local CI replay. Separate the source checker build directory from the guarded browser cache. Declare browser host imports under their existing JavaScript env module. Run the locally reproducible workflow checks at 0.1.0 and repeat at 0.2.0. Record evidence and close locally."
  Verify Steps: |-
    1. From a clean guarded cache in local Ubuntu x86_64, run `cargo run --locked --target-dir target/source-check -p openburseg-source-check` and `cargo fetch --locked`. Expect the source check and locked dependency resolution to pass, leaving the guarded cache for the browser build.
    2. Install the workflow-pinned Playwright and Chromium shell. Run `python3 tools/test_coverage.py public --browser`. Expect every public test and browser check to pass, successful WASM linking, and two nonempty coverage summaries. LLVM must report no covered source line marked unreachable.
    3. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --locked --workspace --all-features --no-deps --document-private-items`. Expect a successful workspace documentation build.
    4. After checks 1–3 pass, bump the application version. Repeat the suite and run `cargo metadata --locked --no-deps --format-version 1`. Expect only the openburseg package version to become 0.2.0.
    5. Run `git diff --check` and confirm that changed paths match the approved scope.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T13:00:31.665Z — VERIFY — ok

    By: CODER

    Note: Local Ubuntu x86_64 CI passed at both 0.1.0 and 0.2.0. Each run passed 721 Rust tests, the browser and WASM checks, and Rustdoc, with 88.1051% native line coverage and no covered exclusions.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:59:13.889Z, excerpt_hash=sha256:278486c2f3db88f9d442ea110835ac7bfbdc7a463314b0ac5af1e988dc037ce1

    Details:

    - Command: `cargo run --locked --target-dir target/source-check -p openburseg-source-check` and `cargo fetch --locked`
      Result: pass. Evidence: the source checker validated 241 production and 93 test-only Rust files; Cargo resolved locked dependencies. Scope: source layout, Rustdoc structure, and build inputs.
    - Command: `python3 tools/test_coverage.py public --browser`
      Result: pass. Evidence: Playwright 1.66.0 and Chromium passed the data-free smoke tests, the WebAssembly release build linked, and both native coverage summaries were nonempty. Scope: public tests and coverage exclusions, WebAssembly packaging and browser asset selection.
    - Command: `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --locked --workspace --all-features --no-deps --document-private-items`
      Result: pass. Evidence: Rustdoc generated workspace documentation with broken intra-doc links treated as errors.
    - Command: `cargo metadata --locked --no-deps --format-version 1` and `git diff --check`
      Result: pass. Evidence: OpenBurseg reported 0.2.0, the two auxiliary packages reported 0.1.0, and Git detected no whitespace errors.

    Environment: local Docker, Ubuntu 24.04 x86_64, Rust 1.100.1, LLVM 23.1.5, Node.js 24.24.0. Executable workflow checks ran at 0.1.0 before the version change and at 0.2.0 afterward. The GitHub artifact upload was represented locally by verifying both files and copying them out of the container.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161242-SE1TMP/blueprint/resolved-snapshot.json
    - old_digest: a6f20446ae5569e973d82ee10724e5f901fe2ba2fa7d1e1b7ad126b1e8af35f9
    - current_digest: a6f20446ae5569e973d82ee10724e5f901fe2ba2fa7d1e1b7ad126b1e8af35f9
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161242-SE1TMP

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161242-SE1TMP
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T13:01:05.888Z — VERIFY — ok

    By: CODER

    Note: Repaired CI coverage, cache isolation and browser WASM linkage. Local Ubuntu CI passed at 0.1.0 and 0.2.0.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:00:31.721Z, excerpt_hash=sha256:278486c2f3db88f9d442ea110835ac7bfbdc7a463314b0ac5af1e988dc037ce1

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161242-SE1TMP/blueprint/resolved-snapshot.json
    - old_digest: a6f20446ae5569e973d82ee10724e5f901fe2ba2fa7d1e1b7ad126b1e8af35f9
    - current_digest: a6f20446ae5569e973d82ee10724e5f901fe2ba2fa7d1e1b7ad126b1e8af35f9
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161242-SE1TMP

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161242-SE1TMP --result verified-202612161242-SE1TMP --commit 74e405efe3e27b2e6e4c778693b532747a9a096e
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit to restore the source annotations, CI configuration, WASM declarations, and original application version together."
  Findings: "LLVM reported executed lines marked unreachable at src/world/palace.rs:407 and :436. Auditing all instrumented source after the first deletion found the second Palace line and no additional covered exclusions. The clean Linux replay then exposed an unmarked target/cargo from the source checker and seven unresolved JavaScript host symbols in the WASM link. Isolating the source checker output and declaring the existing env imports resolved both blockers."
extensions:
  implementation_commit:
    hash: "52c4e1c503584b0828becaadd22d6526930c1172"
    message: "🧩 SE1TMP code: repair public CI and bump OpenBurseg to 0.2.0"
id_source: "generated"
---
## Summary

Repair public CI coverage and bump OpenBurseg to 0.2.0

Correct stale source coverage exclusions, validate all public CI checks in local Linux, then bump the application version to 0.2.0 and verify it again.

## Scope

Correct stale coverage exclusions in palace.rs. Give the CI source checker a build directory separate from the guarded browser cache and explicitly declare two existing browser host import blocks under the env module. Run the Source quality checks in local Ubuntu x86_64 before and after bumping the openburseg application package to 0.2.0. Close locally.

## Plan

Remove the two stale Palace annotations and address the two additional failures found by the local CI replay. Separate the source checker build directory from the guarded browser cache. Declare browser host imports under their existing JavaScript env module. Run the locally reproducible workflow checks at 0.1.0 and repeat at 0.2.0. Record evidence and close locally.

## Verify Steps

1. From a clean guarded cache in local Ubuntu x86_64, run `cargo run --locked --target-dir target/source-check -p openburseg-source-check` and `cargo fetch --locked`. Expect the source check and locked dependency resolution to pass, leaving the guarded cache for the browser build.
2. Install the workflow-pinned Playwright and Chromium shell. Run `python3 tools/test_coverage.py public --browser`. Expect every public test and browser check to pass, successful WASM linking, and two nonempty coverage summaries. LLVM must report no covered source line marked unreachable.
3. Run `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --locked --workspace --all-features --no-deps --document-private-items`. Expect a successful workspace documentation build.
4. After checks 1–3 pass, bump the application version. Repeat the suite and run `cargo metadata --locked --no-deps --format-version 1`. Expect only the openburseg package version to become 0.2.0.
5. Run `git diff --check` and confirm that changed paths match the approved scope.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T13:00:31.665Z — VERIFY — ok

By: CODER

Note: Local Ubuntu x86_64 CI passed at both 0.1.0 and 0.2.0. Each run passed 721 Rust tests, the browser and WASM checks, and Rustdoc, with 88.1051% native line coverage and no covered exclusions.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:59:13.889Z, excerpt_hash=sha256:278486c2f3db88f9d442ea110835ac7bfbdc7a463314b0ac5af1e988dc037ce1

Details:

- Command: `cargo run --locked --target-dir target/source-check -p openburseg-source-check` and `cargo fetch --locked`
  Result: pass. Evidence: the source checker validated 241 production and 93 test-only Rust files; Cargo resolved locked dependencies. Scope: source layout, Rustdoc structure, and build inputs.
- Command: `python3 tools/test_coverage.py public --browser`
  Result: pass. Evidence: Playwright 1.66.0 and Chromium passed the data-free smoke tests, the WebAssembly release build linked, and both native coverage summaries were nonempty. Scope: public tests and coverage exclusions, WebAssembly packaging and browser asset selection.
- Command: `RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --locked --workspace --all-features --no-deps --document-private-items`
  Result: pass. Evidence: Rustdoc generated workspace documentation with broken intra-doc links treated as errors.
- Command: `cargo metadata --locked --no-deps --format-version 1` and `git diff --check`
  Result: pass. Evidence: OpenBurseg reported 0.2.0, the two auxiliary packages reported 0.1.0, and Git detected no whitespace errors.

Environment: local Docker, Ubuntu 24.04 x86_64, Rust 1.100.1, LLVM 23.1.5, Node.js 24.24.0. Executable workflow checks ran at 0.1.0 before the version change and at 0.2.0 afterward. The GitHub artifact upload was represented locally by verifying both files and copying them out of the container.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161242-SE1TMP/blueprint/resolved-snapshot.json
- old_digest: a6f20446ae5569e973d82ee10724e5f901fe2ba2fa7d1e1b7ad126b1e8af35f9
- current_digest: a6f20446ae5569e973d82ee10724e5f901fe2ba2fa7d1e1b7ad126b1e8af35f9
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161242-SE1TMP

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161242-SE1TMP
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T13:01:05.888Z — VERIFY — ok

By: CODER

Note: Repaired CI coverage, cache isolation and browser WASM linkage. Local Ubuntu CI passed at 0.1.0 and 0.2.0.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:00:31.721Z, excerpt_hash=sha256:278486c2f3db88f9d442ea110835ac7bfbdc7a463314b0ac5af1e988dc037ce1

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161242-SE1TMP/blueprint/resolved-snapshot.json
- old_digest: a6f20446ae5569e973d82ee10724e5f901fe2ba2fa7d1e1b7ad126b1e8af35f9
- current_digest: a6f20446ae5569e973d82ee10724e5f901fe2ba2fa7d1e1b7ad126b1e8af35f9
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161242-SE1TMP

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161242-SE1TMP --result verified-202612161242-SE1TMP --commit 74e405efe3e27b2e6e4c778693b532747a9a096e
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit to restore the source annotations, CI configuration, WASM declarations, and original application version together.

## Findings

LLVM reported executed lines marked unreachable at src/world/palace.rs:407 and :436. Auditing all instrumented source after the first deletion found the second Palace line and no additional covered exclusions. The clean Linux replay then exposed an unmarked target/cargo from the source checker and seven unresolved JavaScript host symbols in the WASM link. Isolating the source checker output and declaring the existing env imports resolved both blockers.
