---
id: "202612300514-6JPTNJ"
title: "Stream host-only omniscient multiplayer replays and serve them after results"
result_summary: "verified-202612300514-6JPTNJ"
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
  updated_at: "2026-12-30T05:15:02.932Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T05:28:46.720Z"
  updated_by: "CODER"
  note: "verified-202612300514-6JPTNJ"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T05:28:25.759Z"
  updated_by: "EVALUATOR"
  note: "Host-only OBSR recording and result-gated guest retrieval satisfy the approved replay scope. Menu callers retain control on close."
  evaluated_sha: "c4aba2ac514d192ddabf572f98843f21428aefee"
  blueprint_digest: "6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696"
  evidence_refs:
    - ".agentplane/tasks/202612300514-6JPTNJ/README.md"
    - ".agentplane/tasks/202612300514-6JPTNJ/quality/20261230-052825759-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300514-6JPTNJ/quality/20261230-052825759-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300514-6JPTNJ/quality/20261230-052825759-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300514-6JPTNJ/blueprint/resolved-snapshot.json"
    - "src/network/integration/recordings.rs"
    - "src/network/replay/archive.rs"
    - "cargo test --offline --lib network"
  findings:
    - "Confirmed seat-filtered live traffic remains separate from full-map capture. Tests exercise rejected early fetches and continued simulation after host defeat, two and three seat LAN transfers, integrity, cache reset and bounded idle-hour spooling."
commit:
  hash: "4100bd3b5470c3aca40f2b9dae4051ad62eecf81"
  message: "🧩 6JPTNJ task: record replay checks and quality review"
comments:
  -
    author: "CODER"
    body: "Start: Implement the approved host-only streaming replay and results download plan with isolated visibility and compatibility tests."
  -
    author: "CODER"
    body: "Verified: verified-202612300514-6JPTNJ. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T05:15:03.325Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved host-only streaming replay and results download plan with isolated visibility and compatibility tests."
  -
    type: "verify"
    at: "2026-12-30T05:28:10.903Z"
    author: "CODER"
    state: "ok"
    note: "Passed the declared checks and additional native, browser and relay tests. Optional repository audit has 47 existing findings outside the changed paths."
  -
    type: "verify"
    at: "2026-12-30T05:28:15.314Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300514-6JPTNJ"
  -
    type: "verify"
    at: "2026-12-30T05:28:34.955Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300514-6JPTNJ"
  -
    type: "verify"
    at: "2026-12-30T05:28:46.720Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612300514-6JPTNJ"
  -
    type: "status"
    at: "2026-12-30T05:28:46.920Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612300514-6JPTNJ. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T05:28:46.921Z"
