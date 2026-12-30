---
id: "202612300542-CB494W"
title: "Finish multiplayer destruction and ceremony before results and replay close"
result_summary: "verified-202612300542-CB494W"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T05:42:43.276Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T05:55:17.848Z"
  updated_by: "CODER"
  note: "verified-202612300542-CB494W"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T05:55:09.938Z"
  updated_by: "EVALUATOR"
  note: "Verified multiplayer termination, survivors, host recording and synchronized flag presentation."
  evaluated_sha: "ebe96233b9acece3c46c04ef5d8993b679bf6df0"
  blueprint_digest: "3c21f81e022bc623c25f40487444df21a718272c49148538b1d1112494e10216"
  evidence_refs:
    - ".agentplane/tasks/202612300542-CB494W/README.md"
    - ".agentplane/tasks/202612300542-CB494W/quality/20261230-055509938-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300542-CB494W/quality/20261230-055509938-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300542-CB494W/quality/20261230-055509938-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300542-CB494W/blueprint/resolved-snapshot.json"
    - "src/network/authority/end_tests.rs"
  findings:
    - "Forced explosions only occur while two active seats remain. Current and previous OBSR formats passed fixture playback."
commit:
  hash: "3689d537e2f28312ef3cf792cbcfc64042ba2134"
  message: "🧩 CB494W task: record match ending integration checks and replay review"
comments:
  -
    author: "CODER"
    body: "Start: Implement the approved multiplayer last-building, destruction, ceremony, results and replay sequence and verify it across seats."
  -
    author: "CODER"
    body: "Verified: verified-202612300542-CB494W. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T05:42:43.726Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved multiplayer last-building, destruction, ceremony, results and replay sequence and verify it across seats."
  -
    type: "verify"
    at: "2026-12-30T05:55:09.105Z"
    author: "CODER"
    state: "ok"
    note: "Network tests passed including the three-to-two explosion boundary and final ceremony replay. Both graphical targets and whitespace checks passed. Optional source check findings are outside changed paths."
  -
    type: "verify"
    at: "2026-12-30T05:55:17.848Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300542-CB494W"
  -
    type: "status"
    at: "2026-12-30T05:55:18.124Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612300542-CB494W. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T05:55:18.124Z"
doc_updated_by: "CODER"
description: "Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender."
sections:
  Summary: |-
    Finish multiplayer destruction and ceremony before results and replay close

    Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender.
  Scope: |-
    - In scope: Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender.
    - Out of scope: unrelated refactors not required for "Finish multiplayer destruction and ceremony before results and replay close".
  Plan: "Test and share campaign structure eligibility, retain natural destruction, synchronize locked finishing ticks and flag ceremony, record terminal frames and verify gameplay, clients and playback."
  Verify Steps: "Run cargo test --offline --lib network, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, git diff --check. Test windtrap, last structure destruction, host loss, draw, surrender, legacy playback and ceremony."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T05:55:09.105Z — VERIFY — ok

    By: CODER

    Note: Network tests passed including the three-to-two explosion boundary and final ceremony replay. Both graphical targets and whitespace checks passed. Optional source check findings are outside changed paths.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:55:08.633Z, excerpt_hash=sha256:2bdb7549f1b559ef05e1181a3ba779860fc2dabc92fec0fa9143b51b6bed3304

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300542-CB494W/blueprint/resolved-snapshot.json
    - old_digest: 3c21f81e022bc623c25f40487444df21a718272c49148538b1d1112494e10216
    - current_digest: 3c21f81e022bc623c25f40487444df21a718272c49148538b1d1112494e10216
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300542-CB494W

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300542-CB494W
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T05:55:17.848Z — VERIFY — ok

    By: CODER

    Note: verified-202612300542-CB494W
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:55:09.194Z, excerpt_hash=sha256:2bdb7549f1b559ef05e1181a3ba779860fc2dabc92fec0fa9143b51b6bed3304

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300542-CB494W/blueprint/resolved-snapshot.json
    - old_digest: 3c21f81e022bc623c25f40487444df21a718272c49148538b1d1112494e10216
    - current_digest: 3c21f81e022bc623c25f40487444df21a718272c49148538b1d1112494e10216
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300542-CB494W

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300542-CB494W --result verified-202612300542-CB494W --commit 3689d537e2f28312ef3cf792cbcfc64042ba2134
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
    Command: cargo test --offline --lib network
    Result: pass
    Evidence: 109 passed, 15 ignored. Initial frozen-seat assertion and rules fingerprint were updated to verify draining effects and deterministic rules 12. Tested windtrap survival, lethal demolition, retained armies, three-to-two retirement, 180 ceremony frames, flag rendering, OBSR 11 playback, host loss, LAN and guest download.
    Scope: Multiplayer simulation, projections, transport and recording. The exact original match was unavailable. No interactive GUI playthrough.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Finished dev profile.
    Scope: Native graphical client and host.

    Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: Finished dev profile.
    Scope: Browser client.

    Command: git diff --check && git diff --cached --check
    Result: pass
    Evidence: No whitespace errors.
    Scope: Changed files.

    Command: target/cargo/debug/openburseg-source-check
    Result: fail
    Evidence: 40 pre-existing documentation and line-count findings outside changed files. Fixed seven documentation findings in the touched renderer.
    Scope: Optional repository-wide check. No findings in changed files.
