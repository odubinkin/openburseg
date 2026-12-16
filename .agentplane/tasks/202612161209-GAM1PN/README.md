---
id: "202612161209-GAM1PN"
title: "Keep the game pointer in building menus"
result_summary: "Keep the game pointer on building menu frames and transitions"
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
  - "git diff --check"
  - "python3 tools/cargo_guard.py check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown"
  - "python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T12:09:59.392Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T12:12:03.394Z"
  updated_by: "CODER"
  note: "verified-202612161209-GAM1PN"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T12:11:57.824Z"
  updated_by: "EVALUATOR"
  note: "The game pointer stays visible on building panels while the native cursor stays hidden over the game window."
  evaluated_sha: "7ac0b54b4695af8cca29e57bec10dc88caa91ed3"
  blueprint_digest: "0cb851bad755844ed33836e2537b5f6b38cf4b9adfcbb61144dd59d35a4b8560"
  evidence_refs:
    - ".agentplane/tasks/202612161209-GAM1PN/README.md"
    - ".agentplane/tasks/202612161209-GAM1PN/quality/20261216-121157824-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161209-GAM1PN/quality/20261216-121157824-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161209-GAM1PN/quality/20261216-121157824-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161209-GAM1PN/blueprint/resolved-snapshot.json"
    - "src/bin/host/tests/pointer.rs"
  findings:
    - "The authored panel regression covers opening and closing fades and cached frames without extra texture uploads. All six pointer tests and the WASM compile check pass."
commit:
  hash: "7ac0b54b4695af8cca29e57bec10dc88caa91ed3"
  message: "🧩 GAM1PN code: keep the game pointer in building menus"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Building menus retain the game pointer throughout transitions and cached frames; pointer tests and WASM compilation passed."
events:
  -
    type: "status"
    at: "2026-12-16T12:10:03.075Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T12:11:19.775Z"
    author: "CODER"
    state: "ok"
    note: |-
      Command: python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg
      Result: pass
      Evidence: 22 passed, 0 failed, 61 ignored by default.
      Scope: graphical host, including the production regression for opening, cached and updated frames, closing, and battlefield return.

      Command: python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg host::tests::pointer:: -- --include-ignored
      Result: pass
      Evidence: all 6 pointer tests passed.
      Scope: authored production frames and stock cursor selection, window exit, and reentry.

      Command: python3 tools/cargo_guard.py check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
      Result: pass
      Evidence: the shared host compiled successfully.
      Scope: browser target compilation.

      Command: git diff --check
      Result: pass
      Evidence: no whitespace errors.
      Scope: implementation and test diff.
  -
    type: "verify"
    at: "2026-12-16T12:12:03.394Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612161209-GAM1PN"
  -
    type: "status"
    at: "2026-12-16T12:12:26.447Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Building menus retain the game pointer throughout transitions and cached frames; pointer tests and WASM compilation passed."