doc_updated_by: "CODER"
description: "Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback."
sections:
  Summary: |-
    Stream host-only omniscient multiplayer replays and serve them after results

    Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback.
  Scope: |-
    - In scope: Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback.
    - Out of scope: unrelated refactors not required for "Stream host-only omniscient multiplayer replays and serve them after results".
  Plan: "Capture unfiltered host projection separately, spool OBSR blocks on native and web with indexed playback, deliver only completed matches to guests on demand, update UI and test compatibility, confidentiality and bounded storage."
  Verify Steps: "Run cargo test --offline --lib network, cargo check --offline --bins, node --check web/network.js and git diff --check. Cover two and three seats, result gating, integrity, long recording and seeking."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T05:28:10.903Z — VERIFY — ok

    By: CODER

    Note: Passed the declared checks and additional native, browser and relay tests. Optional repository audit has 47 existing findings outside the changed paths.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:28:10.632Z, excerpt_hash=sha256:caa0bfece66c6342a62a4b894b54b055f9d50d172476e41d0f90585e18e2a86e

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300514-6JPTNJ/blueprint/resolved-snapshot.json
    - old_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
    - current_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300514-6JPTNJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300514-6JPTNJ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T05:28:15.314Z — VERIFY — ok

    By: CODER

    Note: verified-202612300514-6JPTNJ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:28:10.953Z, excerpt_hash=sha256:caa0bfece66c6342a62a4b894b54b055f9d50d172476e41d0f90585e18e2a86e

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300514-6JPTNJ/blueprint/resolved-snapshot.json
    - old_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
    - current_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300514-6JPTNJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300514-6JPTNJ --result verified-202612300514-6JPTNJ --commit c4aba2ac514d192ddabf572f98843f21428aefee
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T05:28:34.955Z — VERIFY — ok

    By: CODER

    Note: verified-202612300514-6JPTNJ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:28:15.367Z, excerpt_hash=sha256:caa0bfece66c6342a62a4b894b54b055f9d50d172476e41d0f90585e18e2a86e

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300514-6JPTNJ/blueprint/resolved-snapshot.json
    - old_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
    - current_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300514-6JPTNJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300514-6JPTNJ --result verified-202612300514-6JPTNJ --commit c4aba2ac514d192ddabf572f98843f21428aefee
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T05:28:46.720Z — VERIFY — ok

    By: CODER

    Note: verified-202612300514-6JPTNJ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:28:35.032Z, excerpt_hash=sha256:caa0bfece66c6342a62a4b894b54b055f9d50d172476e41d0f90585e18e2a86e

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300514-6JPTNJ/blueprint/resolved-snapshot.json
    - old_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
    - current_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300514-6JPTNJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300514-6JPTNJ --result verified-202612300514-6JPTNJ --commit 4100bd3b5470c3aca40f2b9dae4051ad62eecf81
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
    Evidence: 108 passed, 15 ignored. LAN downloads for two and three seats, premature requests, rematch, host elimination, full map, corruption and indexed playback. Updated deterministic trace to exclude removed per-seat recordings.
    Scope: multiplayer protocol, projection, storage and playback.

    Command: cargo test --offline --lib hour_of_cuts -- --nocapture
    Result: pass
    Evidence: synthetic idle hour, 181 checkpoints, 6814336 bytes, writer bounded at 256 KiB. Full file received and random seeks checked. This is a buffer test, not a peak RSS benchmark.

    Command: cargo check --offline --bins
    Result: pass
    Evidence: default binaries built. Graphical binary checked separately for desktop and wasm32-unknown-unknown, including the browser example with test-support.
    Scope: application compilation.

    Command: node --check web/network.js
    Result: pass
    Evidence: syntax valid. node --test web/network.test.cjs also passed all four bridge tests.
    Scope: IndexedDB window writes, library reopening and downloads.

    Command: cargo test --offline -p openburseg-relay
    Result: pass
    Evidence: replay direction and route filtering passed. Deploy the updated relay for online downloads.
    Scope: relay compatibility.

    Command: cargo test --offline --features graphical --bin openburseg multiplayer_input
    Result: pass
    Evidence: eight input tests passed. Reviewed return paths from the library and results. No interactive end-to-end graphical playthrough.
    Scope: menu navigation and replay controls.

    Command: git diff --check
    Result: pass
    Evidence: also passed git diff --cached --check and python3 tools/unsafe_inventory.py. Commit hook required the code scope and accepted the corrected message.
    Scope: change hygiene and WASM ABI inventory.

    Command: target/cargo/debug/openburseg-source-check
    Result: fail
    Evidence: 47 documentation and line-count findings, all in files unchanged from 9277a52.
    Scope: optional whole-project audit. No findings on changed files.

    Browser playback retains the encoded file in memory. Temporary capture and transfer use bounded buffers. The existing 256 MiB limit applies. No publication or relay deployment.
extensions:
  implementation_commit:
    hash: "c4aba2ac514d192ddabf572f98843f21428aefee"
    message: "🎬 6JPTNJ code: stream one full-map replay and distribute it after results"
id_source: "generated"
---
## Summary

Stream host-only omniscient multiplayer replays and serve them after results

Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback.

## Scope

- In scope: Bound replay memory, support desktop and browser storage, guest download on demand, seeking and legacy playback.
- Out of scope: unrelated refactors not required for "Stream host-only omniscient multiplayer replays and serve them after results".

## Plan

Capture unfiltered host projection separately, spool OBSR blocks on native and web with indexed playback, deliver only completed matches to guests on demand, update UI and test compatibility, confidentiality and bounded storage.

## Verify Steps

Run cargo test --offline --lib network, cargo check --offline --bins, node --check web/network.js and git diff --check. Cover two and three seats, result gating, integrity, long recording and seeking.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T05:28:10.903Z — VERIFY — ok

