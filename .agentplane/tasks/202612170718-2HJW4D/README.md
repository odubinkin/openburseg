---
id: "202612170718-2HJW4D"
title: "Keep the retained battlefield through scene changes"
result_summary: "Unified battle transitions and qualified victory and defeat fades on the native and software paths."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612170718-FTMJ02"
  - "202612170718-PFA85V"
  - "202612170718-YRK4K3"
tags:
  - "code"
verify:
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:41.953Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T08:14:15.952Z"
  updated_by: "CODER"
  note: "Verified: desktop victory and defeat callbacks, pinned world and HUD fades, graphical host regressions and public source provenance."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T08:14:16.684Z"
  updated_by: "EVALUATOR"
  note: "One battlefield presentation path supports retained transitions and same-observation fallback."
  evaluated_sha: "9b24c3fa2db5addf1cea15b628d26404dc1c3fb1"
  blueprint_digest: "a651b1fa422765aee6e76fce2a51e3c0166c4ce005d4eec043c8e163c2176182"
  evidence_refs:
    - ".agentplane/tasks/202612170718-2HJW4D/README.md"
    - ".agentplane/tasks/202612170718-2HJW4D/quality/20261217-081416684-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170718-2HJW4D/quality/20261217-081416684-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170718-2HJW4D/quality/20261217-081416684-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170718-2HJW4D/blueprint/resolved-snapshot.json"
    - "docs/render-audit.md"
  findings:
    - "Reviewed host handoff, procedural ink at black, and published-world retention on device failure."
commit:
  hash: "9b24c3fa2db5addf1cea15b628d26404dc1c3fb1"
  message: "✨ 2HJW4D code: keep battlefield projection through transitions"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: retained battlefield transitions preserve projection and recover the same published fade."
events:
  -
    type: "status"
    at: "2026-12-17T08:00:27.178Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T08:14:15.952Z"
    author: "CODER"
    state: "ok"
    note: "Verified: desktop victory and defeat callbacks, pinned world and HUD fades, graphical host regressions and public source provenance."
  -
    type: "status"
    at: "2026-12-17T08:14:34.592Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: retained battlefield transitions preserve projection and recover the same published fade."
doc_version: 3
doc_updated_at: "2026-12-17T08:14:34.593Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 05. Route entry, panel, pause, restoration, ceremony and fade through one battlefield presentation path with exact Software Classic recovery."
sections:
  Summary: "Refactoring 04 block 05. Route entry, panel, pause, restoration, ceremony and fade through one battlefield presentation path with exact Software Classic recovery."
  Scope: "host battlefield presentation, entry, pause, production, campaign results, fallback and associated regression tests. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Exercise victory, defeat, entry, panel and pause round trips, first/restored/last scene, every fade step and hold, and read-only recovery on Software Classic. Verify extent and backend separately."
  Verify Steps: |-
    Exercise victory, defeat, entry, panel and pause round trips, first/restored/last scene, every fade step and hold, and read-only recovery on Software Classic. Verify extent and backend separately.

    - `cargo test --locked --offline --features graphical,test-support`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: |-
    Graphical/test-support suite passed with 716 library and 38 host tests. Desktop release audit completed 204 battlefield observations for each outcome, 24 fade observations per outcome, exact Classic and 480 × 352 Extended world and HUD comparisons, and in-memory same-observation fallback. Public provenance covered 388 paths. Source-check and staged diff checks passed.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T08:14:15.952Z — VERIFY — ok

    By: CODER

    Note: Verified: desktop victory and defeat callbacks, pinned world and HUD fades, graphical host regressions and public source provenance.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T08:14:15.413Z, excerpt_hash=sha256:dea1a33061ffedbabc5711dd39f4fc75c8d281f0b748d79f310b593fb4b5c080

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-2HJW4D/blueprint/resolved-snapshot.json
    - old_digest: a651b1fa422765aee6e76fce2a51e3c0166c4ce005d4eec043c8e163c2176182
    - current_digest: a651b1fa422765aee6e76fce2a51e3c0166c4ce005d4eec043c8e163c2176182
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170718-2HJW4D

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170718-2HJW4D
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "The procedural white reaches black in the equal-palette hold even with a sparse authored palette. Extended targets and the outgoing projection stay active through the final battlefield step. Authored loading, banner and panel layouts still use their fixed-size screen path. The campaign workload uses injected context failure and does not destroy the real window context."
id_source: "generated"
---
## Summary

Refactoring 04 block 05. Route entry, panel, pause, restoration, ceremony and fade through one battlefield presentation path with exact Software Classic recovery.

## Scope

host battlefield presentation, entry, pause, production, campaign results, fallback and associated regression tests. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Exercise victory, defeat, entry, panel and pause round trips, first/restored/last scene, every fade step and hold, and read-only recovery on Software Classic. Verify extent and backend separately.

## Verify Steps

Exercise victory, defeat, entry, panel and pause round trips, first/restored/last scene, every fade step and hold, and read-only recovery on Software Classic. Verify extent and backend separately.

- `cargo test --locked --offline --features graphical,test-support`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Graphical/test-support suite passed with 716 library and 38 host tests. Desktop release audit completed 204 battlefield observations for each outcome, 24 fade observations per outcome, exact Classic and 480 × 352 Extended world and HUD comparisons, and in-memory same-observation fallback. Public provenance covered 388 paths. Source-check and staged diff checks passed.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T08:14:15.952Z — VERIFY — ok

By: CODER

Note: Verified: desktop victory and defeat callbacks, pinned world and HUD fades, graphical host regressions and public source provenance.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T08:14:15.413Z, excerpt_hash=sha256:dea1a33061ffedbabc5711dd39f4fc75c8d281f0b748d79f310b593fb4b5c080

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-2HJW4D/blueprint/resolved-snapshot.json
- old_digest: a651b1fa422765aee6e76fce2a51e3c0166c4ce005d4eec043c8e163c2176182
- current_digest: a651b1fa422765aee6e76fce2a51e3c0166c4ce005d4eec043c8e163c2176182
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170718-2HJW4D

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170718-2HJW4D
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files.

## Findings

The procedural white reaches black in the equal-palette hold even with a sparse authored palette. Extended targets and the outgoing projection stay active through the final battlefield step. Authored loading, banner and panel layouts still use their fixed-size screen path. The campaign workload uses injected context failure and does not destroy the real window context.
