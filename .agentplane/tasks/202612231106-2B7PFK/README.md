---
id: "202612231106-2B7PFK"
title: "Suppress browser context menu on the game canvas"
result_summary: "Canvas context menu suppressed and right mouse input verified in Chromium"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T11:07:17.319Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T11:09:35.833Z"
  updated_by: "CODER"
  note: "Canvas context menu suppressed and right mouse input verified in Chromium"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T11:09:27.338Z"
  updated_by: "EVALUATOR"
  note: "Canvas-only listener preserves right mouse events and the updated browser test observes application behavior."
  evaluated_sha: "ba22d4b8644ce305909a8aca62bc31cc626b12a6"
  blueprint_digest: "40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383"
  evidence_refs:
    - ".agentplane/tasks/202612231106-2B7PFK/README.md"
    - ".agentplane/tasks/202612231106-2B7PFK/quality/20261223-110927338-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612231106-2B7PFK/quality/20261223-110927338-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612231106-2B7PFK/quality/20261223-110927338-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612231106-2B7PFK/blueprint/resolved-snapshot.json"
    - "tools/smoke_web.cjs"
    - "web/index.html"
  findings:
    - "No blocking issues. Chromium verified scope and input delivery with release WASM."
commit:
  hash: "ba22d4b8644ce305909a8aca62bc31cc626b12a6"
  message: "🐛 2B7PFK code: suppress the browser context menu on the game canvas"
comments:
  -
    author: "CODER"
    body: "Start: Fix canvas context menu handling and verify browser behavior locally."
  -
    author: "CODER"
    body: "Verified: Canvas context menu suppressed and right mouse input verified in Chromium. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T11:07:17.765Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Fix canvas context menu handling and verify browser behavior locally."
  -
    type: "verify"
    at: "2026-12-23T11:09:15.982Z"
    author: "CODER"
    state: "ok"
    note: "Chromium confirmed right mouse down and up remain uncanceled and only the canvas suppresses contextmenu. Release WASM smoke, JS syntax and whitespace checks passed."
  -
    type: "verify"
    at: "2026-12-23T11:09:20.575Z"
    author: "CODER"
    state: "ok"
    note: "Canvas context menu suppressed and right mouse input verified in Chromium"
  -
    type: "verify"
    at: "2026-12-23T11:09:27.851Z"
    author: "CODER"
    state: "ok"
    note: "Canvas context menu suppressed and right mouse input verified in Chromium"
  -
    type: "verify"
    at: "2026-12-23T11:09:35.833Z"
    author: "CODER"
    state: "ok"
    note: "Canvas context menu suppressed and right mouse input verified in Chromium"
  -
    type: "status"
    at: "2026-12-23T11:09:35.925Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Canvas context menu suppressed and right mouse input verified in Chromium. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T11:09:35.925Z"
doc_updated_by: "CODER"
description: "Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion."
sections:
  Summary: |-
    Suppress browser context menu on the game canvas

    Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion.
  Scope: |-
    - In scope: Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion.
    - Out of scope: unrelated refactors not required for "Suppress browser context menu on the game canvas".
  Plan: "Cancel contextmenu only on #glcanvas in web/index.html. Replace test suppression in tools/smoke_web.cjs with a pre-pack assertion. Verify locally and commit on main."
  Verify Steps: |-
    1. Run node --check tools/smoke_web.cjs and git diff --check. Expect no errors.
    2. Exercise the web canvas in local Chromium using the updated HTML. Confirm contextmenu is canceled on the canvas, right mouse events still arrive and the page outside the canvas retains its default menu.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T11:09:15.982Z — VERIFY — ok

    By: CODER

    Note: Chromium confirmed right mouse down and up remain uncanceled and only the canvas suppresses contextmenu. Release WASM smoke, JS syntax and whitespace checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:09:15.725Z, excerpt_hash=sha256:179cc3b4f44d639aee84b39e667cf4f9f441fc493d6fb4dd28b49751f560a186

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231106-2B7PFK/blueprint/resolved-snapshot.json
    - old_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
    - current_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231106-2B7PFK

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231106-2B7PFK
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T11:09:20.575Z — VERIFY — ok

    By: CODER

    Note: Canvas context menu suppressed and right mouse input verified in Chromium
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:09:16.035Z, excerpt_hash=sha256:179cc3b4f44d639aee84b39e667cf4f9f441fc493d6fb4dd28b49751f560a186

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231106-2B7PFK/blueprint/resolved-snapshot.json
    - old_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
    - current_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231106-2B7PFK

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612231106-2B7PFK --result verified-202612231106-2B7PFK --commit ba22d4b8644ce305909a8aca62bc31cc626b12a6
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-23T11:09:27.851Z — VERIFY — ok

    By: CODER

    Note: Canvas context menu suppressed and right mouse input verified in Chromium
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:09:20.627Z, excerpt_hash=sha256:179cc3b4f44d639aee84b39e667cf4f9f441fc493d6fb4dd28b49751f560a186

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231106-2B7PFK/blueprint/resolved-snapshot.json
    - old_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
    - current_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231106-2B7PFK

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612231106-2B7PFK --result verified-202612231106-2B7PFK --commit ba22d4b8644ce305909a8aca62bc31cc626b12a6
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-23T11:09:35.833Z — VERIFY — ok

    By: CODER

    Note: Canvas context menu suppressed and right mouse input verified in Chromium
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:09:27.902Z, excerpt_hash=sha256:179cc3b4f44d639aee84b39e667cf4f9f441fc493d6fb4dd28b49751f560a186

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231106-2B7PFK/blueprint/resolved-snapshot.json
    - old_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
    - current_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231106-2B7PFK

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612231106-2B7PFK --result verified-202612231106-2B7PFK --commit 6d742ec9a643d0e120bdb943dbee0600da4685d3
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
    Command: node --check tools/smoke_web.cjs && git diff --check
    Result: pass
    Evidence: No diagnostics.
    Scope: JS syntax and whitespace.

    Browser environment: export PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" TMPDIR="$PWD/target/2B7PFK"
    Command: node tools/smoke_web.cjs target/2B7PFK target/2B7PFK/oversized.pack
    Result: pass
    Evidence: Canvas canceled contextmenu, picker allowed it, and asset validation passed. An initial cached debug WASM failed during startup with a memory bounds error. Retested with local release WASM and updated HTML.
    Scope: Chromium without a local asset pack.

    Command: node target/2B7PFK/click.cjs
    Result: pass
    Evidence: Browser right click delivered mousedown and mouseup with defaultPrevented false and contextmenu with defaultPrevented true.
    Scope: Local Chromium canvas input probe before loading game assets.

    Commit hook required code scope in place of web. Corrected the message.
