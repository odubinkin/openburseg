---
id: "202612160441-5DBTZF"
title: "Decouple runtime actor storage from game capacity"
result_summary: "store only issued admissions and keep gameplay quotas"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612160441-ZWA5ZE"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:34:38.511Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:39:49.674Z"
  updated_by: "CODER"
  note: "cargo test --offline --locked --lib world and the default workspace suite passed. The full release workspace passed 822 tests across all Cargo targets with ignored cases enabled. The WASM build, three Node audio tests and Chromium smoke passed. Synthetic and stock tests verify first-free issuance, stable operand resolution, resident-key ordering and unchanged production limits. Earlier aggregate counts in related task notes understated the printed Cargo totals by ten. git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:39:52.354Z"
  updated_by: "EVALUATOR"
  note: "store only issued admissions and keep gameplay quotas"
  evaluated_sha: "7fb6fc9a461ddabfd904945a7805f9f1f768de65"
  blueprint_digest: "4b53183308e1d4b974a753184538a4d2e0e7692a56a518d3a8eb0d7da8620e04"
  evidence_refs:
    - ".agentplane/tasks/202612160441-5DBTZF/README.md"
    - ".agentplane/tasks/202612160441-5DBTZF/quality/20261216-053952354-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-5DBTZF/quality/20261216-053952354-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-5DBTZF/quality/20261216-053952354-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-5DBTZF/blueprint/resolved-snapshot.json"
    - "src/world.rs"
    - "7fb6fc9a461ddabfd904945a7805f9f1f768de65"
  findings:
    - "cargo test --offline --locked --lib world and the default workspace suite passed. The full release workspace passed 822 tests across all Cargo targets with ignored cases enabled. The WASM build, three Node audio tests and Chromium smoke passed. Synthetic and stock tests verify first-free issuance, stable operand resolution, resident-key ordering and unchanged production limits. Earlier aggregate counts in related task notes understated the printed Cargo totals by ten. git diff --check passed."
commit:
  hash: "7fb6fc9a461ddabfd904945a7805f9f1f768de65"
  message: "🧩 5DBTZF code: store only issued admissions and keep gameplay quotas"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: cargo test --offline --locked --lib world and the default workspace suite passed. The full release workspace passed 822 tests across all Cargo targets with ignored cases enabled. The WASM build, three Node audio tests and Chromium smoke passed. Synthetic and stock tests verify first-free issuance, stable operand resolution, resident-key ordering and unchanged production limits. Earlier aggregate counts in related task notes understated the printed Cargo totals by ten. git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T05:34:39.158Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:39:49.674Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --locked --lib world and the default workspace suite passed. The full release workspace passed 822 tests across all Cargo targets with ignored cases enabled. The WASM build, three Node audio tests and Chromium smoke passed. Synthetic and stock tests verify first-free issuance, stable operand resolution, resident-key ordering and unchanged production limits. Earlier aggregate counts in related task notes understated the printed Cargo totals by ten. git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T05:40:01.444Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: cargo test --offline --locked --lib world and the default workspace suite passed. The full release workspace passed 822 tests across all Cargo targets with ignored cases enabled. The WASM build, three Node audio tests and Chromium smoke passed. Synthetic and stock tests verify first-free issuance, stable operand resolution, resident-key ordering and unchanged production limits. Earlier aggregate counts in related task notes understated the printed Cargo totals by ten. git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T05:40:01.447Z"
doc_updated_by: "CODER"
description: "Represent gameplay capacity rules explicitly while separating backing storage from the original platform layout."
sections:
  Summary: "Represent gameplay capacity rules explicitly while separating backing storage from the original platform layout."
  Scope: "src/world/allocation.rs and world lifecycle and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Represent gameplay capacity rules explicitly while separating backing storage from the original platform layout."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib world; cargo test --offline --locked --workspace. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:39:49.674Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --locked --lib world and the default workspace suite passed. The full release workspace passed 822 tests across all Cargo targets with ignored cases enabled. The WASM build, three Node audio tests and Chromium smoke passed. Synthetic and stock tests verify first-free issuance, stable operand resolution, resident-key ordering and unchanged production limits. Earlier aggregate counts in related task notes understated the printed Cargo totals by ten. git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:39:48.698Z, excerpt_hash=sha256:322abddff216896f11dbf8f30c45604f825ea370456dec60058b90d130a3069d

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-5DBTZF/blueprint/resolved-snapshot.json
    - old_digest: 4b53183308e1d4b974a753184538a4d2e0e7692a56a518d3a8eb0d7da8620e04
    - current_digest: 4b53183308e1d4b974a753184538a4d2e0e7692a56a518d3a8eb0d7da8620e04
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-5DBTZF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-5DBTZF
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit for this task and rerun the affected verification."
  Findings: |-
    Result: pass
    Evidence: cargo test --offline --locked --lib world and the default workspace suite passed. The full release workspace passed 822 tests across all Cargo targets with ignored cases enabled. The WASM build, three Node audio tests and Chromium smoke passed. Synthetic and stock tests verify first-free issuance, stable operand resolution, resident-key ordering and unchanged production limits. Earlier aggregate counts in related task notes understated the printed Cargo totals by ten. git diff --check passed.
    Scope: src/world.rs, src/world/allocation.rs, src/world/allocation/admission.rs, src/world/allocation/tests.rs, src/world/initialization.rs, src/world/map/effects.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Represent gameplay capacity rules explicitly while separating backing storage from the original platform layout.

## Scope

src/world/allocation.rs and world lifecycle and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Represent gameplay capacity rules explicitly while separating backing storage from the original platform layout.

## Verify Steps

1. Run cargo test --offline --locked --lib world; cargo test --offline --locked --workspace. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:39:49.674Z — VERIFY — ok

By: CODER

Note: cargo test --offline --locked --lib world and the default workspace suite passed. The full release workspace passed 822 tests across all Cargo targets with ignored cases enabled. The WASM build, three Node audio tests and Chromium smoke passed. Synthetic and stock tests verify first-free issuance, stable operand resolution, resident-key ordering and unchanged production limits. Earlier aggregate counts in related task notes understated the printed Cargo totals by ten. git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:39:48.698Z, excerpt_hash=sha256:322abddff216896f11dbf8f30c45604f825ea370456dec60058b90d130a3069d

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-5DBTZF/blueprint/resolved-snapshot.json
- old_digest: 4b53183308e1d4b974a753184538a4d2e0e7692a56a518d3a8eb0d7da8620e04
- current_digest: 4b53183308e1d4b974a753184538a4d2e0e7692a56a518d3a8eb0d7da8620e04
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-5DBTZF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-5DBTZF
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit for this task and rerun the affected verification.

## Findings

Result: pass
Evidence: cargo test --offline --locked --lib world and the default workspace suite passed. The full release workspace passed 822 tests across all Cargo targets with ignored cases enabled. The WASM build, three Node audio tests and Chromium smoke passed. Synthetic and stock tests verify first-free issuance, stable operand resolution, resident-key ordering and unchanged production limits. Earlier aggregate counts in related task notes understated the printed Cargo totals by ten. git diff --check passed.
Scope: src/world.rs, src/world/allocation.rs, src/world/allocation/admission.rs, src/world/allocation/tests.rs, src/world/initialization.rs, src/world/map/effects.rs
No extracted or ROM data were added.
