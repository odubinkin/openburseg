---
id: "202612300503-A5V2RT"
title: "Multiplayer replay library and spectator controls"
result_summary: "Updated multiplayer menus, added a replay library and live results playback with a free camera, zoom, seeking and speed controls."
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
  updated_at: "2026-12-30T05:03:33.573Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T05:11:51.606Z"
  updated_by: "CODER"
  note: "Updated multiplayer menus, added a replay library and live results playback with a free camera, zoom, seeking and speed controls."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T05:11:45.246Z"
  updated_by: "EVALUATOR"
  note: "Replay browsing, seat-preserving playback and menu changes passed the declared checks."
  evaluated_sha: "392c8e9dc28c2ed5727bb94e48d70fdfbc1f9e3d"
  blueprint_digest: "5b4f8fceac4d4b1575ca12955524035f6789fd2bf861931b4f4a6a484eb08fea"
  evidence_refs:
    - ".agentplane/tasks/202612300503-A5V2RT/README.md"
    - ".agentplane/tasks/202612300503-A5V2RT/quality/20261230-051145246-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300503-A5V2RT/quality/20261230-051145246-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300503-A5V2RT/quality/20261230-051145246-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300503-A5V2RT/blueprint/resolved-snapshot.json"
    - "cargo test --offline"
    - "node --test web/network.test.cjs"
  findings:
    - "Rewind restores the initial map pixels after moving and changing zoom. Save and watch remain separate actions."
commit:
  hash: "392c8e9dc28c2ed5727bb94e48d70fdfbc1f9e3d"
  message: "🎮 A5V2RT code: add replay library and spectator controls to multiplayer"
comments:
  -
    author: "CODER"
    body: "Start: Implement approved lobby, replay library, playback controls and camera changes."
  -
    author: "CODER"
    body: "Verified: Updated multiplayer menus, added a replay library and live results playback with a free camera, zoom, seeking and speed controls.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T05:03:33.956Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved lobby, replay library, playback controls and camera changes."
  -
    type: "verify"
    at: "2026-12-30T05:11:44.945Z"
    author: "CODER"
    state: "ok"
    note: "870 workspace tests, 88 graphical tests and 4 browser tests passed. Native and WASM client checks, JS syntax and whitespace passed."
  -
    type: "verify"
    at: "2026-12-30T05:11:51.606Z"
    author: "CODER"
    state: "ok"
    note: "Updated multiplayer menus, added a replay library and live results playback with a free camera, zoom, seeking and speed controls."
  -
    type: "status"
    at: "2026-12-30T05:11:51.697Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Updated multiplayer menus, added a replay library and live results playback with a free camera, zoom, seeking and speed controls.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T05:11:51.698Z"
doc_updated_by: "CODER"
description: "Simplify multiplayer menus, move music into the match, enable recording, add dated replay library and full playback controls with camera and zoom."
sections:
  Summary: "Simplify multiplayer menus and browse and control recorded matches."
  Scope: "Multiplayer menu, rooms, music setting, recording, native and web replay library, rendering and replay camera, playback input and tests. Preserve filtered seat perspective."
  Plan: "Adjust lobby and match controls, enable automatic recording, list dated recordings newest first and add a spectator camera with seek, speed, zoom and time controls. Exercise offline regression checks."
  Verify Steps: "Run cargo test --offline, cargo test --offline --features graphical --bin openburseg, cargo check --offline --features graphical --bin openburseg, node --check web/network.js and git diff --check."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T05:11:44.945Z — VERIFY — ok

    By: CODER

    Note: 870 workspace tests, 88 graphical tests and 4 browser tests passed. Native and WASM client checks, JS syntax and whitespace passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:11:44.643Z, excerpt_hash=sha256:13d8b734099e28230d66a65723d081d4d7d3368757a2bdbf3fa6a317e144224e

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300503-A5V2RT/blueprint/resolved-snapshot.json
    - old_digest: 5b4f8fceac4d4b1575ca12955524035f6789fd2bf861931b4f4a6a484eb08fea
    - current_digest: 5b4f8fceac4d4b1575ca12955524035f6789fd2bf861931b4f4a6a484eb08fea
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300503-A5V2RT

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300503-A5V2RT
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T05:11:51.606Z — VERIFY — ok

    By: CODER

    Note: Updated multiplayer menus, added a replay library and live results playback with a free camera, zoom, seeking and speed controls.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:11:44.996Z, excerpt_hash=sha256:13d8b734099e28230d66a65723d081d4d7d3368757a2bdbf3fa6a317e144224e

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300503-A5V2RT/blueprint/resolved-snapshot.json
    - old_digest: 5b4f8fceac4d4b1575ca12955524035f6789fd2bf861931b4f4a6a484eb08fea
    - current_digest: 5b4f8fceac4d4b1575ca12955524035f6789fd2bf861931b4f4a6a484eb08fea
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300503-A5V2RT

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300503-A5V2RT --result verified-202612300503-A5V2RT --commit e965876274d93f7987868307fb2719df921668bd
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit. Keep local recordings."
  Findings: |-
    Host and guest retain the default recorder. Save replay exports explicitly and Watch replay can run directly from results with room pumping. The library indexes existing OBSR headers and UTC save timestamps without changing the format. Camera freedom preserves seat fog. No manual interactive display or live multi-device playthrough.

    Command: cargo test --offline
    Result: pass
    Evidence: 870 passed including local WebSockets, replay summary, duration, seek and pixel equality after camera and zoom changes.
    Scope: Workspace regressions and recorded world rendering.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 88 passed including clock scaling, bounded seeks and music settings.
    Scope: Graphical host tests.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Finished dev profile.
    Scope: Desktop client including runtime UI.

    Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: Finished dev profile.
    Scope: Browser client and library bridge.

    Command: node --check web/network.js
    Result: pass
    Evidence: No syntax errors.
    Scope: Browser bridge.

    Command: node --test web/network.test.cjs
    Result: pass
    Evidence: 4 passed including simulated IndexedDB header listing and replay loading in another session.
    Scope: Browser network, picker, download and persistence.

    Command: git diff --check
    Result: pass
    Evidence: No whitespace errors.
    Scope: Edited files.
