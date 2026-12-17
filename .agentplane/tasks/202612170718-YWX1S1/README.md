---
id: "202612170718-YWX1S1"
title: "Measure and validate battlefield rendering costs"
result_summary: "Reused terrain batches, world layers, radar revisions and effect programs with measured reductions."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612170718-BN1SEF"
tags:
  - "code"
verify:
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline --features graphical,test-support --example render_audit"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:42.530Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T08:45:53.852Z"
  updated_by: "CODER"
  note: "Verified: identical render outputs under forced rebuild, repeatable workload counters, device allocations and public provenance."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T08:45:54.617Z"
  updated_by: "EVALUATOR"
  note: "Repeated measurements support retained world layers, retained tile handles, accepted radar sharing and shader reuse."
  evaluated_sha: "717d4eed8295ee61f318f1e53dcb81e11bac6b43"
  blueprint_digest: "d5064810f45d63bacd6a3905583ea4815fee836ce22bb623e00f86fd107c53d7"
  evidence_refs:
    - ".agentplane/tasks/202612170718-YWX1S1/README.md"
    - ".agentplane/tasks/202612170718-YWX1S1/quality/20261217-084554617-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170718-YWX1S1/quality/20261217-084554617-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170718-YWX1S1/quality/20261217-084554617-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170718-YWX1S1/blueprint/resolved-snapshot.json"
    - "docs/render-audit.md"
  findings:
    - "Reviewed cached and forced output, live allocation reservations, counted budgets and the recorded timing limits."
commit:
  hash: "717d4eed8295ee61f318f1e53dcb81e11bac6b43"
  message: "✨ YWX1S1 code: reuse measured terrain, layer, radar and effect work"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: measured costs improve on target workloads and all forced redraws agree."
events:
  -
    type: "status"
    at: "2026-12-17T08:31:17.851Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T08:45:53.852Z"
    author: "CODER"
    state: "ok"
    note: "Verified: identical render outputs under forced rebuild, repeatable workload counters, device allocations and public provenance."
  -
    type: "status"
    at: "2026-12-17T08:46:26.915Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: measured costs improve on target workloads and all forced redraws agree."
doc_version: 3
doc_updated_at: "2026-12-17T08:46:26.916Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 07. Instrument corrected workloads, evaluate candidate improvements in repeated warmed runs, and retain only changes with validated output and benefit."
sections:
  Summary: "Refactoring 04 block 07. Instrument corrected workloads, evaluate candidate improvements in repeated warmed runs, and retain only changes with validated output and benefit."
  Scope: "rendering instrumentation, terrain and layered device rendering, publication and radar allocation costs, target budgets and audit report. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Measure three warmed runs per workload using identical configuration. Track layer submissions, visits, allocations, uploads, frame intervals and peak surfaces. Compare incremental outputs with forced rebuild and document retain or decline decisions."
  Verify Steps: |-
    Measure three warmed runs per workload using identical configuration. Track layer submissions, visits, allocations, uploads, frame intervals and peak surfaces. Compare incremental outputs with forced rebuild and document retain or decline decisions.

    - `cargo test --locked --offline --features graphical,test-support --example render_audit`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: |-
    Measured the corrected and optimized desktop paths with one warm-up and three 36-refresh runs per workload. Resize terrain submissions fell from 4,428,288 to 126,864, shader compile attempts from 36 to zero, and median submission from 22.055 to 3.555 ms. Credits-only and radar updates submitted no indexed world or resolve quads. All 126 forced-rebuild comparisons, seven pinned scenes, the release audit and example tests passed. Public provenance, source-check and staged diff checks passed.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T08:45:53.852Z — VERIFY — ok

    By: CODER

    Note: Verified: identical render outputs under forced rebuild, repeatable workload counters, device allocations and public provenance.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T08:45:53.270Z, excerpt_hash=sha256:494018b1ef0d1537fa4bf1b5105423ede98a451a3d7180cf9c482e80732451fc

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-YWX1S1/blueprint/resolved-snapshot.json
    - old_digest: d5064810f45d63bacd6a3905583ea4815fee836ce22bb623e00f86fd107c53d7
    - current_digest: d5064810f45d63bacd6a3905583ea4815fee836ce22bb623e00f86fd107c53d7
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170718-YWX1S1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170718-YWX1S1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "Kept measured projection culling, world tile handles across resize, layer reuse, accepted radar sharing and dimension-independent effect programs. The warmed scroll workload still resolves new terrain batches. Its application submit timings fluctuate across repeated runs while the frame interval remains near vsync. The renderer budgets tracked live RGBA8 targets, atlas pages and palette textures before allocation. Driver overhead and GPU timings are unavailable."
id_source: "generated"
---
## Summary

Refactoring 04 block 07. Instrument corrected workloads, evaluate candidate improvements in repeated warmed runs, and retain only changes with validated output and benefit.

## Scope

rendering instrumentation, terrain and layered device rendering, publication and radar allocation costs, target budgets and audit report. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Measure three warmed runs per workload using identical configuration. Track layer submissions, visits, allocations, uploads, frame intervals and peak surfaces. Compare incremental outputs with forced rebuild and document retain or decline decisions.

## Verify Steps

Measure three warmed runs per workload using identical configuration. Track layer submissions, visits, allocations, uploads, frame intervals and peak surfaces. Compare incremental outputs with forced rebuild and document retain or decline decisions.

- `cargo test --locked --offline --features graphical,test-support --example render_audit`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Measured the corrected and optimized desktop paths with one warm-up and three 36-refresh runs per workload. Resize terrain submissions fell from 4,428,288 to 126,864, shader compile attempts from 36 to zero, and median submission from 22.055 to 3.555 ms. Credits-only and radar updates submitted no indexed world or resolve quads. All 126 forced-rebuild comparisons, seven pinned scenes, the release audit and example tests passed. Public provenance, source-check and staged diff checks passed.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T08:45:53.852Z — VERIFY — ok

By: CODER

Note: Verified: identical render outputs under forced rebuild, repeatable workload counters, device allocations and public provenance.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T08:45:53.270Z, excerpt_hash=sha256:494018b1ef0d1537fa4bf1b5105423ede98a451a3d7180cf9c482e80732451fc

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-YWX1S1/blueprint/resolved-snapshot.json
- old_digest: d5064810f45d63bacd6a3905583ea4815fee836ce22bb623e00f86fd107c53d7
- current_digest: d5064810f45d63bacd6a3905583ea4815fee836ce22bb623e00f86fd107c53d7
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170718-YWX1S1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170718-YWX1S1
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

Kept measured projection culling, world tile handles across resize, layer reuse, accepted radar sharing and dimension-independent effect programs. The warmed scroll workload still resolves new terrain batches. Its application submit timings fluctuate across repeated runs while the frame interval remains near vsync. The renderer budgets tracked live RGBA8 targets, atlas pages and palette textures before allocation. Driver overhead and GPU timings are unavailable.
