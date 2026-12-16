---
id: "202612161305-2BWR08"
title: "Enable pointer selection in menus for OpenBurseg 0.2.1"
result_summary: "verified-202612161305-2BWR08"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
task_kind: "code"
mutation_scope: "code"
verify:
  - "cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check"
  - "cargo test --offline --locked --workspace --all-features"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T13:05:52.909Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T13:15:38.654Z"
  updated_by: "CODER"
  note: "verified-202612161305-2BWR08"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T13:15:04.070Z"
  updated_by: "EVALUATOR"
  note: "OpenBurseg 0.2.1 supports pointer hover for the audited arrow-key menu choices. The offline workspace checks, source provenance and the graphical WebAssembly build passed."
  evaluated_sha: "3bcc93829b9924c6ddce210cc24a9266b0116e52"
  blueprint_digest: "5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5"
  evidence_refs:
    - ".agentplane/tasks/202612161305-2BWR08/README.md"
    - ".agentplane/tasks/202612161305-2BWR08/quality/20261216-131504070-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161305-2BWR08/quality/20261216-131504070-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161305-2BWR08/quality/20261216-131504070-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161305-2BWR08/blueprint/resolved-snapshot.json"
    - "3bcc93829b9924c6ddce210cc24a9266b0116e52"
    - "target/2BWR08-tests.log"
  findings:
    - "Pointer events use the existing logical viewport and stop when the pointer stays still. Existing keyboard entry points remain covered by the workspace suite."
commit:
  hash: "c8cebd218c1d40057b90cdf641b928a0a848c04d"
  message: "🧩 2BWR08 task: persist verification and quality evidence"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612161305-2BWR08. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-16T13:06:00.610Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T13:14:34.212Z"
    author: "CODER"
    state: "ok"
    note: "757 asset-independent workspace tests passed, including six synthetic regressions for menu hover. Source layout, provenance, whitespace, package version, and the graphical WebAssembly build checks passed."
  -
    type: "verify"
    at: "2026-12-16T13:15:11.437Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612161305-2BWR08"
  -
    type: "verify"
    at: "2026-12-16T13:15:38.654Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612161305-2BWR08"
  -
    type: "status"
    at: "2026-12-16T13:15:38.786Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612161305-2BWR08. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-16T13:15:38.787Z"
