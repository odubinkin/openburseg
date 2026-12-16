---
id: "202612160545-YT6WZJ"
title: "Remove prolonged black waits when returning from menus"
result_summary: "publish the battlefield promptly on menu return"
status: "DONE"
priority: "high"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612160441-804MC9"
  - "202612160521-1FN8CF"
tags:
  - "code"
  - "refactoring-01"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T05:46:18.914Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T05:55:04.875Z"
  updated_by: "CODER"
  note: "Settings, construction yard and Starport host regressions resume within 12 synthetic 20 ms frames and present at most two black frames. 19 retained-projection tests pass. Full serial release workspace pass: 822 tests plus doctest targets, no failures, including ignored local-data cases. Offline WASM build and all three worklet tests pass; real Chromium resumes gameplay and observes FM and PCM. Source and routing checks pass."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T05:55:05.608Z"
  updated_by: "EVALUATOR"
  note: "publish the battlefield promptly on menu return"
  evaluated_sha: "d5be0e8ee0eeed111005568f3bbcb2feb3dd4159"
  blueprint_digest: "15ae77e99c90d29c2024c812c23e1ed155268d82860038bbdd28c96dde118e4e"
  evidence_refs:
    - ".agentplane/tasks/202612160545-YT6WZJ/README.md"
    - ".agentplane/tasks/202612160545-YT6WZJ/quality/20261216-055505608-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612160545-YT6WZJ/quality/20261216-055505608-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612160545-YT6WZJ/quality/20261216-055505608-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612160545-YT6WZJ/blueprint/resolved-snapshot.json"
    - "src/bin/host/entry.rs"
    - "d5be0e8ee0eeed111005568f3bbcb2feb3dd4159"
  findings:
    - "Settings, construction yard and Starport host regressions resume within 12 synthetic 20 ms frames and present at most two black frames. 19 retained-projection tests pass. Full serial release workspace pass: 822 tests plus doctest targets, no failures, including ignored local-data cases. Offline WASM build and all three worklet tests pass; real Chromium resumes gameplay and observes FM and PCM. Source and routing checks pass."
commit:
  hash: "d5be0e8ee0eeed111005568f3bbcb2feb3dd4159"
  message: "🧩 YT6WZJ code: publish the battlefield promptly on menu return"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: Settings, construction yard and Starport host regressions resume within 12 synthetic 20 ms frames and present at most two black frames. 19 retained-projection tests pass. Full serial release workspace pass: 822 tests plus doctest targets, no failures, including ignored local-data cases. Offline WASM build and all three worklet tests pass; real Chromium resumes gameplay and observes FM and PCM. Source and routing checks pass."
events:
  -
    type: "status"
    at: "2026-12-16T05:46:21.878Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-16T05:55:04.875Z"
    author: "CODER"
    state: "ok"
    note: "Settings, construction yard and Starport host regressions resume within 12 synthetic 20 ms frames and present at most two black frames. 19 retained-projection tests pass. Full serial release workspace pass: 822 tests plus doctest targets, no failures, including ignored local-data cases. Offline WASM build and all three worklet tests pass; real Chromium resumes gameplay and observes FM and PCM. Source and routing checks pass."
  -
    type: "status"
    at: "2026-12-16T05:55:08.630Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Settings, construction yard and Starport host regressions resume within 12 synthetic 20 ms frames and present at most two black frames. 19 retained-projection tests pass. Full serial release workspace pass: 822 tests plus doctest targets, no failures, including ignored local-data cases. Offline WASM build and all three worklet tests pass; real Chromium resumes gameplay and observes FM and PCM. Source and routing checks pass."
