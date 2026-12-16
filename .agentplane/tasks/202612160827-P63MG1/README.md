---
id: "202612160827-P63MG1"
title: "Split browser distribution from local resource packs"
result_summary: "verified-202612160827-P63MG1"
status: "DONE"
priority: "high"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
  - "refactoring-02"
verify:
  - "cargo run --locked -p openburseg-source-check"
  - "cargo test --locked --workspace"
  - "cargo test --locked -p openburseg --features graphical --bin openburseg"
  - "cargo test --locked -p openburseg-extractor -- --include-ignored"
  - "python3 tools/test_coverage.py full --offline"
  - "python3 tools/test_coverage.py public --offline"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T08:27:42.206Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T08:41:32.025Z"
  updated_by: "CODER"
  note: "verified-202612160827-P63MG1"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T08:41:09.552Z"
  updated_by: "EVALUATOR"
  note: "Browser distribution and local pack separation passed public and local verification."
  evaluated_sha: "cbb2c78b7dbcf9a91fc2157e35b25752b63189e5"
  blueprint_digest: "4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485"
  evidence_refs:
    - ".agentplane/tasks/202612160827-P63MG1/README.md"
    - ".agentplane/tasks/202612160827-P63MG1/quality/20261216-084109552-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160827-P63MG1/quality/20261216-084109552-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160827-P63MG1/quality/20261216-084109552-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160827-P63MG1/blueprint/resolved-snapshot.json"
    - "python3 tools/test_coverage.py public --offline --browser"
    - "python3 tools/test_coverage.py full --offline"
  findings:
    - "The clean checkout passed native and WASM builds and served only the allowlisted application inventory. The browser refused invalid input before opening audio and accepted the local pack through retry without an HTTP pack request."
commit:
  hash: "d2821aa9af17b9594ee77e3d4c85e599100cef59"
  message: "🧩 P63MG1 task: record browser packaging verification"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612160827-P63MG1. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-16T08:27:46.673Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T08:40:48.183Z"
    author: "CODER"
    state: "ok"
    note: "Passed cargo run --locked -p openburseg-source-check, cargo test --locked --workspace, cargo test --locked -p openburseg --features graphical --bin openburseg, cargo test --locked -p openburseg-extractor -- --include-ignored, and public and full tools/test_coverage.py runs with --offline. Public --browser passed in the working repository and in a clean Git snapshot without rom or assets after native and browser builds, with ten allowlisted browser files, eight inventoried native executables, two fresh distributions and a preserved stale directory. Chromium observed no pack requests or audio before validation, handled cancellation, refused oversize without reading, rejected malformed input and accepted a local file on retry. Full native coverage was 99.9446%; all 681 library and 81 graphical-host tests passed and Chromium reached a live mission with camera movement, menu feedback and FM/PCM audio. Git diff and modified JavaScript syntax checks passed."
  -
    type: "verify"
    at: "2026-12-16T08:40:55.552Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612160827-P63MG1"
  -
    type: "verify"
    at: "2026-12-16T08:41:17.830Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612160827-P63MG1"
  -
    type: "verify"
    at: "2026-12-16T08:41:32.025Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612160827-P63MG1"
  -
    type: "status"
    at: "2026-12-16T08:41:32.152Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612160827-P63MG1. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-16T08:41:32.153Z"
