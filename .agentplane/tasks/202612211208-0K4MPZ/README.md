---
id: "202612211208-0K4MPZ"
title: "Implement network skirmishes and cross-platform replication"
result_summary: "verified-202612211208-0K4MPZ"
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
  updated_at: "2026-12-21T12:08:31.646Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-21T13:25:22.933Z"
  updated_by: "CODER"
  note: "verified-202612211208-0K4MPZ"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-21T13:24:57.211Z"
  updated_by: "EVALUATOR"
  note: "Seven milestones implemented with reproducible native and browser checks, two isolated WSS rounds, regression coverage and measured qualification. Recommend closure."
  evaluated_sha: "7a6f85161b9e4b9801dc5de0e5c0777c09765301"
  blueprint_digest: "ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7"
  evidence_refs:
    - ".agentplane/tasks/202612211208-0K4MPZ/README.md"
    - ".agentplane/tasks/202612211208-0K4MPZ/quality/20261221-132457211-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612211208-0K4MPZ/quality/20261221-132457211-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612211208-0K4MPZ/quality/20261221-132457211-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612211208-0K4MPZ/blueprint/resolved-snapshot.json"
    - "docs/network-testing.md"
    - "src/world/network_tests.rs"
    - "src/network/integration.rs"
    - "tools/network-compose/compose.yaml"
    - "cargo test --locked -p openburseg --lib (745 passed)"
    - "git diff --check 188ec21 HEAD"
  findings:
    - "The approved synthetic fixtures exercise distinct seat observations, reconnect and terminal cutover. The campaign baselines are unchanged and the diff contains no binary or private asset changes."
    - "The test logs confirm five isolated WSS participant outcomes, Chromium suspension recovery and measured traffic below the acceptance limit."
commit:
  hash: "b47b8e084dfe02533360d749b6493b96c20045d3"
  message: "✅ 0K4MPZ task: record qualification evidence and review"
comments:
  -
    author: "CODER"
    body: "Start: Implement the approved seven network milestones in order, using synthetic test data and preserving campaign behavior."
  -
    author: "CODER"
    body: "Verified: verified-202612211208-0K4MPZ. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-21T12:08:33.950Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved seven network milestones in order, using synthetic test data and preserving campaign behavior."
  -
    type: "verify"
    at: "2026-12-21T13:24:33.522Z"
    author: "CODER"
    state: "ok"
    note: "Verified all seven network milestones with synthetic fixtures. Library 745 passed, graphical 68 passed, campaign replay and scripts 8 each. LAN, isolated Compose WSS with and without bot, Chromium recovery, native and web builds, bandwidth, latency and repository data checks passed. See Findings and docs/network-testing.md."
  -
    type: "verify"
    at: "2026-12-21T13:24:39.281Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612211208-0K4MPZ"
  -
    type: "verify"
    at: "2026-12-21T13:25:03.707Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612211208-0K4MPZ"
  -
    type: "verify"
    at: "2026-12-21T13:25:22.933Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612211208-0K4MPZ"
  -
    type: "status"
    at: "2026-12-21T13:25:23.407Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612211208-0K4MPZ. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-21T13:25:23.408Z"
