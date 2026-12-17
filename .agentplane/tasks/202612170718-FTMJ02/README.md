---
id: "202612170718-FTMJ02"
title: "Pair projection and input with the displayed observation"
result_summary: "Pair battlefield capture and input with displayed observations"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612170718-ERHRS6"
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
  updated_at: "2026-12-17T07:18:41.723Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T08:00:14.245Z"
  updated_by: "CODER"
  note: "Verified: graphical host, library, exact desktop GPU audit without reload overscan, source check and public provenance all pass."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T08:00:14.826Z"
  updated_by: "EVALUATOR"
  note: "Displayed input and immutable capture use the appropriate observation boundaries."
  evaluated_sha: "84d7a075ab7d7c0b821384b24fa8e53e532a543b"
  blueprint_digest: "8a449191f9e4379aa827e8efaf3cb1452e427222772a83c3d6266eb51680f9a9"
  evidence_refs:
    - ".agentplane/tasks/202612170718-FTMJ02/README.md"
    - ".agentplane/tasks/202612170718-FTMJ02/quality/20261217-080014826-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170718-FTMJ02/quality/20261217-080014826-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170718-FTMJ02/quality/20261217-080014826-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170718-FTMJ02/blueprint/resolved-snapshot.json"
    - "Focused renderer hold/restore test, published radar hit test, semantic replay and desktop parity."
  findings:
    - "A larger resize holds the old pair; reload and region restoration seed complete Extended coverage. Replay changes are confined to the post-reload display digest."
commit:
  hash: "84d7a075ab7d7c0b821384b24fa8e53e532a543b"
  message: "✨ FTMJ02 code: pair battlefield capture and input with display observations"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: the published camera determines captured terrain, sprite anchors and drawing, and host input follows the last completed projection."
events:
  -
    type: "status"
    at: "2026-12-17T07:51:26.135Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T08:00:14.245Z"
    author: "CODER"
    state: "ok"
    note: "Verified: graphical host, library, exact desktop GPU audit without reload overscan, source check and public provenance all pass."
  -
    type: "status"
    at: "2026-12-17T08:00:15.735Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: the published camera determines captured terrain, sprite anchors and drawing, and host input follows the last completed projection."
doc_version: 3
doc_updated_at: "2026-12-17T08:00:15.736Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 04. Latch input against the displayed projection and derive capture and redraw from the published camera and region, including resize and restoration."
sections:
  Summary: "Refactoring 04 block 04. Latch input against the displayed projection and derive capture and redraw from the published camera and region, including resize and restoration."
  Scope: "battlefield publication, view math, host input and projection, mission entry and save restore, synthetic replay and audit checks. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Check pan, reversal, edge scroll, radar jump, shake, multiple ticks, idle, zoom, resize and region restore against the presented publication. Verify placement validity and cell are paired and picking uses the last displayed view."
  Verify Steps: |-
    Check pan, reversal, edge scroll, radar jump, shake, multiple ticks, idle, zoom, resize and region restore against the presented publication. Verify placement validity and cell are paired and picking uses the last displayed view.

    - `cargo test --locked --offline --features graphical,test-support`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: |-
    Pass: cargo test --locked --offline --features graphical,test-support (715 library and 38 graphical host tests).
    Pass: cargo run --locked --offline --release --features graphical,test-support --example render_audit (120 paired observations, including exact unpadded scrolling and reload).
    Pass: cargo run --locked --offline -q -p openburseg-source-check.
    Pass: python3 -B tools/provenance.py public (387 paths).
    Pass: git diff --check and git diff --cached --check. Reviewed all staged paths and contents.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T08:00:14.245Z — VERIFY — ok

    By: CODER

    Note: Verified: graphical host, library, exact desktop GPU audit without reload overscan, source check and public provenance all pass.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T08:00:13.898Z, excerpt_hash=sha256:15497e6dfd8cc7b4cf1d3e4c30109e4fc43a45b9c8445bf1664794235822fab0

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-FTMJ02/blueprint/resolved-snapshot.json
    - old_digest: 8a449191f9e4379aa827e8efaf3cb1452e427222772a83c3d6266eb51680f9a9
    - current_digest: 8a449191f9e4379aa827e8efaf3cb1452e427222772a83c3d6266eb51680f9a9
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170718-FTMJ02

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170718-FTMJ02
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "The paired audit no longer asks for the old two-cell overscan, and verifies exact capture coverage for the displayed camera. The authored native display digest from observation 81 onward changes because reload seeds new display history from the replacement world. The interval before reload and all non-display fields matched their existing expectations. The host test pins a smaller picture when a resize needs wider coverage and verifies the new projection after a later publication and the first Extended picture in a restored centered region."
id_source: "generated"
---
## Summary

Refactoring 04 block 04. Latch input against the displayed projection and derive capture and redraw from the published camera and region, including resize and restoration.

## Scope

battlefield publication, view math, host input and projection, mission entry and save restore, synthetic replay and audit checks. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Check pan, reversal, edge scroll, radar jump, shake, multiple ticks, idle, zoom, resize and region restore against the presented publication. Verify placement validity and cell are paired and picking uses the last displayed view.

## Verify Steps

Check pan, reversal, edge scroll, radar jump, shake, multiple ticks, idle, zoom, resize and region restore against the presented publication. Verify placement validity and cell are paired and picking uses the last displayed view.

- `cargo test --locked --offline --features graphical,test-support`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Pass: cargo test --locked --offline --features graphical,test-support (715 library and 38 graphical host tests).
Pass: cargo run --locked --offline --release --features graphical,test-support --example render_audit (120 paired observations, including exact unpadded scrolling and reload).
Pass: cargo run --locked --offline -q -p openburseg-source-check.
Pass: python3 -B tools/provenance.py public (387 paths).
Pass: git diff --check and git diff --cached --check. Reviewed all staged paths and contents.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T08:00:14.245Z — VERIFY — ok

By: CODER

Note: Verified: graphical host, library, exact desktop GPU audit without reload overscan, source check and public provenance all pass.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T08:00:13.898Z, excerpt_hash=sha256:15497e6dfd8cc7b4cf1d3e4c30109e4fc43a45b9c8445bf1664794235822fab0

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-FTMJ02/blueprint/resolved-snapshot.json
- old_digest: 8a449191f9e4379aa827e8efaf3cb1452e427222772a83c3d6266eb51680f9a9
- current_digest: 8a449191f9e4379aa827e8efaf3cb1452e427222772a83c3d6266eb51680f9a9
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170718-FTMJ02

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170718-FTMJ02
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

The paired audit no longer asks for the old two-cell overscan, and verifies exact capture coverage for the displayed camera. The authored native display digest from observation 81 onward changes because reload seeds new display history from the replacement world. The interval before reload and all non-display fields matched their existing expectations. The host test pins a smaller picture when a resize needs wider coverage and verifies the new projection after a later publication and the first Extended picture in a restored centered region.
