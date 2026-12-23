---
id: "202612231033-61RF9R"
title: "Restore campaign behavior across multiplayer commands and presentation"
result_summary: "Share campaign execution paths and restore multiplayer feedback"
status: "DONE"
priority: "high"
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
  updated_at: "2026-12-23T10:33:59.766Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T10:50:45.007Z"
  updated_by: "CODER"
  note: "Share campaign execution paths and restore multiplayer feedback"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T10:50:37.252Z"
  updated_by: "EVALUATOR"
  note: "Campaign and multiplayer share command and product decisions. Seat-specific events and contextual inputs are covered by synthetic and integrated checks."
  evaluated_sha: "bbd91c48ebc88df6c18063b63e75622d491a39dd"
  blueprint_digest: "3672ce45884e2fca6151979951269d46c75070f46058b403bf5ddbcdfde655ac"
  evidence_refs:
    - ".agentplane/tasks/202612231033-61RF9R/README.md"
    - ".agentplane/tasks/202612231033-61RF9R/quality/20261223-105037252-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612231033-61RF9R/quality/20261223-105037252-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612231033-61RF9R/quality/20261223-105037252-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612231033-61RF9R/blueprint/resolved-snapshot.json"
    - "docs/specs/multiplayer-parity.md"
    - "src/world/network_tests/parity.rs"
    - "src/network/integration.rs"
  findings:
    - "Scoped target pulses preserve enemy special timers. Existing campaign replays pass. Schema 3 and rules 2 require compatible multiplayer clients."
commit:
  hash: "bbd91c48ebc88df6c18063b63e75622d491a39dd"
  message: "🎮 61RF9R code: share campaign orders and restore multiplayer feedback"
comments:
  -
    author: "CODER"
    body: "Start: Implement the approved 17-point audit with synthetic data and preserve campaign behavior."
  -
    author: "CODER"
    body: "Verified: Share campaign execution paths and restore multiplayer feedback. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T10:34:00.148Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved 17-point audit with synthetic data and preserve campaign behavior."
  -
    type: "verify"
    at: "2026-12-23T10:50:36.975Z"
    author: "CODER"
    state: "ok"
    note: "All 17 parity items reviewed. 863 tests passed, 109 ignored. Native and wasm checks, formatting, diff review and synthetic data checks passed."
  -
    type: "verify"
    at: "2026-12-23T10:50:45.007Z"
    author: "CODER"
    state: "ok"
    note: "Share campaign execution paths and restore multiplayer feedback"
  -
    type: "status"
    at: "2026-12-23T10:50:45.093Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Share campaign execution paths and restore multiplayer feedback. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T10:50:45.093Z"
doc_updated_by: "CODER"
description: "Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data."
sections:
  Summary: |-
    Restore campaign behavior across multiplayer commands and presentation

    Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data.
  Scope: |-
    - In scope: Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data.
    - Out of scope: unrelated refactors not required for "Restore campaign behavior across multiplayer commands and presentation".
  Plan: "Write docs/specs multiplayer parity specification first. Reuse campaign dispatch and production in skirmish, project authorized facility and unit effects, deliver sound and shake and partial receipts through multiplayer and replay. Update protocol compatibility and synthetic tests across src/world, network, presentation, audio and graphical clients. Check campaign isolation and artifact hygiene."
  Verify Steps: |-
    1. Check all 17 spec items against synthetic regressions, shared call sites and visibility boundaries. Review the diff for ROM data.
    2. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg.
    3. Run cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, cargo fmt --check and git diff --check.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T10:50:36.975Z — VERIFY — ok

    By: CODER

    Note: All 17 parity items reviewed. 863 tests passed, 109 ignored. Native and wasm checks, formatting, diff review and synthetic data checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T10:50:36.728Z, excerpt_hash=sha256:ec5c31dfc8fb1f6f07dcfcc002081367a6be6f371edca947d172e5dbe93e5320

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231033-61RF9R/blueprint/resolved-snapshot.json
    - old_digest: 3672ce45884e2fca6151979951269d46c75070f46058b403bf5ddbcdfde655ac
    - current_digest: 3672ce45884e2fca6151979951269d46c75070f46058b403bf5ddbcdfde655ac
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231033-61RF9R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231033-61RF9R
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T10:50:45.007Z — VERIFY — ok

    By: CODER

    Note: Share campaign execution paths and restore multiplayer feedback
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T10:50:37.023Z, excerpt_hash=sha256:ec5c31dfc8fb1f6f07dcfcc002081367a6be6f371edca947d172e5dbe93e5320

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231033-61RF9R/blueprint/resolved-snapshot.json
    - old_digest: 3672ce45884e2fca6151979951269d46c75070f46058b403bf5ddbcdfde655ac
    - current_digest: 3672ce45884e2fca6151979951269d46c75070f46058b403bf5ddbcdfde655ac
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231033-61RF9R

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612231033-61RF9R --result verified-202612231033-61RF9R --commit 25d6a227e026e58f73ca5bf213bc85f33dbcc224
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
    Command: cargo test --offline --lib --bins
    Result: pass
    Evidence: 771 library, 1 binary and 23 extractor tests passed, 46 ignored. Nine synthetic parity tests and a host plus two guest integration case passed. Campaign replay and real local WebSocket checks passed.
    Scope: Spec 1-4 and 9 exercise delayed actions, capture and mixed groups. 5-7 exercise shared product confirmation, the two funded visits after a block and upgrade cancellation. 8-14 cover private target pulses, hidden bodies, ready and power markers and authorized shake. 15-17 cover panel and command sounds, death, private production, playback and partial receipts. During development the compatibility fixture and direct marker refresh were corrected. Capture compares the actual campaign command and destination, since numeric order names alone are misleading.

    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 68 passed and 63 ignored.
    Scope: Graphical client suite. No manual playthrough in two graphical windows.

    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: Native client checked. Existing relay rustls deprecation warning remains.
    Scope: Desktop presentation and audio.

    Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: Finished dev profile.
    Scope: WebAssembly graphical client.

    Command: cargo fmt --check && git diff --check
    Result: pass
    Evidence: Formatting and unstaged whitespace clean. git diff --cached --check also passed.
    Scope: All source changes.

    Command: git diff --cached --numstat
    Result: pass
    Evidence: 28 text files reviewed in bbd91c48ebc8. No binary data, ROM excerpts or extracted resources added. All spec links resolve and rows 1 through 17 are present.
    Scope: docs/specs/multiplayer-parity.md and Rust changes. View schema 3 and rules 2 require matching endpoints and incompatible older network replays need their earlier client.