id_source: "generated"
---
## Summary

Simplify multiplayer menus and browse and control recorded matches.

## Scope

Multiplayer menu, rooms, music setting, recording, native and web replay library, rendering and replay camera, playback input and tests. Preserve filtered seat perspective.

## Plan

Adjust lobby and match controls, enable automatic recording, list dated recordings newest first and add a spectator camera with seek, speed, zoom and time controls. Exercise offline regression checks.

## Verify Steps

Run cargo test --offline, cargo test --offline --features graphical --bin openburseg, cargo check --offline --features graphical --bin openburseg, node --check web/network.js and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T05:11:44.945Z — VERIFY — ok

By: CODER

Note: 870 workspace tests, 88 graphical tests and 4 browser tests passed. Native and WASM client checks, JS syntax and whitespace passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:11:44.643Z, excerpt_hash=sha256:13d8b734099e28230d66a65723d081d4d7d3368757a2bdbf3fa6a317e144224e

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300503-A5V2RT/blueprint/resolved-snapshot.json
- old_digest: 5b4f8fceac4d4b1575ca12955524035f6789fd2bf861931b4f4a6a484eb08fea
- current_digest: 5b4f8fceac4d4b1575ca12955524035f6789fd2bf861931b4f4a6a484eb08fea
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300503-A5V2RT

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300503-A5V2RT
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T05:11:51.606Z — VERIFY — ok

By: CODER

Note: Updated multiplayer menus, added a replay library and live results playback with a free camera, zoom, seeking and speed controls.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:11:44.996Z, excerpt_hash=sha256:13d8b734099e28230d66a65723d081d4d7d3368757a2bdbf3fa6a317e144224e

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300503-A5V2RT/blueprint/resolved-snapshot.json
- old_digest: 5b4f8fceac4d4b1575ca12955524035f6789fd2bf861931b4f4a6a484eb08fea
- current_digest: 5b4f8fceac4d4b1575ca12955524035f6789fd2bf861931b4f4a6a484eb08fea
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300503-A5V2RT

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300503-A5V2RT --result verified-202612300503-A5V2RT --commit e965876274d93f7987868307fb2719df921668bd
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit. Keep local recordings.

## Findings

Host and guest retain the default recorder. Save replay exports explicitly and Watch replay can run directly from results with room pumping. The library indexes existing OBSR headers and UTC save timestamps without changing the format. Camera freedom preserves seat fog. No manual interactive display or live multi-device playthrough.

Command: cargo test --offline
Result: pass
Evidence: 870 passed including local WebSockets, replay summary, duration, seek and pixel equality after camera and zoom changes.
Scope: Workspace regressions and recorded world rendering.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 88 passed including clock scaling, bounded seeks and music settings.
Scope: Graphical host tests.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Finished dev profile.
Scope: Desktop client including runtime UI.

Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: Finished dev profile.
Scope: Browser client and library bridge.

Command: node --check web/network.js
Result: pass
Evidence: No syntax errors.
Scope: Browser bridge.

Command: node --test web/network.test.cjs
Result: pass
Evidence: 4 passed including simulated IndexedDB header listing and replay loading in another session.
Scope: Browser network, picker, download and persistence.

Command: git diff --check
Result: pass
Evidence: No whitespace errors.
Scope: Edited files.
