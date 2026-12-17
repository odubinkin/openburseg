---
id: "202612171300-WRVC49"
title: "Match modern group selection to battlefield graphics"
result_summary: "Matched radar stroke, stock markers and command cursor, and added live group count beside the portrait."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T13:00:39.474Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T13:05:25.680Z"
  updated_by: "CODER"
  note: "All 765 active tests and native build passed. Reviewed source-only index. No ROM content or extracted artwork."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T13:05:40.963Z"
  updated_by: "EVALUATOR"
  note: "All requested selection visuals are covered by synthetic tests and the graphical build."
  evaluated_sha: "1593c13ee251b54b63fa55086c6c835ebc7a13c4"
  blueprint_digest: "113f6c8f78c8bda0b6b507ee4c108438d42151ae13be515570496817157afe1a"
  evidence_refs:
    - ".agentplane/tasks/202612171300-WRVC49/README.md"
    - ".agentplane/tasks/202612171300-WRVC49/quality/20261217-130540963-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171300-WRVC49/quality/20261217-130540963-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171300-WRVC49/quality/20261217-130540963-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171300-WRVC49/blueprint/resolved-snapshot.json"
    - "src/presentation/live/frames/tests/selection.rs"
    - "src/presentation/live/view.rs"
    - "src/bin/host/tests/pointer.rs"
  findings:
    - "Drag and radar use shared edge geometry. Additional markers use the same admitted sprite and blink phase. The portrait count uses loaded credit tiles with independent HUD placement. The default cursor switches to the stock command sprite."
commit:
  hash: "1593c13ee251b54b63fa55086c6c835ebc7a13c4"
  message: "✨ WRVC49 code: render stock group markers, command cursor and HUD count"
comments:
  -
    author: "CODER"
    body: "Start: Update modern selection visuals and cover the new HUD behavior with synthetic tests."
  -
    author: "CODER"
    body: "Verified: Synthetic selection and HUD regressions, native graphical build and resource audit passed."
events:
  -
    type: "status"
    at: "2026-12-17T13:00:40.147Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Update modern selection visuals and cover the new HUD behavior with synthetic tests."
  -
    type: "verify"
    at: "2026-12-17T13:05:25.680Z"
    author: "CODER"
    state: "ok"
    note: "All 765 active tests and native build passed. Reviewed source-only index. No ROM content or extracted artwork."
  -
    type: "status"
    at: "2026-12-17T13:05:41.783Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Synthetic selection and HUD regressions, native graphical build and resource audit passed."
doc_version: 3
doc_updated_at: "2026-12-17T13:05:41.784Z"
doc_updated_by: "CODER"
description: "Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets."
sections:
  Summary: |-
    Match modern group selection to battlefield graphics

    Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets.
  Scope: |-
    - In scope: Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets.
    - Out of scope: unrelated refactors not required for "Match modern group selection to battlefield graphics".
  Plan: "Reuse radar outline style, emit native selection pieces for the group, restore command cursor and use HUD digits for live group size. Validate both projection paths on synthetic inputs."
  Verify Steps: |-
    1. Run cargo test --offline --locked -p openburseg --features graphical --lib --bins for synthetic frame, HUD, pointer and regression checks.
    2. Run cargo check --offline --locked -p openburseg --features graphical --bins for native rendering.
    3. Check git diff --cached --check and staged paths for source only, no ROM content.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T13:05:25.680Z — VERIFY — ok

    By: CODER

    Note: All 765 active tests and native build passed. Reviewed source-only index. No ROM content or extracted artwork.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:05:25.254Z, excerpt_hash=sha256:40e7dd0cc2f6ee0c0682a4010bd808a98bff2704ba6b0bdf0792a024a6fec7f6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171300-WRVC49/blueprint/resolved-snapshot.json
    - old_digest: 113f6c8f78c8bda0b6b507ee4c108438d42151ae13be515570496817157afe1a
    - current_digest: 113f6c8f78c8bda0b6b507ee4c108438d42151ae13be515570496817157afe1a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171300-WRVC49

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171300-WRVC49
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo test --offline --locked -p openburseg --features graphical --lib --bins
    Result: pass
    Evidence: 721 library, 43 graphical and 1 CLI tests passed. 94 ignored by default.
    Scope: Synthetic drag spans and white ink, fractional DPI, command cursor for both hands, synchronized stock markers with independent clipping, one and two digit credit glyphs and count removal.

    Command: cargo check --offline --locked -p openburseg --features graphical --bins
    Result: pass
    Evidence: Native graphical dev build completed.
    Scope: Graphical and CLI paths. No interactive playthrough with local assets.

    Command: git diff --cached --stat && git diff --cached --check
    Result: pass
    Evidence: Ten Rust files only, no whitespace issues or embedded resources.
    Scope: Implementation index on controls.
id_source: "generated"
---
## Summary

Match modern group selection to battlefield graphics

Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets.

## Scope

- In scope: Use radar stroke for drag, stock selection markers and command cursor, and an in-game count next to the portrait. Synthetic tests without ROM assets.
- Out of scope: unrelated refactors not required for "Match modern group selection to battlefield graphics".

## Plan

Reuse radar outline style, emit native selection pieces for the group, restore command cursor and use HUD digits for live group size. Validate both projection paths on synthetic inputs.

## Verify Steps

1. Run cargo test --offline --locked -p openburseg --features graphical --lib --bins for synthetic frame, HUD, pointer and regression checks.
2. Run cargo check --offline --locked -p openburseg --features graphical --bins for native rendering.
3. Check git diff --cached --check and staged paths for source only, no ROM content.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T13:05:25.680Z — VERIFY — ok

By: CODER

Note: All 765 active tests and native build passed. Reviewed source-only index. No ROM content or extracted artwork.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T13:05:25.254Z, excerpt_hash=sha256:40e7dd0cc2f6ee0c0682a4010bd808a98bff2704ba6b0bdf0792a024a6fec7f6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171300-WRVC49/blueprint/resolved-snapshot.json
- old_digest: 113f6c8f78c8bda0b6b507ee4c108438d42151ae13be515570496817157afe1a
- current_digest: 113f6c8f78c8bda0b6b507ee4c108438d42151ae13be515570496817157afe1a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171300-WRVC49

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171300-WRVC49
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --offline --locked -p openburseg --features graphical --lib --bins
Result: pass
Evidence: 721 library, 43 graphical and 1 CLI tests passed. 94 ignored by default.
Scope: Synthetic drag spans and white ink, fractional DPI, command cursor for both hands, synchronized stock markers with independent clipping, one and two digit credit glyphs and count removal.

Command: cargo check --offline --locked -p openburseg --features graphical --bins
Result: pass
Evidence: Native graphical dev build completed.
Scope: Graphical and CLI paths. No interactive playthrough with local assets.

Command: git diff --cached --stat && git diff --cached --check
Result: pass
Evidence: Ten Rust files only, no whitespace issues or embedded resources.
Scope: Implementation index on controls.
