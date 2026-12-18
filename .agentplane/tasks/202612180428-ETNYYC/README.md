---
id: "202612180428-ETNYYC"
title: "Recall the last unit selection and bump game version"
result_summary: "Added X and R selection recall, updated both control guides, and set version 0.3.3."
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
  updated_at: "2026-12-18T04:29:27.527Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-18T04:34:32.283Z"
  updated_by: "CODER"
  note: "Added X and R selection recall, updated both control guides, and set version 0.3.3."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-18T04:34:16.751Z"
  updated_by: "EVALUATOR"
  note: "Selection recall, input bindings, both guides, and version 0.3.3 satisfy the approved feature scope."
  evaluated_sha: "7186adf8bc8ca9a34fc7b023487765d7ccb049e3"
  blueprint_digest: "92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628"
  evidence_refs:
    - ".agentplane/tasks/202612180428-ETNYYC/README.md"
    - ".agentplane/tasks/202612180428-ETNYYC/quality/20261218-043416751-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612180428-ETNYYC/quality/20261218-043416751-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612180428-ETNYYC/quality/20261218-043416751-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612180428-ETNYYC/blueprint/resolved-snapshot.json"
    - "cargo test --offline --locked --workspace --all-features --lib --bins --tests (818 passed)"
    - "node --test web/gamepad.test.cjs (3 passed)"
    - "ap doctor and node .agentplane/policy/check-routing.mjs (passed)"
  findings:
    - "Reviewed 7186adf and the passing library, host, integration and browser tests. The full Cargo invocation is blocked by an unchanged render_audit example API mismatch documented in task Findings."
commit:
  hash: "7186adf8bc8ca9a34fc7b023487765d7ccb049e3"
  message: "✨ ETNYYC code: recall the last unit selection"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Added X and R selection recall, updated both control guides, and set version 0.3.3.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-18T04:29:30.677Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-18T04:33:47.616Z"
    author: "CODER"
    state: "ok"
    note: "Verified the recall behavior in both mouse modes, web X mapping, guides, and version 0.3.3. The unrelated render_audit example build failure is recorded in Findings."
  -
    type: "verify"
    at: "2026-12-18T04:34:21.152Z"
    author: "CODER"
    state: "ok"
    note: "Added X and R selection recall, updated both control guides, and set version 0.3.3."
  -
    type: "verify"
    at: "2026-12-18T04:34:32.283Z"
    author: "CODER"
    state: "ok"
    note: "Added X and R selection recall, updated both control guides, and set version 0.3.3."
  -
    type: "status"
    at: "2026-12-18T04:34:32.385Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Added X and R selection recall, updated both control guides, and set version 0.3.3.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-18T04:34:32.386Z"
doc_updated_by: "CODER"
description: "Bind recall to gamepad X and keyboard R, restore surviving members of the last unit selection, update both in-game control guides, and set the game version to 0.3.3."
sections:
  Summary: "Recall the last selected unit or group with X or R and bump the game version to 0.3.3."
  Scope: "Mission selection state and keyboard, native gamepad, and browser gamepad input, in-game control guides, Cargo version and lockfile, and focused regression coverage."
  Plan: "Implement session-local selection recall on X and R, update the two in-game control guides, bump the game package to 0.3.3, and run the declared local checks."
  Verify Steps: |-
    1. Run `cargo test --offline --locked --workspace --all-features` for selection recall, partial and total casualties, and ordinary gameplay behavior.
    2. Run `node --test web/gamepad.test.cjs` for standard browser X mapping and existing buttons.
    3. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and `git diff --check` for source quality.
    4. Inspect both control guide rows and use `cargo metadata --offline --locked --no-deps --format-version 1` to verify game version 0.3.3 and lockfile consistency.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-18T04:33:47.616Z — VERIFY — ok

    By: CODER

    Note: Verified the recall behavior in both mouse modes, web X mapping, guides, and version 0.3.3. The unrelated render_audit example build failure is recorded in Findings.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:33:47.339Z, excerpt_hash=sha256:1fe98cdfd7eaf4df7345cea63c08e94a7533a4be3156d442160055a08cae1334

    Details:

    Command: cargo test --offline --locked --workspace --all-features --lib --bins --tests
    Result: pass
    Evidence: 818 passed, including X and R tick latching, both mouse modes, single recall, and partial and total casualties.
    Scope: Workspace unit, host, and integration tests.

    Command: cargo test --offline --locked --workspace --all-features --doc
    Result: pass
    Evidence: All workspace doctest targets completed.
    Scope: Rust documentation tests.

    Command: node --test web/gamepad.test.cjs
    Result: pass
    Evidence: 3 passed, including standard Gamepad API X mapping.
    Scope: Web gamepad plugin.

    Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass
    Evidence: 1070 project paths checked. git diff --check also passed.
    Scope: Source layout and Rustdoc contracts.

    Command: cargo metadata --offline --locked --no-deps --format-version 1
    Result: pass
    Evidence: OpenBurseg package and lockfile version 0.3.3. Both guide bindings and available raster space were inspected.
    Scope: Package version and the two in-game control guides.

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180428-ETNYYC/blueprint/resolved-snapshot.json
    - old_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
    - current_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612180428-ETNYYC

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612180428-ETNYYC
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-18T04:34:21.152Z — VERIFY — ok

    By: CODER

    Note: Added X and R selection recall, updated both control guides, and set version 0.3.3.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:33:47.667Z, excerpt_hash=sha256:1fe98cdfd7eaf4df7345cea63c08e94a7533a4be3156d442160055a08cae1334

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180428-ETNYYC/blueprint/resolved-snapshot.json
    - old_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
    - current_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612180428-ETNYYC

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612180428-ETNYYC --result verified-202612180428-ETNYYC --commit 7186adf8bc8ca9a34fc7b023487765d7ccb049e3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-18T04:34:32.283Z — VERIFY — ok

    By: CODER

    Note: Added X and R selection recall, updated both control guides, and set version 0.3.3.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:34:21.208Z, excerpt_hash=sha256:1fe98cdfd7eaf4df7345cea63c08e94a7533a4be3156d442160055a08cae1334

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180428-ETNYYC/blueprint/resolved-snapshot.json
    - old_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
    - current_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612180428-ETNYYC

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612180428-ETNYYC --result verified-202612180428-ETNYYC --commit 6f6ad4a6f19ecf033bb72ef074d0bd7d8edfc401
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the task commit to restore the previous bindings, control guides, and package version."
  Findings: |-
    Command: cargo test --offline --locked --workspace --all-features
    Result: fail
    Evidence: The pre-existing render_audit example uses outdated ZoomDelta and complete_observation signatures (E0308 and E0061). Both source files are unchanged from the task baseline.
    Scope: Example compilation. The library, binaries, integration suites, and doc tests were then exercised separately.