doc_version: 3
doc_updated_at: "2026-12-16T05:55:08.631Z"
doc_updated_by: "CODER"
description: "Replace historical asset-transfer waits with in-memory battlefield publication and use the short fade for in-mission menu exits."
sections:
  Summary: "Remove the long black pause when returning to the battlefield from Settings, product, or Starport menus."
  Scope: "Mission return publication, transition pacing in Settings and panel hosts, and corresponding game and browser checks. Keep asset preparation, sounds, saved input passes and mission actors intact."
  Plan: "Remove elapsed waits for decoded battlefield resources and verify a timely return from menus."
  Verify Steps: |-
    1. Run targeted native Settings, production and Starport return tests and synthetic retained-callback tests. Expect a prompt visible return and no interrupted actor replay.
    2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures.
    3. Run the offline WASM build, node --test web/audio.test.cjs, and the Chromium smoke test. Expect gameplay to resume and FM/PCM audio to remain present.
    4. Run git diff --check and the source checker. Verify that no proprietary data is in the patch.
  Verification: |-
    Pending.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T05:55:04.875Z — VERIFY — ok

    By: CODER

    Note: Settings, construction yard and Starport host regressions resume within 12 synthetic 20 ms frames and present at most two black frames. 19 retained-projection tests pass. Full serial release workspace pass: 822 tests plus doctest targets, no failures, including ignored local-data cases. Offline WASM build and all three worklet tests pass; real Chromium resumes gameplay and observes FM and PCM. Source and routing checks pass.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:55:04.622Z, excerpt_hash=sha256:8180d04a0149bf545d6f5c8ac8c9482e70492158dfff43d9249cfa6ea7fc76c2

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160545-YT6WZJ/blueprint/resolved-snapshot.json
    - old_digest: 15ae77e99c90d29c2024c812c23e1ed155268d82860038bbdd28c96dde118e4e
    - current_digest: 15ae77e99c90d29c2024c812c23e1ed155268d82860038bbdd28c96dde118e4e
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612160545-YT6WZJ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612160545-YT6WZJ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the menu return implementation commit and rerun the full suite."
  Findings: |-
    Result: pass
    Evidence: Settings, construction yard and Starport host regressions resume within 12 synthetic 20 ms frames and present at most two black frames. 19 retained-projection tests pass. Full serial release workspace pass: 822 tests plus doctest targets, no failures, including ignored local-data cases. Offline WASM build and all three worklet tests pass; real Chromium resumes gameplay and observes FM and PCM. Source and routing checks pass.
    Scope: src/bin/host/entry.rs, src/bin/host/gameplay.rs, src/bin/host/mod.rs, src/bin/host/panel_transition.rs, src/bin/host/screens.rs, src/bin/host/tests.rs, src/pause.rs, src/presentation/live/frames/modal.rs, src/presentation/live/frames/tests.rs, src/presentation/live/frames/tests/modal_callbacks.rs, src/presentation/palette.rs, src/world/scheduler/panel.rs
    No extracted or ROM data were added.
id_source: "generated"
---
## Summary

Remove the long black pause when returning to the battlefield from Settings, product, or Starport menus.

## Scope

Mission return publication, transition pacing in Settings and panel hosts, and corresponding game and browser checks. Keep asset preparation, sounds, saved input passes and mission actors intact.

## Plan

Remove elapsed waits for decoded battlefield resources and verify a timely return from menus.

## Verify Steps

1. Run targeted native Settings, production and Starport return tests and synthetic retained-callback tests. Expect a prompt visible return and no interrupted actor replay.
2. Run cargo test --offline --locked --workspace --all-features --release --no-fail-fast -- --include-ignored. Expect zero failures.
3. Run the offline WASM build, node --test web/audio.test.cjs, and the Chromium smoke test. Expect gameplay to resume and FM/PCM audio to remain present.
4. Run git diff --check and the source checker. Verify that no proprietary data is in the patch.

## Verification

Pending.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T05:55:04.875Z — VERIFY — ok

By: CODER

Note: Settings, construction yard and Starport host regressions resume within 12 synthetic 20 ms frames and present at most two black frames. 19 retained-projection tests pass. Full serial release workspace pass: 822 tests plus doctest targets, no failures, including ignored local-data cases. Offline WASM build and all three worklet tests pass; real Chromium resumes gameplay and observes FM and PCM. Source and routing checks pass.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T05:55:04.622Z, excerpt_hash=sha256:8180d04a0149bf545d6f5c8ac8c9482e70492158dfff43d9249cfa6ea7fc76c2

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612160545-YT6WZJ/blueprint/resolved-snapshot.json
- old_digest: 15ae77e99c90d29c2024c812c23e1ed155268d82860038bbdd28c96dde118e4e
- current_digest: 15ae77e99c90d29c2024c812c23e1ed155268d82860038bbdd28c96dde118e4e
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612160545-YT6WZJ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612160545-YT6WZJ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the menu return implementation commit and rerun the full suite.

## Findings

Result: pass
Evidence: Settings, construction yard and Starport host regressions resume within 12 synthetic 20 ms frames and present at most two black frames. 19 retained-projection tests pass. Full serial release workspace pass: 822 tests plus doctest targets, no failures, including ignored local-data cases. Offline WASM build and all three worklet tests pass; real Chromium resumes gameplay and observes FM and PCM. Source and routing checks pass.
Scope: src/bin/host/entry.rs, src/bin/host/gameplay.rs, src/bin/host/mod.rs, src/bin/host/panel_transition.rs, src/bin/host/screens.rs, src/bin/host/tests.rs, src/pause.rs, src/presentation/live/frames/modal.rs, src/presentation/live/frames/tests.rs, src/presentation/live/frames/tests/modal_callbacks.rs, src/presentation/palette.rs, src/world/scheduler/panel.rs
No extracted or ROM data were added.