doc_updated_by: "CODER"
description: "Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests."
sections:
  Summary: |-
    Implement network skirmishes and cross-platform replication

    Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests.
  Scope: |-
    - In scope: Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests.
    - Out of scope: unrelated refactors not required for "Implement network skirmishes and cross-platform replication".
  Plan: "Build seat projections and replicas, independent host skirmishes, command and event processing, snapshot recovery, LAN rooms and bot, standalone relay and browser guest. Integrate presentation, replay, tests, performance measurements and documentation per docs/specs/network.md. Use authored synthetic fixtures only."
  Verify Steps: |-
    1. Run cargo test --locked -p openburseg --lib scheduler::replay_tests and cargo test --locked -p openburseg --lib world::scripts with unchanged campaign baselines.
    2. Run cargo test --locked -p openburseg --lib including synthetic network tests and verify the section 8 matrix, native and WASM builds, LAN and relay isolation, recovery, replay and performance against docs/specs/network.md.
    3. Inspect git status and diffs for private resources and unintentional changes.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-21T13:24:33.522Z — VERIFY — ok

    By: CODER

    Note: Verified all seven network milestones with synthetic fixtures. Library 745 passed, graphical 68 passed, campaign replay and scripts 8 each. LAN, isolated Compose WSS with and without bot, Chromium recovery, native and web builds, bandwidth, latency and repository data checks passed. See Findings and docs/network-testing.md.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T13:24:33.212Z, excerpt_hash=sha256:0c5c67af305f65250afa9a300c15e31006c546063b3d2c258baf401f4cbe39b9

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211208-0K4MPZ/blueprint/resolved-snapshot.json
    - old_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
    - current_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211208-0K4MPZ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612211208-0K4MPZ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-21T13:24:39.281Z — VERIFY — ok

    By: CODER

    Note: verified-202612211208-0K4MPZ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T13:24:33.593Z, excerpt_hash=sha256:0c5c67af305f65250afa9a300c15e31006c546063b3d2c258baf401f4cbe39b9

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211208-0K4MPZ/blueprint/resolved-snapshot.json
    - old_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
    - current_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211208-0K4MPZ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612211208-0K4MPZ --result verified-202612211208-0K4MPZ --commit 7a6f85161b9e4b9801dc5de0e5c0777c09765301
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-21T13:25:03.707Z — VERIFY — ok

    By: CODER

    Note: verified-202612211208-0K4MPZ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T13:24:39.332Z, excerpt_hash=sha256:0c5c67af305f65250afa9a300c15e31006c546063b3d2c258baf401f4cbe39b9

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211208-0K4MPZ/blueprint/resolved-snapshot.json
    - old_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
    - current_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211208-0K4MPZ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612211208-0K4MPZ --result verified-202612211208-0K4MPZ --commit 7a6f85161b9e4b9801dc5de0e5c0777c09765301
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-21T13:25:22.933Z — VERIFY — ok

    By: CODER

    Note: verified-202612211208-0K4MPZ
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T13:25:03.782Z, excerpt_hash=sha256:0c5c67af305f65250afa9a300c15e31006c546063b3d2c258baf401f4cbe39b9

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211208-0K4MPZ/blueprint/resolved-snapshot.json
    - old_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
    - current_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211208-0K4MPZ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612211208-0K4MPZ --result verified-202612211208-0K4MPZ --commit b47b8e084dfe02533360d749b6493b96c20045d3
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
    - Command `cargo test --locked -p openburseg --lib scheduler::replay_tests` and `cargo test --locked -p openburseg --lib world::scripts`. Result pass. Evidence 8 and 8 passed. Scope unchanged campaign replay and script baselines.
    - Command `cargo test --locked -p openburseg --lib`. Result pass. Evidence 745 passed, 36 ignored by default, zero failed. Scope library, seat isolation, commands, recovery, replay, layouts, bot, offline loopback LAN and solo regressions.
    - Command `cargo build --locked -p openburseg --features graphical --bin openburseg` and `cargo test --locked -p openburseg --features graphical --bin openburseg`. Result pass. Evidence executable built, 68 passed and 63 ignored by default. Scope native UI and regressions.
    - Command `cargo test --locked -p openburseg-relay` and `tools/network-compose/run.sh`. Result pass. Evidence two relay tests and five player confirmations across two rounds. Scope isolated Docker bridges, WSS via nginx, private CA, two guests and one guest with bot. No public Internet service was used.
    - Command `node --test web/network.test.cjs`, `cargo build --locked --target wasm32-unknown-unknown --features test-support --example network_guest`, `BURSEG_TEST_RELAY=ws://127.0.0.1:18787 cargo test --locked -p openburseg --lib network::integration -- --ignored --skip isolated_wss --test-threads=1`. Result pass. Evidence two JS checks and two socket tests. Scope native and Chromium WASM guests, 15-second tab freeze, authenticated recovery and seat replay. Chromium intermittently reset a local handshake. The bounded retry recovered before any session messages were sent.
    - Command `python3 tools/build_web.py --output target/network-release` and `PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs target/network-release target/network-heavy.pack`. Result pass. Evidence data-free package and Chromium startup, cancellation and invalid file checks. Scope release loader using a synthetic sparse file.
    - Command `cargo test --release --locked -p openburseg --lib network::qualification -- --ignored --nocapture --test-threads=1`. Result pass. Evidence 92.60% and 92.58% smaller mixed payload, zero idle batches, worst host p95 93 microseconds. Scope six virtual 30-minute profiles and ten-minute authored traces on Apple M1. See docs/network-testing.md for framing assumptions and platform limits.
    - Command `git diff --check 188ec21`, `git diff --numstat 188ec21` and `git status --short --untracked-files=all`. Result pass. Evidence text changes only and clean worktree before verification metadata. Scope no private data, ROM, extracted assets, keys or modified baseline fixtures.
extensions:
  implementation_commit:
    hash: "7a6f85161b9e4b9801dc5de0e5c0777c09765301"
    message: "🌐 0K4MPZ code: document multiplayer, relay operations and measured qualification"
id_source: "generated"
---
## Summary

Implement network skirmishes and cross-platform replication

Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests.

## Scope

- In scope: Deliver all seven milestones of docs/specs/network.md including the standalone relay and synthetic acceptance and regression tests.
- Out of scope: unrelated refactors not required for "Implement network skirmishes and cross-platform replication".

## Plan

Build seat projections and replicas, independent host skirmishes, command and event processing, snapshot recovery, LAN rooms and bot, standalone relay and browser guest. Integrate presentation, replay, tests, performance measurements and documentation per docs/specs/network.md. Use authored synthetic fixtures only.

## Verify Steps

1. Run cargo test --locked -p openburseg --lib scheduler::replay_tests and cargo test --locked -p openburseg --lib world::scripts with unchanged campaign baselines.
2. Run cargo test --locked -p openburseg --lib including synthetic network tests and verify the section 8 matrix, native and WASM builds, LAN and relay isolation, recovery, replay and performance against docs/specs/network.md.
3. Inspect git status and diffs for private resources and unintentional changes.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-21T13:24:33.522Z — VERIFY — ok

