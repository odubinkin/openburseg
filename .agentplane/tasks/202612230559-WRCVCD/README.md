---
id: "202612230559-WRCVCD"
title: "Enable browser fullscreen in game settings"
result_summary: "Browser fullscreen follows live document state in Graphics settings."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 13
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T05:59:21.371Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T06:01:09.957Z"
  updated_by: "CODER"
  note: |-
    Command: node --test web/*.test.cjs | Result: pass | Evidence: 11 passed | Scope: web adapters including rejection and external exit
    Command: python3 tools/build_web.py --debug --output target/WRCVCD-web | Result: pass | Evidence: packaged offline wasm | Scope: graphical web build
    Command: python3 tools/cargo_guard.py test --locked --offline --features graphical --bin openburseg settings | Result: pass | Evidence: 5 passed, 7 ignored | Scope: native settings
    Command: git diff --check | Result: pass | Evidence: clean | Scope: patch whitespace
    Command: PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node target/WRCVCD-check.cjs | Result: pass | Evidence: 1,0,1 then external exit synchronized | Scope: Chromium fullscreen adapter
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T06:01:20.416Z"
  updated_by: "EVALUATOR"
  note: "Browser state is authoritative and native transitions retain their previous logic."
  evaluated_sha: "bfde547d532f75597e9f92b1034224e6f8beea96"
  blueprint_digest: "64b910bf127c2ffce3f2daee7a64c959c79b214ad4f8548a2c831b4de67970d4"
  evidence_refs:
    - ".agentplane/tasks/202612230559-WRCVCD/README.md"
    - ".agentplane/tasks/202612230559-WRCVCD/quality/20261223-060120416-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230559-WRCVCD/quality/20261223-060120416-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230559-WRCVCD/quality/20261223-060120416-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230559-WRCVCD/blueprint/resolved-snapshot.json"
    - "web/fullscreen.test.cjs"
    - "target/WRCVCD-build.log"
  findings:
    - "The browser adapter catches denied requests and rechecks fullscreenElement each menu tick."
commit:
  hash: "bfde547d532f75597e9f92b1034224e6f8beea96"
  message: "✨ WRCVCD code: support browser fullscreen in Graphics settings"
comments:
  -
    author: "CODER"
    body: "Start: Connect the existing window mode selector to the browser fullscreen API."
  -
    author: "CODER"
    body: "Verified: Web build, adapter tests, native settings tests and Chromium fullscreen transitions passed."
events:
  -
    type: "status"
    at: "2026-12-23T05:59:22.017Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Connect the existing window mode selector to the browser fullscreen API."
  -
    type: "verify"
    at: "2026-12-23T06:01:09.957Z"
    author: "CODER"
    state: "ok"
    note: |-
      Command: node --test web/*.test.cjs | Result: pass | Evidence: 11 passed | Scope: web adapters including rejection and external exit
      Command: python3 tools/build_web.py --debug --output target/WRCVCD-web | Result: pass | Evidence: packaged offline wasm | Scope: graphical web build
      Command: python3 tools/cargo_guard.py test --locked --offline --features graphical --bin openburseg settings | Result: pass | Evidence: 5 passed, 7 ignored | Scope: native settings
      Command: git diff --check | Result: pass | Evidence: clean | Scope: patch whitespace
      Command: PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node target/WRCVCD-check.cjs | Result: pass | Evidence: 1,0,1 then external exit synchronized | Scope: Chromium fullscreen adapter
  -
    type: "status"
    at: "2026-12-23T06:01:32.435Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Web build, adapter tests, native settings tests and Chromium fullscreen transitions passed."
doc_version: 3
doc_updated_at: "2026-12-23T06:01:32.436Z"
doc_updated_by: "CODER"
description: "Use browser fullscreen from the existing window mode option and reflect external exits without changing desktop behavior."
sections:
  Summary: "Allow web players to hide browser chrome via the existing fullscreen option."
  Scope: "Browser host settings, web bindings and regression tests. Preserve native window handling."
  Plan: "Expose browser capability and live fullscreen state, handle toggling and Esc exits, test web behavior and native settings."
  Verify Steps: "Run node --test web/*.test.cjs for fullscreen requests, exit, rejection and unsupported environments. Build openburseg offline for wasm32-unknown-unknown with graphical features. Run native graphical settings tests and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T06:01:09.957Z — VERIFY — ok

    By: CODER

    Note: Command: node --test web/*.test.cjs | Result: pass | Evidence: 11 passed | Scope: web adapters including rejection and external exit
    Command: python3 tools/build_web.py --debug --output target/WRCVCD-web | Result: pass | Evidence: packaged offline wasm | Scope: graphical web build
    Command: python3 tools/cargo_guard.py test --locked --offline --features graphical --bin openburseg settings | Result: pass | Evidence: 5 passed, 7 ignored | Scope: native settings
    Command: git diff --check | Result: pass | Evidence: clean | Scope: patch whitespace
    Command: PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node target/WRCVCD-check.cjs | Result: pass | Evidence: 1,0,1 then external exit synchronized | Scope: Chromium fullscreen adapter
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T06:01:09.698Z, excerpt_hash=sha256:a3ad94c504bdb581df62631d1e97d9c4b3098cf13dacbd3390a218bcd8265225

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230559-WRCVCD/blueprint/resolved-snapshot.json
    - old_digest: 64b910bf127c2ffce3f2daee7a64c959c79b214ad4f8548a2c831b4de67970d4
    - current_digest: 64b910bf127c2ffce3f2daee7a64c959c79b214ad4f8548a2c831b4de67970d4
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230559-WRCVCD

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230559-WRCVCD
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the fullscreen implementation commit to restore native-only mode selection."
  Findings: "Headless Chromium verified the adapter after selecting the repository browser cache. Physical Esc and visible chrome were not inspected. Seven native tests are ignored by default. Commit hooks required the active task environment variable and code scope, both supplied on retry."
id_source: "generated"
---
## Summary

Allow web players to hide browser chrome via the existing fullscreen option.

## Scope

Browser host settings, web bindings and regression tests. Preserve native window handling.

## Plan

Expose browser capability and live fullscreen state, handle toggling and Esc exits, test web behavior and native settings.

## Verify Steps

Run node --test web/*.test.cjs for fullscreen requests, exit, rejection and unsupported environments. Build openburseg offline for wasm32-unknown-unknown with graphical features. Run native graphical settings tests and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T06:01:09.957Z — VERIFY — ok

By: CODER

Note: Command: node --test web/*.test.cjs | Result: pass | Evidence: 11 passed | Scope: web adapters including rejection and external exit
Command: python3 tools/build_web.py --debug --output target/WRCVCD-web | Result: pass | Evidence: packaged offline wasm | Scope: graphical web build
Command: python3 tools/cargo_guard.py test --locked --offline --features graphical --bin openburseg settings | Result: pass | Evidence: 5 passed, 7 ignored | Scope: native settings
Command: git diff --check | Result: pass | Evidence: clean | Scope: patch whitespace
Command: PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node target/WRCVCD-check.cjs | Result: pass | Evidence: 1,0,1 then external exit synchronized | Scope: Chromium fullscreen adapter
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T06:01:09.698Z, excerpt_hash=sha256:a3ad94c504bdb581df62631d1e97d9c4b3098cf13dacbd3390a218bcd8265225

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230559-WRCVCD/blueprint/resolved-snapshot.json
- old_digest: 64b910bf127c2ffce3f2daee7a64c959c79b214ad4f8548a2c831b4de67970d4
- current_digest: 64b910bf127c2ffce3f2daee7a64c959c79b214ad4f8548a2c831b4de67970d4
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230559-WRCVCD

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230559-WRCVCD
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the fullscreen implementation commit to restore native-only mode selection.

## Findings

Headless Chromium verified the adapter after selecting the repository browser cache. Physical Esc and visible chrome were not inspected. Seven native tests are ignored by default. Commit hooks required the active task environment variable and code scope, both supplied on retry.