By: CODER

Note: Passed the declared checks and additional native, browser and relay tests. Optional repository audit has 47 existing findings outside the changed paths.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:28:10.632Z, excerpt_hash=sha256:caa0bfece66c6342a62a4b894b54b055f9d50d172476e41d0f90585e18e2a86e

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300514-6JPTNJ/blueprint/resolved-snapshot.json
- old_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
- current_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300514-6JPTNJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300514-6JPTNJ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T05:28:15.314Z — VERIFY — ok

By: CODER

Note: verified-202612300514-6JPTNJ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:28:10.953Z, excerpt_hash=sha256:caa0bfece66c6342a62a4b894b54b055f9d50d172476e41d0f90585e18e2a86e

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300514-6JPTNJ/blueprint/resolved-snapshot.json
- old_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
- current_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300514-6JPTNJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300514-6JPTNJ --result verified-202612300514-6JPTNJ --commit c4aba2ac514d192ddabf572f98843f21428aefee
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T05:28:34.955Z — VERIFY — ok

By: CODER

Note: verified-202612300514-6JPTNJ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:28:15.367Z, excerpt_hash=sha256:caa0bfece66c6342a62a4b894b54b055f9d50d172476e41d0f90585e18e2a86e

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300514-6JPTNJ/blueprint/resolved-snapshot.json
- old_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
- current_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300514-6JPTNJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300514-6JPTNJ --result verified-202612300514-6JPTNJ --commit c4aba2ac514d192ddabf572f98843f21428aefee
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T05:28:46.720Z — VERIFY — ok

By: CODER

Note: verified-202612300514-6JPTNJ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T05:28:35.032Z, excerpt_hash=sha256:caa0bfece66c6342a62a4b894b54b055f9d50d172476e41d0f90585e18e2a86e

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300514-6JPTNJ/blueprint/resolved-snapshot.json
- old_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
- current_digest: 6f0f2afba65bf899c54c14efb17339b038842f9284a321088ed631c3a9622696
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300514-6JPTNJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300514-6JPTNJ --result verified-202612300514-6JPTNJ --commit 4100bd3b5470c3aca40f2b9dae4051ad62eecf81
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
Evidence: 108 passed, 15 ignored. LAN downloads for two and three seats, premature requests, rematch, host elimination, full map, corruption and indexed playback. Updated deterministic trace to exclude removed per-seat recordings.
Scope: multiplayer protocol, projection, storage and playback.

Command: cargo test --offline --lib hour_of_cuts -- --nocapture
Result: pass
Evidence: synthetic idle hour, 181 checkpoints, 6814336 bytes, writer bounded at 256 KiB. Full file received and random seeks checked. This is a buffer test, not a peak RSS benchmark.

Command: cargo check --offline --bins
Result: pass
Evidence: default binaries built. Graphical binary checked separately for desktop and wasm32-unknown-unknown, including the browser example with test-support.
Scope: application compilation.

Command: node --check web/network.js
Result: pass
Evidence: syntax valid. node --test web/network.test.cjs also passed all four bridge tests.
Scope: IndexedDB window writes, library reopening and downloads.

Command: cargo test --offline -p openburseg-relay
Result: pass
Evidence: replay direction and route filtering passed. Deploy the updated relay for online downloads.
Scope: relay compatibility.

Command: cargo test --offline --features graphical --bin openburseg multiplayer_input
Result: pass
Evidence: eight input tests passed. Reviewed return paths from the library and results. No interactive end-to-end graphical playthrough.
Scope: menu navigation and replay controls.

Command: git diff --check
Result: pass
Evidence: also passed git diff --cached --check and python3 tools/unsafe_inventory.py. Commit hook required the code scope and accepted the corrected message.
Scope: change hygiene and WASM ABI inventory.

Command: target/cargo/debug/openburseg-source-check
Result: fail
Evidence: 47 documentation and line-count findings, all in files unchanged from 9277a52.
Scope: optional whole-project audit. No findings on changed files.

Browser playback retains the encoded file in memory. Temporary capture and transfer use bounded buffers. The existing 256 MiB limit applies. No publication or relay deployment.