doc_updated_by: "CODER"
description: "Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data."
sections:
  Summary: |-
    Enable pointer selection in menus for OpenBurseg 0.2.1

    Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data.
  Scope: |-
    - In scope: Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data.
    - Out of scope: unrelated refactors not required for "Enable pointer selection in menus for OpenBurseg 0.2.1".
  Plan: |-
    1. Audit arrow-key menus and reuse the building panel principle of applying pointer movement as a selection event while allowing stationary pointer and keyboard to coexist.
    2. Wire title, startup and in-mission Settings, confirmation, password, house and briefing choices through their normal host input and rendering paths. Preserve the building panels and existing confirmation controls.
    3. Update the application package and lockfile to 0.2.1. No publication is in scope.
    4. Verify locally with authored synthetic fixtures, source checks and public provenance. Record results and close with a local commit.
  Verify Steps: |-
    1. Run `cargo test --offline --locked --workspace --all-features`. Synthetic regressions exercise title, Settings, confirmation, password, house and briefing hover, keyboard coexistence, and pointer bounds.
    2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Source layout and documentation checks pass.
    3. Run `python3 -B tools/provenance.py public`. Asset provenance checks pass without ROM or extracted resources.
    4. Run `git diff --check` and review the Cargo package version, lockfile, and host input routes.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T13:14:34.212Z — VERIFY — ok

    By: CODER

    Note: 757 asset-independent workspace tests passed, including six synthetic regressions for menu hover. Source layout, provenance, whitespace, package version, and the graphical WebAssembly build checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:14:33.938Z, excerpt_hash=sha256:36e94fee2d30b298c5be094e57691fb77bb6823e8c840f88b555522d3e35eb7d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161305-2BWR08/blueprint/resolved-snapshot.json
    - old_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
    - current_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161305-2BWR08

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161305-2BWR08
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T13:15:11.437Z — VERIFY — ok

    By: CODER

    Note: verified-202612161305-2BWR08
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:14:34.266Z, excerpt_hash=sha256:36e94fee2d30b298c5be094e57691fb77bb6823e8c840f88b555522d3e35eb7d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161305-2BWR08/blueprint/resolved-snapshot.json
    - old_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
    - current_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161305-2BWR08

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161305-2BWR08 --result verified-202612161305-2BWR08 --commit 3bcc93829b9924c6ddce210cc24a9266b0116e52
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-16T13:15:38.654Z — VERIFY — ok

    By: CODER

    Note: verified-202612161305-2BWR08
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:15:11.488Z, excerpt_hash=sha256:36e94fee2d30b298c5be094e57691fb77bb6823e8c840f88b555522d3e35eb7d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161305-2BWR08/blueprint/resolved-snapshot.json
    - old_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
    - current_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161305-2BWR08

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161305-2BWR08 --result verified-202612161305-2BWR08 --commit c8cebd218c1d40057b90cdf641b928a0a848c04d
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
    OpenBurseg 0.2.1 highlights title, Settings, confirmation, password, house, and Mentat briefing choices on pointer movement. Confirmation still uses the existing input. The pointer stops changing the selection when it stops moving. Audio feedback follows the existing selection cues. The version change is local.

    - Command: `cargo test --offline --locked --workspace --all-features`. Result: pass. Evidence: 757 passed, 111 ignored by the existing suite. Scope: workspace and six new synthetic menu regressions.
    - Command: `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Result: pass. Evidence: source layout and documentation checks passed. Scope: project source.
    - Command: `python3 -B tools/provenance.py public`. Result: pass. Evidence: 350 source paths checked without game data. Scope: source provenance.
    - Command: `git diff --check`. Result: pass. Evidence: no whitespace errors. Scope: scoped change.
    - Command: `cargo metadata --offline --locked --no-deps --format-version 1`. Result: pass. Evidence: the application reports 0.2.1 and both auxiliary packages report 0.1.0. Scope: version and lockfile agreement.
    - Command: `cargo check --offline --locked --target wasm32-unknown-unknown --target-dir target/2BWR08-wasm --features graphical --bin openburseg`. Result: pass. Evidence: the graphical target compiled. Scope: browser host build.
extensions:
  implementation_commit:
    hash: "3bcc93829b9924c6ddce210cc24a9266b0116e52"
    message: "🧩 2BWR08 code: add menu hover selection for OpenBurseg 0.2.1"
id_source: "generated"
---
## Summary

Enable pointer selection in menus for OpenBurseg 0.2.1

Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data.

## Scope

- In scope: Enable pointer hover on choices already reachable by arrow keys across startup and campaign screens while preserving keyboard behavior. Bump the local application version to 0.2.1 and verify with synthetic data.
- Out of scope: unrelated refactors not required for "Enable pointer selection in menus for OpenBurseg 0.2.1".

## Plan

1. Audit arrow-key menus and reuse the building panel principle of applying pointer movement as a selection event while allowing stationary pointer and keyboard to coexist.
2. Wire title, startup and in-mission Settings, confirmation, password, house and briefing choices through their normal host input and rendering paths. Preserve the building panels and existing confirmation controls.
3. Update the application package and lockfile to 0.2.1. No publication is in scope.
4. Verify locally with authored synthetic fixtures, source checks and public provenance. Record results and close with a local commit.

## Verify Steps

1. Run `cargo test --offline --locked --workspace --all-features`. Synthetic regressions exercise title, Settings, confirmation, password, house and briefing hover, keyboard coexistence, and pointer bounds.
2. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Source layout and documentation checks pass.
3. Run `python3 -B tools/provenance.py public`. Asset provenance checks pass without ROM or extracted resources.
4. Run `git diff --check` and review the Cargo package version, lockfile, and host input routes.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T13:14:34.212Z — VERIFY — ok

By: CODER

Note: 757 asset-independent workspace tests passed, including six synthetic regressions for menu hover. Source layout, provenance, whitespace, package version, and the graphical WebAssembly build checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:14:33.938Z, excerpt_hash=sha256:36e94fee2d30b298c5be094e57691fb77bb6823e8c840f88b555522d3e35eb7d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161305-2BWR08/blueprint/resolved-snapshot.json
- old_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
- current_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161305-2BWR08

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161305-2BWR08
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T13:15:11.437Z — VERIFY — ok

By: CODER

Note: verified-202612161305-2BWR08
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:14:34.266Z, excerpt_hash=sha256:36e94fee2d30b298c5be094e57691fb77bb6823e8c840f88b555522d3e35eb7d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161305-2BWR08/blueprint/resolved-snapshot.json
- old_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
- current_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161305-2BWR08

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161305-2BWR08 --result verified-202612161305-2BWR08 --commit 3bcc93829b9924c6ddce210cc24a9266b0116e52
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-16T13:15:38.654Z — VERIFY — ok

By: CODER

Note: verified-202612161305-2BWR08
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:15:11.488Z, excerpt_hash=sha256:36e94fee2d30b298c5be094e57691fb77bb6823e8c840f88b555522d3e35eb7d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161305-2BWR08/blueprint/resolved-snapshot.json
- old_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
- current_digest: 5688caa05b6ffc2ff454f5620f58839cc16b79c50de71372f7fa36698d64bec5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161305-2BWR08

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161305-2BWR08 --result verified-202612161305-2BWR08 --commit c8cebd218c1d40057b90cdf641b928a0a848c04d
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

OpenBurseg 0.2.1 highlights title, Settings, confirmation, password, house, and Mentat briefing choices on pointer movement. Confirmation still uses the existing input. The pointer stops changing the selection when it stops moving. Audio feedback follows the existing selection cues. The version change is local.

- Command: `cargo test --offline --locked --workspace --all-features`. Result: pass. Evidence: 757 passed, 111 ignored by the existing suite. Scope: workspace and six new synthetic menu regressions.
- Command: `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check`. Result: pass. Evidence: source layout and documentation checks passed. Scope: project source.
- Command: `python3 -B tools/provenance.py public`. Result: pass. Evidence: 350 source paths checked without game data. Scope: source provenance.
- Command: `git diff --check`. Result: pass. Evidence: no whitespace errors. Scope: scoped change.
- Command: `cargo metadata --offline --locked --no-deps --format-version 1`. Result: pass. Evidence: the application reports 0.2.1 and both auxiliary packages report 0.1.0. Scope: version and lockfile agreement.
- Command: `cargo check --offline --locked --target wasm32-unknown-unknown --target-dir target/2BWR08-wasm --features graphical --bin openburseg`. Result: pass. Evidence: the graphical target compiled. Scope: browser host build.