extensions:
  implementation_commit:
    hash: "ebe96233b9acece3c46c04ef5d8993b679bf6df0"
    message: "🎬 CB494W code: synchronize terminal demolition and victory flags across multiplayer replays"
id_source: "generated"
---
## Summary

Finish multiplayer destruction and ceremony before results and replay close

Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender.

## Scope

- In scope: Match campaign base survival, test windtrap and final destruction, synchronize ceremony and final replay for duels, three seats, draw and surrender.
- Out of scope: unrelated refactors not required for "Finish multiplayer destruction and ceremony before results and replay close".

## Plan

Test and share campaign structure eligibility, retain natural destruction, synchronize locked finishing ticks and flag ceremony, record terminal frames and verify gameplay, clients and playback.

## Verify Steps

Run cargo test --offline --lib network, cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, git diff --check. Test windtrap, last structure destruction, host loss, draw, surrender, legacy playback and ceremony.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T05:55:09.105Z — VERIFY — ok

By: CODER

Note: Network tests passed including the three-to-two explosion boundary and final ceremony replay. Both graphical targets and whitespace checks passed. Optional source check findings are outside changed paths.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:55:08.633Z, excerpt_hash=sha256:2bdb7549f1b559ef05e1181a3ba779860fc2dabc92fec0fa9143b51b6bed3304

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300542-CB494W/blueprint/resolved-snapshot.json
- old_digest: 3c21f81e022bc623c25f40487444df21a718272c49148538b1d1112494e10216
- current_digest: 3c21f81e022bc623c25f40487444df21a718272c49148538b1d1112494e10216
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300542-CB494W

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300542-CB494W
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T05:55:17.848Z — VERIFY — ok

By: CODER

Note: verified-202612300542-CB494W
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:55:09.194Z, excerpt_hash=sha256:2bdb7549f1b559ef05e1181a3ba779860fc2dabc92fec0fa9143b51b6bed3304

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300542-CB494W/blueprint/resolved-snapshot.json
- old_digest: 3c21f81e022bc623c25f40487444df21a718272c49148538b1d1112494e10216
- current_digest: 3c21f81e022bc623c25f40487444df21a718272c49148538b1d1112494e10216
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300542-CB494W

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300542-CB494W --result verified-202612300542-CB494W --commit 3689d537e2f28312ef3cf792cbcfc64042ba2134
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

Command: cargo test --offline --lib network
Result: pass
Evidence: 109 passed, 15 ignored. Initial frozen-seat assertion and rules fingerprint were updated to verify draining effects and deterministic rules 12. Tested windtrap survival, lethal demolition, retained armies, three-to-two retirement, 180 ceremony frames, flag rendering, OBSR 11 playback, host loss, LAN and guest download.
Scope: Multiplayer simulation, projections, transport and recording. The exact original match was unavailable. No interactive GUI playthrough.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Finished dev profile.
Scope: Native graphical client and host.

Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: Finished dev profile.
Scope: Browser client.

Command: git diff --check && git diff --cached --check
Result: pass
Evidence: No whitespace errors.
Scope: Changed files.

Command: target/cargo/debug/openburseg-source-check
Result: fail
Evidence: 40 pre-existing documentation and line-count findings outside changed files. Fixed seven documentation findings in the touched renderer.
Scope: Optional repository-wide check. No findings in changed files.