id_source: "generated"
---
## Summary

Restore campaign behavior across multiplayer commands and presentation

Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data.

## Scope

- In scope: Document and implement all 17 audited gaps using shared campaign paths, synthetic tests and seat-safe replication. Preserve campaign behavior and exclude ROM data.
- Out of scope: unrelated refactors not required for "Restore campaign behavior across multiplayer commands and presentation".

## Plan

Write docs/specs multiplayer parity specification first. Reuse campaign dispatch and production in skirmish, project authorized facility and unit effects, deliver sound and shake and partial receipts through multiplayer and replay. Update protocol compatibility and synthetic tests across src/world, network, presentation, audio and graphical clients. Check campaign isolation and artifact hygiene.

## Verify Steps

1. Check all 17 spec items against synthetic regressions, shared call sites and visibility boundaries. Review the diff for ROM data.
2. Run cargo test --offline --lib --bins and cargo test --offline --features graphical --bin openburseg.
3. Run cargo check --offline --features graphical --bin openburseg for native and wasm32-unknown-unknown, cargo fmt --check and git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T10:50:36.975Z — VERIFY — ok

By: CODER

Note: All 17 parity items reviewed. 863 tests passed, 109 ignored. Native and wasm checks, formatting, diff review and synthetic data checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T10:50:36.728Z, excerpt_hash=sha256:ec5c31dfc8fb1f6f07dcfcc002081367a6be6f371edca947d172e5dbe93e5320

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231033-61RF9R/blueprint/resolved-snapshot.json
- old_digest: 3672ce45884e2fca6151979951269d46c75070f46058b403bf5ddbcdfde655ac
- current_digest: 3672ce45884e2fca6151979951269d46c75070f46058b403bf5ddbcdfde655ac
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231033-61RF9R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231033-61RF9R
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T10:50:45.007Z — VERIFY — ok

By: CODER

Note: Share campaign execution paths and restore multiplayer feedback
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T10:50:37.023Z, excerpt_hash=sha256:ec5c31dfc8fb1f6f07dcfcc002081367a6be6f371edca947d172e5dbe93e5320

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231033-61RF9R/blueprint/resolved-snapshot.json
- old_digest: 3672ce45884e2fca6151979951269d46c75070f46058b403bf5ddbcdfde655ac
- current_digest: 3672ce45884e2fca6151979951269d46c75070f46058b403bf5ddbcdfde655ac
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231033-61RF9R

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612231033-61RF9R --result verified-202612231033-61RF9R --commit 25d6a227e026e58f73ca5bf213bc85f33dbcc224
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

Command: cargo test --offline --lib --bins
Result: pass
Evidence: 771 library, 1 binary and 23 extractor tests passed, 46 ignored. Nine synthetic parity tests and a host plus two guest integration case passed. Campaign replay and real local WebSocket checks passed.
Scope: Spec 1-4 and 9 exercise delayed actions, capture and mixed groups. 5-7 exercise shared product confirmation, the two funded visits after a block and upgrade cancellation. 8-14 cover private target pulses, hidden bodies, ready and power markers and authorized shake. 15-17 cover panel and command sounds, death, private production, playback and partial receipts. During development the compatibility fixture and direct marker refresh were corrected. Capture compares the actual campaign command and destination, since numeric order names alone are misleading.

Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 68 passed and 63 ignored.
Scope: Graphical client suite. No manual playthrough in two graphical windows.

Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: Native client checked. Existing relay rustls deprecation warning remains.
Scope: Desktop presentation and audio.

Command: cargo check --offline --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: Finished dev profile.
Scope: WebAssembly graphical client.

Command: cargo fmt --check && git diff --check
Result: pass
Evidence: Formatting and unstaged whitespace clean. git diff --cached --check also passed.
Scope: All source changes.

Command: git diff --cached --numstat
Result: pass
Evidence: 28 text files reviewed in bbd91c48ebc8. No binary data, ROM excerpts or extracted resources added. All spec links resolve and rows 1 through 17 are present.
Scope: docs/specs/multiplayer-parity.md and Rust changes. View schema 3 and rules 2 require matching endpoints and incompatible older network replays need their earlier client.