By: CODER

Note: Verified all seven network milestones with synthetic fixtures. Library 745 passed, graphical 68 passed, campaign replay and scripts 8 each. LAN, isolated Compose WSS with and without bot, Chromium recovery, native and web builds, bandwidth, latency and repository data checks passed. See Findings and docs/network-testing.md.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T13:24:33.212Z, excerpt_hash=sha256:0c5c67af305f65250afa9a300c15e31006c546063b3d2c258baf401f4cbe39b9

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211208-0K4MPZ/blueprint/resolved-snapshot.json
- old_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
- current_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211208-0K4MPZ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612211208-0K4MPZ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-21T13:24:39.281Z — VERIFY — ok

By: CODER

Note: verified-202612211208-0K4MPZ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T13:24:33.593Z, excerpt_hash=sha256:0c5c67af305f65250afa9a300c15e31006c546063b3d2c258baf401f4cbe39b9

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211208-0K4MPZ/blueprint/resolved-snapshot.json
- old_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
- current_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211208-0K4MPZ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612211208-0K4MPZ --result verified-202612211208-0K4MPZ --commit 7a6f85161b9e4b9801dc5de0e5c0777c09765301
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-21T13:25:03.707Z — VERIFY — ok

By: CODER

Note: verified-202612211208-0K4MPZ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T13:24:39.332Z, excerpt_hash=sha256:0c5c67af305f65250afa9a300c15e31006c546063b3d2c258baf401f4cbe39b9

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211208-0K4MPZ/blueprint/resolved-snapshot.json
- old_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
- current_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211208-0K4MPZ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612211208-0K4MPZ --result verified-202612211208-0K4MPZ --commit 7a6f85161b9e4b9801dc5de0e5c0777c09765301
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-21T13:25:22.933Z — VERIFY — ok

By: CODER

Note: verified-202612211208-0K4MPZ
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T13:25:03.782Z, excerpt_hash=sha256:0c5c67af305f65250afa9a300c15e31006c546063b3d2c258baf401f4cbe39b9

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211208-0K4MPZ/blueprint/resolved-snapshot.json
- old_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
- current_digest: ba6c012874b7e897f8c8e88a650273b788c29f3498239c788dccc362d40600c7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211208-0K4MPZ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612211208-0K4MPZ --result verified-202612211208-0K4MPZ --commit b47b8e084dfe02533360d749b6493b96c20045d3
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

- Command `cargo test --locked -p openburseg --lib scheduler::replay_tests` and `cargo test --locked -p openburseg --lib world::scripts`. Result pass. Evidence 8 and 8 passed. Scope unchanged campaign replay and script baselines.
- Command `cargo test --locked -p openburseg --lib`. Result pass. Evidence 745 passed, 36 ignored by default, zero failed. Scope library, seat isolation, commands, recovery, replay, layouts, bot, offline loopback LAN and solo regressions.
- Command `cargo build --locked -p openburseg --features graphical --bin openburseg` and `cargo test --locked -p openburseg --features graphical --bin openburseg`. Result pass. Evidence executable built, 68 passed and 63 ignored by default. Scope native UI and regressions.
- Command `cargo test --locked -p openburseg-relay` and `tools/network-compose/run.sh`. Result pass. Evidence two relay tests and five player confirmations across two rounds. Scope isolated Docker bridges, WSS via nginx, private CA, two guests and one guest with bot. No public Internet service was used.
- Command `node --test web/network.test.cjs`, `cargo build --locked --target wasm32-unknown-unknown --features test-support --example network_guest`, `BURSEG_TEST_RELAY=ws://127.0.0.1:18787 cargo test --locked -p openburseg --lib network::integration -- --ignored --skip isolated_wss --test-threads=1`. Result pass. Evidence two JS checks and two socket tests. Scope native and Chromium WASM guests, 15-second tab freeze, authenticated recovery and seat replay. Chromium intermittently reset a local handshake. The bounded retry recovered before any session messages were sent.
- Command `python3 tools/build_web.py --output target/network-release` and `PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs target/network-release target/network-heavy.pack`. Result pass. Evidence data-free package and Chromium startup, cancellation and invalid file checks. Scope release loader using a synthetic sparse file.
- Command `cargo test --release --locked -p openburseg --lib network::qualification -- --ignored --nocapture --test-threads=1`. Result pass. Evidence 92.60% and 92.58% smaller mixed payload, zero idle batches, worst host p95 93 microseconds. Scope six virtual 30-minute profiles and ten-minute authored traces on Apple M1. See docs/network-testing.md for framing assumptions and platform limits.
- Command `git diff --check 188ec21`, `git diff --numstat 188ec21` and `git status --short --untracked-files=all`. Result pass. Evidence text changes only and clean worktree before verification metadata. Scope no private data, ROM, extracted assets, keys or modified baseline fixtures.