doc_updated_by: "CODER"
description: "Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate."
sections:
  Summary: |-
    Split browser distribution from local resource packs

    Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate.
  Scope: |-
    - In scope: Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate.
    - Out of scope: unrelated refactors not required for "Split browser distribution from local resource packs".
  Plan: "Split local manifest verification and archive encoding from the public browser builder. Keep guarded artifact reads and a clean allowlisted output. Replace URL fetching with an explicit bounded local-file chooser and a retryable startup. Update the smoke driver, coverage, CI, package docs, and distribution notes as one change. Prove data-free builds and local success without serving a pack."
  Verify Steps: |-
    1. Run cargo run --locked -p openburseg-source-check, cargo test --locked --workspace, and cargo test --locked -p openburseg --features graphical --bin openburseg. The source contract, Rust workspace, and graphical host must pass.
    2. Run python3 tools/test_coverage.py public --offline. Inventory the data-free browser build, verify repeat builds in fresh output, refuse a nonempty stale-pack destination intact, and drive the chooser through cancel, oversized, malformed and retry with no pack request. Verify clean native/web build and public suite in a repository copy without assets or ROM, including test-binary inventory.
    3. Run cargo test --locked -p openburseg-extractor -- --include-ignored and python3 tools/test_coverage.py full --offline with local inputs. Verify successful chooser retry, audio opening once after successful load, and the existing local browser gameplay checks.
    4. Run git diff --check and review staged paths for resource exclusion before recording results.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T08:40:48.183Z — VERIFY — ok

    By: CODER

    Note: Passed cargo run --locked -p openburseg-source-check, cargo test --locked --workspace, cargo test --locked -p openburseg --features graphical --bin openburseg, cargo test --locked -p openburseg-extractor -- --include-ignored, and public and full tools/test_coverage.py runs with --offline. Public --browser passed in the working repository and in a clean Git snapshot without rom or assets after native and browser builds, with ten allowlisted browser files, eight inventoried native executables, two fresh distributions and a preserved stale directory. Chromium observed no pack requests or audio before validation, handled cancellation, refused oversize without reading, rejected malformed input and accepted a local file on retry. Full native coverage was 99.9446%; all 681 library and 81 graphical-host tests passed and Chromium reached a live mission with camera movement, menu feedback and FM/PCM audio. Git diff and modified JavaScript syntax checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T08:40:19.470Z, excerpt_hash=sha256:60f54933984758f9b0b2e2ec8196c7fd75b29d98e9f2e06d63b5c0c87d32c564

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160827-P63MG1/blueprint/resolved-snapshot.json
    - old_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
    - current_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160827-P63MG1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160827-P63MG1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T08:40:55.552Z — VERIFY — ok

    By: CODER

    Note: verified-202612160827-P63MG1
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T08:40:48.239Z, excerpt_hash=sha256:60f54933984758f9b0b2e2ec8196c7fd75b29d98e9f2e06d63b5c0c87d32c564

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160827-P63MG1/blueprint/resolved-snapshot.json
    - old_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
    - current_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160827-P63MG1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612160827-P63MG1 --result verified-202612160827-P63MG1 --commit cbb2c78b7dbcf9a91fc2157e35b25752b63189e5
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-16T08:41:17.830Z — VERIFY — ok

    By: CODER

    Note: verified-202612160827-P63MG1
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T08:40:55.603Z, excerpt_hash=sha256:60f54933984758f9b0b2e2ec8196c7fd75b29d98e9f2e06d63b5c0c87d32c564

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160827-P63MG1/blueprint/resolved-snapshot.json
    - old_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
    - current_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160827-P63MG1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612160827-P63MG1 --result verified-202612160827-P63MG1 --commit cbb2c78b7dbcf9a91fc2157e35b25752b63189e5
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-16T08:41:32.025Z — VERIFY — ok

    By: CODER

    Note: verified-202612160827-P63MG1
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T08:41:17.882Z, excerpt_hash=sha256:60f54933984758f9b0b2e2ec8196c7fd75b29d98e9f2e06d63b5c0c87d32c564

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160827-P63MG1/blueprint/resolved-snapshot.json
    - old_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
    - current_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160827-P63MG1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612160827-P63MG1 --result verified-202612160827-P63MG1 --commit d2821aa9af17b9594ee77e3d4c85e599100cef59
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
  Findings: "The first Coverage public build exposed Cargo auto-discovery of a helper at src/bin/web_pack.rs. Moving that helper to src/bin/web_pack/mod.rs corrected the target inventory; all final Rust and browser runs passed. The earlier target/web was removed on user request. All subsequent browser runs used fresh paths; the local gameplay test kept screenshots in memory only. The hosted-runner cache policy was exercised locally by setting the runner environment marker. Hosted CI itself was not run."
extensions:
  implementation_commit:
    hash: "cbb2c78b7dbcf9a91fc2157e35b25752b63189e5"
    message: "🧩 P63MG1 code: ship a data-free browser distribution"
id_source: "generated"
---
## Summary

Split browser distribution from local resource packs

Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate.

## Scope

- In scope: Implement the web packaging boundary in P0 of docs/specs/refactoring-02.md, including a data-free fresh allowlisted build, a separate validated local pack command, bounded explicit browser selection with retry, public and local browser coverage, documentation and a clean-checkout build gate.
- Out of scope: unrelated refactors not required for "Split browser distribution from local resource packs".

## Plan

