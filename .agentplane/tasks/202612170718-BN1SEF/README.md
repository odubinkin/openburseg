---
id: "202612170718-BN1SEF"
title: "Prove state and animation conformance on both maps"
result_summary: "Both map sizes pass paired state histories, targeted lifetimes, placement, retained transitions and sampling."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612170718-2HJW4D"
  - "202612170718-FTMJ02"
  - "202612170718-PFA85V"
  - "202612170718-YRK4K3"
tags:
  - "code"
verify:
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline -p openburseg --lib presentation::live::"
  - "cargo test --locked --offline -p openburseg --lib scheduler::replay_tests"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:42.298Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T08:30:22.810Z"
  updated_by: "CODER"
  note: "Verified: both map sizes, targeted lifetimes and wraps, independent fractional HUD sampling and unchanged semantic replay."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T08:30:24.045Z"
  updated_by: "EVALUATOR"
  note: "The authored matrix exercises the retained publication in both regions and catches a fractional HUD boundary defect."
  evaluated_sha: "9f5d80442466598c7736f6d3fdf8201d5c557086"
  blueprint_digest: "83b74e87c84c06b97f8eff09a29e3175f40edaa88275d0f1f8dc1e53541e3d4d"
  evidence_refs:
    - ".agentplane/tasks/202612170718-BN1SEF/README.md"
    - ".agentplane/tasks/202612170718-BN1SEF/quality/20261217-083024045-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170718-BN1SEF/quality/20261217-083024045-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170718-BN1SEF/quality/20261217-083024045-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170718-BN1SEF/blueprint/resolved-snapshot.json"
    - "docs/render-audit.md"
  findings:
    - "Checked lifetime and occurrence gates, synthesized inputs, exact Classic readback and independent Extended comparison."
commit:
  hash: "9f5d80442466598c7736f6d3fdf8201d5c557086"
  message: "✨ BN1SEF code: exercise battlefield state and animation on both maps"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: complete authored display loops on both map sizes and precise fractional HUD sampling."
events:
  -
    type: "status"
    at: "2026-12-17T08:14:53.310Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T08:30:22.810Z"
    author: "CODER"
    state: "ok"
    note: "Verified: both map sizes, targeted lifetimes and wraps, independent fractional HUD sampling and unchanged semantic replay."
  -
    type: "status"
    at: "2026-12-17T08:30:47.322Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: complete authored display loops on both map sizes and precise fractional HUD sampling."
doc_version: 3
doc_updated_at: "2026-12-17T08:30:47.324Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 06. Cover the specified unit, effect, terrain, building, selection, HUD, radar and scene lifetimes with actual occurrence counters and sampling checks."
sections:
  Summary: "Refactoring 04 block 06. Cover the specified unit, effect, terrain, building, selection, HUD, radar and scene lifetimes with actual occurrence counters and sampling checks."
  Scope: "independent synthetic fixtures, host and presentation tests, desktop and browser audit paths, and implementation fixes revealed by coverage. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Fail the audit on missing occurrences in the section 06 matrix. Require complete loops and one-shot lifetimes, idle repeats, both map sizes, edge clips, priorities and missing tiles. Check independent fractional and effect sampling."
  Verify Steps: |-
    Fail the audit on missing occurrences in the section 06 matrix. Require complete loops and one-shot lifetimes, idle repeats, both map sizes, edge clips, priorities and missing tiles. Check independent fractional and effect sampling.

    - `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
    - `cargo test --locked --offline -p openburseg --lib presentation::live::`
    - `cargo test --locked --offline --features graphical,test-support --example render_audit`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: |-
    Desktop release audit completed 240 paired observations, 192 targeted terrain and radar observations, 128 actor and HUD observations, 32 placement comparisons and 816 campaign battlefield observations. The paired crops compared 17,203,200 shared and 23,347,200 extra samples. Replay tests passed (8), live presentation tests passed (84, one pack-dependent ignored), and the example test, public provenance, source-check and staged diff checks passed.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T08:30:22.810Z — VERIFY — ok

    By: CODER

    Note: Verified: both map sizes, targeted lifetimes and wraps, independent fractional HUD sampling and unchanged semantic replay.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T08:30:22.075Z, excerpt_hash=sha256:d288290c0aed8a3979c7afb09cc9926ffea37e385532e8c270459a480f2e8479

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-BN1SEF/blueprint/resolved-snapshot.json
    - old_digest: 83b74e87c84c06b97f8eff09a29e3175f40edaa88275d0f1f8dc1e53541e3d4d
    - current_digest: 83b74e87c84c06b97f8eff09a29e3175f40edaa88275d0f1f8dc1e53541e3d4d
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170718-BN1SEF

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170718-BN1SEF
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "The 150 percent HUD test reproduced an exact texel-boundary tie on the desktop GPU and passed after the shader selected the next source texel in drawable order for normal and reflected pieces. Authored scenarios reload between map regions in both directions and fail on missing observed cases. Browser qualification continues under block 08."
id_source: "generated"
---
## Summary

Refactoring 04 block 06. Cover the specified unit, effect, terrain, building, selection, HUD, radar and scene lifetimes with actual occurrence counters and sampling checks.

## Scope

independent synthetic fixtures, host and presentation tests, desktop and browser audit paths, and implementation fixes revealed by coverage. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Fail the audit on missing occurrences in the section 06 matrix. Require complete loops and one-shot lifetimes, idle repeats, both map sizes, edge clips, priorities and missing tiles. Check independent fractional and effect sampling.

## Verify Steps

Fail the audit on missing occurrences in the section 06 matrix. Require complete loops and one-shot lifetimes, idle repeats, both map sizes, edge clips, priorities and missing tiles. Check independent fractional and effect sampling.

- `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
- `cargo test --locked --offline -p openburseg --lib presentation::live::`
- `cargo test --locked --offline --features graphical,test-support --example render_audit`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Desktop release audit completed 240 paired observations, 192 targeted terrain and radar observations, 128 actor and HUD observations, 32 placement comparisons and 816 campaign battlefield observations. The paired crops compared 17,203,200 shared and 23,347,200 extra samples. Replay tests passed (8), live presentation tests passed (84, one pack-dependent ignored), and the example test, public provenance, source-check and staged diff checks passed.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T08:30:22.810Z — VERIFY — ok

By: CODER

Note: Verified: both map sizes, targeted lifetimes and wraps, independent fractional HUD sampling and unchanged semantic replay.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T08:30:22.075Z, excerpt_hash=sha256:d288290c0aed8a3979c7afb09cc9926ffea37e385532e8c270459a480f2e8479

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-BN1SEF/blueprint/resolved-snapshot.json
- old_digest: 83b74e87c84c06b97f8eff09a29e3175f40edaa88275d0f1f8dc1e53541e3d4d
- current_digest: 83b74e87c84c06b97f8eff09a29e3175f40edaa88275d0f1f8dc1e53541e3d4d
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170718-BN1SEF

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170718-BN1SEF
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

The 150 percent HUD test reproduced an exact texel-boundary tie on the desktop GPU and passed after the shader selected the next source texel in drawable order for normal and reflected pieces. Authored scenarios reload between map regions in both directions and fail on missing observed cases. Browser qualification continues under block 08.