id_source: "generated"
---
## Summary

Suppress browser context menu on the game canvas

Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion.

## Scope

- In scope: Cancel canvas contextmenu without interfering with game mouse input and replace the smoke test workaround with an assertion.
- Out of scope: unrelated refactors not required for "Suppress browser context menu on the game canvas".

## Plan

Cancel contextmenu only on #glcanvas in web/index.html. Replace test suppression in tools/smoke_web.cjs with a pre-pack assertion. Verify locally and commit on main.

## Verify Steps

1. Run node --check tools/smoke_web.cjs and git diff --check. Expect no errors.
2. Exercise the web canvas in local Chromium using the updated HTML. Confirm contextmenu is canceled on the canvas, right mouse events still arrive and the page outside the canvas retains its default menu.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T11:09:15.982Z — VERIFY — ok

By: CODER

Note: Chromium confirmed right mouse down and up remain uncanceled and only the canvas suppresses contextmenu. Release WASM smoke, JS syntax and whitespace checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:09:15.725Z, excerpt_hash=sha256:179cc3b4f44d639aee84b39e667cf4f9f441fc493d6fb4dd28b49751f560a186

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231106-2B7PFK/blueprint/resolved-snapshot.json
- old_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
- current_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231106-2B7PFK

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231106-2B7PFK
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T11:09:20.575Z — VERIFY — ok

By: CODER

Note: Canvas context menu suppressed and right mouse input verified in Chromium
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:09:16.035Z, excerpt_hash=sha256:179cc3b4f44d639aee84b39e667cf4f9f441fc493d6fb4dd28b49751f560a186

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231106-2B7PFK/blueprint/resolved-snapshot.json
- old_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
- current_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231106-2B7PFK

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612231106-2B7PFK --result verified-202612231106-2B7PFK --commit ba22d4b8644ce305909a8aca62bc31cc626b12a6
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-23T11:09:27.851Z — VERIFY — ok

By: CODER

Note: Canvas context menu suppressed and right mouse input verified in Chromium
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:09:20.627Z, excerpt_hash=sha256:179cc3b4f44d639aee84b39e667cf4f9f441fc493d6fb4dd28b49751f560a186

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231106-2B7PFK/blueprint/resolved-snapshot.json
- old_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
- current_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231106-2B7PFK

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612231106-2B7PFK --result verified-202612231106-2B7PFK --commit ba22d4b8644ce305909a8aca62bc31cc626b12a6
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-23T11:09:35.833Z — VERIFY — ok

By: CODER

Note: Canvas context menu suppressed and right mouse input verified in Chromium
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T11:09:27.902Z, excerpt_hash=sha256:179cc3b4f44d639aee84b39e667cf4f9f441fc493d6fb4dd28b49751f560a186

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231106-2B7PFK/blueprint/resolved-snapshot.json
- old_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
- current_digest: 40dbf956e9a11f1aa7c9f9ea301128f42d043401f9d68b245c9d14afc15a5383
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231106-2B7PFK

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612231106-2B7PFK --result verified-202612231106-2B7PFK --commit 6d742ec9a643d0e120bdb943dbee0600da4685d3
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

Command: node --check tools/smoke_web.cjs && git diff --check
Result: pass
Evidence: No diagnostics.
Scope: JS syntax and whitespace.

Browser environment: export PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" TMPDIR="$PWD/target/2B7PFK"
Command: node tools/smoke_web.cjs target/2B7PFK target/2B7PFK/oversized.pack
Result: pass
Evidence: Canvas canceled contextmenu, picker allowed it, and asset validation passed. An initial cached debug WASM failed during startup with a memory bounds error. Retested with local release WASM and updated HTML.
Scope: Chromium without a local asset pack.

Command: node target/2B7PFK/click.cjs
Result: pass
Evidence: Browser right click delivered mousedown and mouseup with defaultPrevented false and contextmenu with defaultPrevented true.
Scope: Local Chromium canvas input probe before loading game assets.

Commit hook required code scope in place of web. Corrected the message.