Split local manifest verification and archive encoding from the public browser builder. Keep guarded artifact reads and a clean allowlisted output. Replace URL fetching with an explicit bounded local-file chooser and a retryable startup. Update the smoke driver, coverage, CI, package docs, and distribution notes as one change. Prove data-free builds and local success without serving a pack.

## Verify Steps

1. Run cargo run --locked -p openburseg-source-check, cargo test --locked --workspace, and cargo test --locked -p openburseg --features graphical --bin openburseg. The source contract, Rust workspace, and graphical host must pass.
2. Run python3 tools/test_coverage.py public --offline. Inventory the data-free browser build, verify repeat builds in fresh output, refuse a nonempty stale-pack destination intact, and drive the chooser through cancel, oversized, malformed and retry with no pack request. Verify clean native/web build and public suite in a repository copy without assets or ROM, including test-binary inventory.
3. Run cargo test --locked -p openburseg-extractor -- --include-ignored and python3 tools/test_coverage.py full --offline with local inputs. Verify successful chooser retry, audio opening once after successful load, and the existing local browser gameplay checks.
4. Run git diff --check and review staged paths for resource exclusion before recording results.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T08:40:48.183Z — VERIFY — ok

By: CODER

Note: Passed cargo run --locked -p openburseg-source-check, cargo test --locked --workspace, cargo test --locked -p openburseg --features graphical --bin openburseg, cargo test --locked -p openburseg-extractor -- --include-ignored, and public and full tools/test_coverage.py runs with --offline. Public --browser passed in the working repository and in a clean Git snapshot without rom or assets after native and browser builds, with ten allowlisted browser files, eight inventoried native executables, two fresh distributions and a preserved stale directory. Chromium observed no pack requests or audio before validation, handled cancellation, refused oversize without reading, rejected malformed input and accepted a local file on retry. Full native coverage was 99.9446%; all 681 library and 81 graphical-host tests passed and Chromium reached a live mission with camera movement, menu feedback and FM/PCM audio. Git diff and modified JavaScript syntax checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T08:40:19.470Z, excerpt_hash=sha256:60f54933984758f9b0b2e2ec8196c7fd75b29d98e9f2e06d63b5c0c87d32c564

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160827-P63MG1/blueprint/resolved-snapshot.json
- old_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
- current_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160827-P63MG1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160827-P63MG1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T08:40:55.552Z — VERIFY — ok

By: CODER

Note: verified-202612160827-P63MG1
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T08:40:48.239Z, excerpt_hash=sha256:60f54933984758f9b0b2e2ec8196c7fd75b29d98e9f2e06d63b5c0c87d32c564

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160827-P63MG1/blueprint/resolved-snapshot.json
- old_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
- current_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160827-P63MG1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612160827-P63MG1 --result verified-202612160827-P63MG1 --commit cbb2c78b7dbcf9a91fc2157e35b25752b63189e5
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-16T08:41:17.830Z — VERIFY — ok

By: CODER

Note: verified-202612160827-P63MG1
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T08:40:55.603Z, excerpt_hash=sha256:60f54933984758f9b0b2e2ec8196c7fd75b29d98e9f2e06d63b5c0c87d32c564

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160827-P63MG1/blueprint/resolved-snapshot.json
- old_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
- current_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160827-P63MG1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612160827-P63MG1 --result verified-202612160827-P63MG1 --commit cbb2c78b7dbcf9a91fc2157e35b25752b63189e5
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-16T08:41:32.025Z — VERIFY — ok

By: CODER

Note: verified-202612160827-P63MG1
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T08:41:17.882Z, excerpt_hash=sha256:60f54933984758f9b0b2e2ec8196c7fd75b29d98e9f2e06d63b5c0c87d32c564

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160827-P63MG1/blueprint/resolved-snapshot.json
- old_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
- current_digest: 4d275c0ace93274d3ed90745be8b751201a39b676f36a2c26e683a76dd301485
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160827-P63MG1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612160827-P63MG1 --result verified-202612160827-P63MG1 --commit d2821aa9af17b9594ee77e3d4c85e599100cef59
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

The first Coverage public build exposed Cargo auto-discovery of a helper at src/bin/web_pack.rs. Moving that helper to src/bin/web_pack/mod.rs corrected the target inventory; all final Rust and browser runs passed. The earlier target/web was removed on user request. All subsequent browser runs used fresh paths; the local gameplay test kept screenshots in memory only. The hosted-runner cache policy was exercised locally by setting the runner environment marker. Hosted CI itself was not run.
