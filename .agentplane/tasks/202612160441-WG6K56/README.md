---
id: "202612160441-WG6K56"
title: "Share complete graphic updates across publications"
result_summary: "reuse immutable sources for repeated graphic updates"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612160441-7BN7BV"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:04:02.712Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:09:14.934Z"
  updated_by: "CODER"
  note: "cargo test --offline --locked --lib presentation::live passed with a synthetic shared-buffer assertion and existing partial HUD and radar checks. Full release workspace tests passed all 807, including ignored cases. WASM packaging, three Node audio tests and the Chromium smoke passed. git diff --check passed and no game data was added."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:09:15.682Z"
  updated_by: "EVALUATOR"
  note: "reuse immutable sources for repeated graphic updates"
  evaluated_sha: "903cca182aff089d6c3ba4cbc65c7f06638c0192"
  blueprint_digest: "e01723c95b2a6767ac0e5d7644695e47cf2e447758f3bbb08756668f592582dd"
  evidence_refs:
    - ".agentplane/tasks/202612160441-WG6K56/README.md"
    - ".agentplane/tasks/202612160441-WG6K56/quality/20261216-050915682-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160441-WG6K56/quality/20261216-050915682-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160441-WG6K56/quality/20261216-050915682-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160441-WG6K56/blueprint/resolved-snapshot.json"
    - "src/battlefield/sprites.rs"
    - "903cca182aff089d6c3ba4cbc65c7f06638c0192"
  findings:
    - "cargo test --offline --locked --lib presentation::live passed with a synthetic shared-buffer assertion and existing partial HUD and radar checks. Full release workspace tests passed all 807, including ignored cases. WASM packaging, three Node audio tests and the Chromium smoke passed. git diff --check passed and no game data was added."
commit:
  hash: "903cca182aff089d6c3ba4cbc65c7f06638c0192"
  message: "🧩 WG6K56 code: reuse immutable sources for repeated graphic updates"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: cargo test --offline --locked --lib presentation::live passed with a synthetic shared-buffer assertion and existing partial HUD and radar checks. Full release workspace tests passed all 807, including ignored cases. WASM packaging, three Node audio tests and the Chromium smoke passed. git diff --check passed and no game data was added."
events:
  -
    type: "status"
    at: "2026-12-16T05:04:03.343Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:09:14.934Z"
    author: "CODER"
    state: "ok"
    note: "cargo test --offline --locked --lib presentation::live passed with a synthetic shared-buffer assertion and existing partial HUD and radar checks. Full release workspace tests passed all 807, including ignored cases. WASM packaging, three Node audio tests and the Chromium smoke passed. git diff --check passed and no game data was added."
  -
    type: "status"
    at: "2026-12-16T05:09:18.741Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: cargo test --offline --locked --lib presentation::live passed with a synthetic shared-buffer assertion and existing partial HUD and radar checks. Full release workspace tests passed all 807, including ignored cases. WASM packaging, three Node audio tests and the Chromium smoke passed. git diff --check passed and no game data was added."
doc_version: 3
doc_updated_at: "2026-12-16T05:09:18.741Z"
doc_updated_by: "CODER"
description: "Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish."
sections:
  Summary: "Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish."
  Scope: "src/presentation/live and sprite assets. Use synthetic fixtures only. Preserve gameplay, animations and sounds."
  Plan: "Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish."
  Verify Steps: |-
    1. Run cargo test --offline --locked --lib presentation::live. Verify the behavior in Summary using synthetic cases where available.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
    3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
    4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.
  Verification: |-
    Pending implementation.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:09:14.934Z — VERIFY — ok

    By: CODER

    Note: cargo test --offline --locked --lib presentation::live passed with a synthetic shared-buffer assertion and existing partial HUD and radar checks. Full release workspace tests passed all 807, including ignored cases. WASM packaging, three Node audio tests and the Chromium smoke passed. git diff --check passed and no game data was added.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:09:14.658Z, excerpt_hash=sha256:554e14420546ca61b761baad899f05530441f7ef47106a2ae5a88a672040e0b6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-WG6K56/blueprint/resolved-snapshot.json
    - old_digest: e01723c95b2a6767ac0e5d7644695e47cf2e447758f3bbb08756668f592582dd
    - current_digest: e01723c95b2a6767ac0e5d7644695e47cf2e447758f3bbb08756668f592582dd
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160441-WG6K56

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160441-WG6K56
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
    Evidence: cargo test --offline --locked --lib presentation::live passed with a synthetic shared-buffer assertion and existing partial HUD and radar checks. Full release workspace tests passed all 807, including ignored cases. WASM packaging, three Node audio tests and the Chromium smoke passed. git diff --check passed and no game data was added.
    Scope: src/battlefield/sprites.rs, src/presentation/live/images.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish.

## Scope

src/presentation/live and sprite assets. Use synthetic fixtures only. Preserve gameplay, animations and sounds.

## Plan

Share immutable replacements, preserve isolated patches and ensure all live animations, UI updates and effects can publish.

## Verify Steps

1. Run cargo test --offline --locked --lib presentation::live. Verify the behavior in Summary using synthetic cases where available.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures across the workspace and native host.
3. Run node --test web/audio.test.cjs, python3 tools/build_web.py, and PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs. Expect audio and interaction checks to pass in Chromium.
4. Run git diff --check and inspect staged paths for ROM bytes or extracted resources.

## Verification

Pending implementation.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:09:14.934Z — VERIFY — ok

By: CODER

Note: cargo test --offline --locked --lib presentation::live passed with a synthetic shared-buffer assertion and existing partial HUD and radar checks. Full release workspace tests passed all 807, including ignored cases. WASM packaging, three Node audio tests and the Chromium smoke passed. git diff --check passed and no game data was added.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:09:14.658Z, excerpt_hash=sha256:554e14420546ca61b761baad899f05530441f7ef47106a2ae5a88a672040e0b6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160441-WG6K56/blueprint/resolved-snapshot.json
- old_digest: e01723c95b2a6767ac0e5d7644695e47cf2e447758f3bbb08756668f592582dd
- current_digest: e01723c95b2a6767ac0e5d7644695e47cf2e447758f3bbb08756668f592582dd
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160441-WG6K56

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160441-WG6K56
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
Evidence: cargo test --offline --locked --lib presentation::live passed with a synthetic shared-buffer assertion and existing partial HUD and radar checks. Full release workspace tests passed all 807, including ignored cases. WASM packaging, three Node audio tests and the Chromium smoke passed. git diff --check passed and no game data was added.
Scope: src/battlefield/sprites.rs, src/presentation/live/images.rs
No extracted or ROM data were added.