doc_version: 3
doc_updated_at: "2026-12-16T12:12:26.448Z"
doc_updated_by: "CODER"
description: "Use the existing game pointer across production and Starport panel transitions and cached presentation frames."
sections:
  Summary: |-
    Keep the game pointer in building menus

    Use the existing game pointer across production and Starport panel transitions and cached presentation frames.
  Scope: |-
    - In scope: Use the existing game pointer across production and Starport panel transitions and cached presentation frames.
    - Out of scope: unrelated refactors not required for "Keep the game pointer in building menus".
  Plan: "Route both presentation phases through the shared frame pointer renderer and remove the system-cursor override. Keep cursor drawing independent of panel texture updates and preserve battlefield cursor precedence. Update the authored production-panel regression and run the declared local checks."
  Verify Steps: |-
    1. Run `python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg`. The authored panel regression must cover opening, active and cached frames, and closing with a hidden system cursor and a white arrow that follows the pointer. It must also check that the cached raster is reused and the battlefield returns promptly.
    2. Run `python3 tools/cargo_guard.py check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to compile the shared browser host.
    3. Run `git diff --check` to verify whitespace.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T12:11:19.775Z — VERIFY — ok

    By: CODER

    Note: Command: python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg
    Result: pass
    Evidence: 22 passed, 0 failed, 61 ignored by default.
    Scope: graphical host, including the production regression for opening, cached and updated frames, closing, and battlefield return.

    Command: python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg host::tests::pointer:: -- --include-ignored
    Result: pass
    Evidence: all 6 pointer tests passed.
    Scope: authored production frames and stock cursor selection, window exit, and reentry.

    Command: python3 tools/cargo_guard.py check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: the shared host compiled successfully.
    Scope: browser target compilation.

    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors.
    Scope: implementation and test diff.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:10:03.075Z, excerpt_hash=sha256:269d80a6d31466e8431375fa95ef0fc579f65adb3e7be48b216a72a6861b8d75

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161209-GAM1PN/blueprint/resolved-snapshot.json
    - old_digest: 0cb851bad755844ed33836e2537b5f6b38cf4b9adfcbb61144dd59d35a4b8560
    - current_digest: 0cb851bad755844ed33836e2537b5f6b38cf4b9adfcbb61144dd59d35a4b8560
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161209-GAM1PN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161209-GAM1PN
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T12:12:03.394Z — VERIFY — ok

    By: CODER

    Note: verified-202612161209-GAM1PN
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:11:19.834Z, excerpt_hash=sha256:269d80a6d31466e8431375fa95ef0fc579f65adb3e7be48b216a72a6861b8d75

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161209-GAM1PN/blueprint/resolved-snapshot.json
    - old_digest: 0cb851bad755844ed33836e2537b5f6b38cf4b9adfcbb61144dd59d35a4b8560
    - current_digest: 0cb851bad755844ed33836e2537b5f6b38cf4b9adfcbb61144dd59d35a4b8560
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161209-GAM1PN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161209-GAM1PN --result verified-202612161209-GAM1PN --commit 7ac0b54b4695af8cca29e57bec10dc88caa91ed3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the task implementation commit to restore the prior panel pointer behavior."
  Findings: ""
id_source: "generated"
---
## Summary

Keep the game pointer in building menus

Use the existing game pointer across production and Starport panel transitions and cached presentation frames.

## Scope

- In scope: Use the existing game pointer across production and Starport panel transitions and cached presentation frames.
- Out of scope: unrelated refactors not required for "Keep the game pointer in building menus".

## Plan

Route both presentation phases through the shared frame pointer renderer and remove the system-cursor override. Keep cursor drawing independent of panel texture updates and preserve battlefield cursor precedence. Update the authored production-panel regression and run the declared local checks.

## Verify Steps

1. Run `python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg`. The authored panel regression must cover opening, active and cached frames, and closing with a hidden system cursor and a white arrow that follows the pointer. It must also check that the cached raster is reused and the battlefield returns promptly.
2. Run `python3 tools/cargo_guard.py check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown` to compile the shared browser host.
3. Run `git diff --check` to verify whitespace.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T12:11:19.775Z — VERIFY — ok

By: CODER

Note: Command: python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg
Result: pass
Evidence: 22 passed, 0 failed, 61 ignored by default.
Scope: graphical host, including the production regression for opening, cached and updated frames, closing, and battlefield return.

Command: python3 tools/cargo_guard.py test --offline --locked -p openburseg --features graphical --bin openburseg host::tests::pointer:: -- --include-ignored
Result: pass
Evidence: all 6 pointer tests passed.
Scope: authored production frames and stock cursor selection, window exit, and reentry.

Command: python3 tools/cargo_guard.py check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: the shared host compiled successfully.
Scope: browser target compilation.

Command: git diff --check
Result: pass
Evidence: no whitespace errors.
Scope: implementation and test diff.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:10:03.075Z, excerpt_hash=sha256:269d80a6d31466e8431375fa95ef0fc579f65adb3e7be48b216a72a6861b8d75

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161209-GAM1PN/blueprint/resolved-snapshot.json
- old_digest: 0cb851bad755844ed33836e2537b5f6b38cf4b9adfcbb61144dd59d35a4b8560
- current_digest: 0cb851bad755844ed33836e2537b5f6b38cf4b9adfcbb61144dd59d35a4b8560
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161209-GAM1PN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161209-GAM1PN
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T12:12:03.394Z — VERIFY — ok

By: CODER

Note: verified-202612161209-GAM1PN
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T12:11:19.834Z, excerpt_hash=sha256:269d80a6d31466e8431375fa95ef0fc579f65adb3e7be48b216a72a6861b8d75

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161209-GAM1PN/blueprint/resolved-snapshot.json
- old_digest: 0cb851bad755844ed33836e2537b5f6b38cf4b9adfcbb61144dd59d35a4b8560
- current_digest: 0cb851bad755844ed33836e2537b5f6b38cf4b9adfcbb61144dd59d35a4b8560
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161209-GAM1PN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161209-GAM1PN --result verified-202612161209-GAM1PN --commit 7ac0b54b4695af8cca29e57bec10dc88caa91ed3
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the task implementation commit to restore the prior panel pointer behavior.

## Findings
