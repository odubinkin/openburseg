---
id: "202612160441-ZWA5ZE"
title: "Reduce storage retained by retired mission actors"
result_summary: "share stable actor records across world snapshots"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612160441-5RRVMF"
  - "202612160441-AKSQJD"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:19:06.807Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:34:31.712Z"
  updated_by: "CODER"
  note: "The synthetic test shares 130 record pages across a trial and copies only two pages that change. Retired IDs and their records remain addressable. All 811 release workspace tests, including stock gameplay and long field issuance, passed. The offline WASM build, Node audio tests and Chromium smoke passed. The source checker and git diff --check passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:34:32.458Z"
  updated_by: "EVALUATOR"
  note: "share stable actor records across world snapshots"
  evaluated_sha: "0694e6428924ccf7165e8402c96f0c8aa2e2d4d8"
  blueprint_digest: "10f0e723efbc9c33ad9a12818212e5adbebe38a17802740f40f2ad7ddaaedd5d"
  evidence_refs:
    - ".agentplane/tasks/202612160441-ZWA5ZE/README.md"
    - ".agentplane/tasks/202612160441-ZWA5ZE/quality/20261216-053432458-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-ZWA5ZE/quality/20261216-053432458-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-ZWA5ZE/quality/20261216-053432458-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-ZWA5ZE/blueprint/resolved-snapshot.json"
    - "src/world.rs"
    - "0694e6428924ccf7165e8402c96f0c8aa2e2d4d8"
  findings:
    - "The synthetic test shares 130 record pages across a trial and copies only two pages that change. Retired IDs and their records remain addressable. All 811 release workspace tests, including stock gameplay and long field issuance, passed. The offline WASM build, Node audio tests and Chromium smoke passed. The source checker and git diff --check passed."
commit:
  hash: "0694e6428924ccf7165e8402c96f0c8aa2e2d4d8"
  message: "🧩 ZWA5ZE code: share stable actor records across world snapshots"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: The synthetic test shares 130 record pages across a trial and copies only two pages that change. Retired IDs and their records remain addressable. All 811 release workspace tests, including stock gameplay and long field issuance, passed. The offline WASM build, Node audio tests and Chromium smoke passed. The source checker and git diff --check passed."
events:
  -
    type: "status"
    at: "2026-12-16T05:19:08.452Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:34:31.712Z"
    author: "CODER"
    state: "ok"
    note: "The synthetic test shares 130 record pages across a trial and copies only two pages that change. Retired IDs and their records remain addressable. All 811 release workspace tests, including stock gameplay and long field issuance, passed. The offline WASM build, Node audio tests and Chromium smoke passed. The source checker and git diff --check passed."
  -
    type: "status"
    at: "2026-12-16T05:34:35.530Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: The synthetic test shares 130 record pages across a trial and copies only two pages that change. Retired IDs and their records remain addressable. All 811 release workspace tests, including stock gameplay and long field issuance, passed. The offline WASM build, Node audio tests and Chromium smoke passed. The source checker and git diff --check passed."
doc_version: 3
doc_updated_at: "2026-12-16T05:34:35.531Z"
doc_updated_by: "CODER"
description: "Inventory retained reads, compact payload storage and preserve identity resolution, active order and callback behavior."
sections:
  Summary: "Inventory retained reads, compact payload storage and preserve identity resolution, active order and callback behavior."
  Scope: "src/world actor allocation, storage, lifecycle and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Inventory retained reads, compact payload storage and preserve identity resolution, active order and callback behavior."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib world. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:34:31.712Z — VERIFY — ok

    By: CODER

    Note: The synthetic test shares 130 record pages across a trial and copies only two pages that change. Retired IDs and their records remain addressable. All 811 release workspace tests, including stock gameplay and long field issuance, passed. The offline WASM build, Node audio tests and Chromium smoke passed. The source checker and git diff --check passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:34:31.423Z, excerpt_hash=sha256:712831096ffb1e94bae02fc4f38f99f4bd9dc88a11080d839557bfd4f544846c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-ZWA5ZE/blueprint/resolved-snapshot.json
    - old_digest: 10f0e723efbc9c33ad9a12818212e5adbebe38a17802740f40f2ad7ddaaedd5d
    - current_digest: 10f0e723efbc9c33ad9a12818212e5adbebe38a17802740f40f2ad7ddaaedd5d
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-ZWA5ZE

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-ZWA5ZE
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
    Evidence: The synthetic test shares 130 record pages across a trial and copies only two pages that change. Retired IDs and their records remain addressable. All 811 release workspace tests, including stock gameplay and long field issuance, passed. The offline WASM build, Node audio tests and Chromium smoke passed. The source checker and git diff --check passed.
    Scope: src/world.rs, src/world/actor_records.rs, src/world/allocation/admission.rs, src/world/combat/damage/release.rs, src/world/combat/effect.rs, src/world/combat/projectile/firing_tests.rs, src/world/control/tests.rs, src/world/economy.rs, src/world/initialization.rs, src/world/live/tests.rs, src/world/map.rs, src/world/map/effects.rs, src/world/palace.rs, src/world/scripts.rs, src/world/visibility.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Inventory retained reads, compact payload storage and preserve identity resolution, active order and callback behavior.

## Scope

src/world actor allocation, storage, lifecycle and tests. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Inventory retained reads, compact payload storage and preserve identity resolution, active order and callback behavior.

## Verify Steps

1. Run cargo test --offline --locked --lib world. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:34:31.712Z — VERIFY — ok

By: CODER

Note: The synthetic test shares 130 record pages across a trial and copies only two pages that change. Retired IDs and their records remain addressable. All 811 release workspace tests, including stock gameplay and long field issuance, passed. The offline WASM build, Node audio tests and Chromium smoke passed. The source checker and git diff --check passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:34:31.423Z, excerpt_hash=sha256:712831096ffb1e94bae02fc4f38f99f4bd9dc88a11080d839557bfd4f544846c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-ZWA5ZE/blueprint/resolved-snapshot.json
- old_digest: 10f0e723efbc9c33ad9a12818212e5adbebe38a17802740f40f2ad7ddaaedd5d
- current_digest: 10f0e723efbc9c33ad9a12818212e5adbebe38a17802740f40f2ad7ddaaedd5d
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-ZWA5ZE

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-ZWA5ZE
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
Evidence: The synthetic test shares 130 record pages across a trial and copies only two pages that change. Retired IDs and their records remain addressable. All 811 release workspace tests, including stock gameplay and long field issuance, passed. The offline WASM build, Node audio tests and Chromium smoke passed. The source checker and git diff --check passed.
Scope: src/world.rs, src/world/actor_records.rs, src/world/allocation/admission.rs, src/world/combat/damage/release.rs, src/world/combat/effect.rs, src/world/combat/projectile/firing_tests.rs, src/world/control/tests.rs, src/world/economy.rs, src/world/initialization.rs, src/world/live/tests.rs, src/world/map.rs, src/world/map/effects.rs, src/world/palace.rs, src/world/scripts.rs, src/world/visibility.rs
No extracted or ROM data were added.