id_source: "generated"
---
## Summary

Recall the last selected unit or group with X or R and bump the game version to 0.3.3.

## Scope

Mission selection state and keyboard, native gamepad, and browser gamepad input, in-game control guides, Cargo version and lockfile, and focused regression coverage.

## Plan

Implement session-local selection recall on X and R, update the two in-game control guides, bump the game package to 0.3.3, and run the declared local checks.

## Verify Steps

1. Run `cargo test --offline --locked --workspace --all-features` for selection recall, partial and total casualties, and ordinary gameplay behavior.
2. Run `node --test web/gamepad.test.cjs` for standard browser X mapping and existing buttons.
3. Run `cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check` and `git diff --check` for source quality.
4. Inspect both control guide rows and use `cargo metadata --offline --locked --no-deps --format-version 1` to verify game version 0.3.3 and lockfile consistency.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-18T04:33:47.616Z — VERIFY — ok

By: CODER

Note: Verified the recall behavior in both mouse modes, web X mapping, guides, and version 0.3.3. The unrelated render_audit example build failure is recorded in Findings.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:33:47.339Z, excerpt_hash=sha256:1fe98cdfd7eaf4df7345cea63c08e94a7533a4be3156d442160055a08cae1334

Details:

Command: cargo test --offline --locked --workspace --all-features --lib --bins --tests
Result: pass
Evidence: 818 passed, including X and R tick latching, both mouse modes, single recall, and partial and total casualties.
Scope: Workspace unit, host, and integration tests.

Command: cargo test --offline --locked --workspace --all-features --doc
Result: pass
Evidence: All workspace doctest targets completed.
Scope: Rust documentation tests.

Command: node --test web/gamepad.test.cjs
Result: pass
Evidence: 3 passed, including standard Gamepad API X mapping.
Scope: Web gamepad plugin.

Command: cargo run --offline --locked --target-dir target/source-check -p openburseg-source-check
Result: pass
Evidence: 1070 project paths checked. git diff --check also passed.
Scope: Source layout and Rustdoc contracts.

Command: cargo metadata --offline --locked --no-deps --format-version 1
Result: pass
Evidence: OpenBurseg package and lockfile version 0.3.3. Both guide bindings and available raster space were inspected.
Scope: Package version and the two in-game control guides.

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180428-ETNYYC/blueprint/resolved-snapshot.json
- old_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
- current_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612180428-ETNYYC

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612180428-ETNYYC
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-18T04:34:21.152Z — VERIFY — ok

By: CODER

Note: Added X and R selection recall, updated both control guides, and set version 0.3.3.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:33:47.667Z, excerpt_hash=sha256:1fe98cdfd7eaf4df7345cea63c08e94a7533a4be3156d442160055a08cae1334

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180428-ETNYYC/blueprint/resolved-snapshot.json
- old_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
- current_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612180428-ETNYYC

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612180428-ETNYYC --result verified-202612180428-ETNYYC --commit 7186adf8bc8ca9a34fc7b023487765d7ccb049e3
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-18T04:34:32.283Z — VERIFY — ok

By: CODER

Note: Added X and R selection recall, updated both control guides, and set version 0.3.3.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-18T04:34:21.208Z, excerpt_hash=sha256:1fe98cdfd7eaf4df7345cea63c08e94a7533a4be3156d442160055a08cae1334

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612180428-ETNYYC/blueprint/resolved-snapshot.json
- old_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
- current_digest: 92f2df95cb85910ff5369b7e467e490c5e035249b88593022b0175ef70335628
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612180428-ETNYYC

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612180428-ETNYYC --result verified-202612180428-ETNYYC --commit 6f6ad4a6f19ecf033bb72ef074d0bd7d8edfc401
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the task commit to restore the previous bindings, control guides, and package version.

## Findings

Command: cargo test --offline --locked --workspace --all-features
Result: fail
Evidence: The pre-existing render_audit example uses outdated ZoomDelta and complete_observation signatures (E0308 and E0061). Both source files are unchanged from the task baseline.
Scope: Example compilation. The library, binaries, integration suites, and doc tests were then exercised separately.
