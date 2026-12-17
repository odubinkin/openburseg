---
id: "202612170718-YRK4K3"
title: "Publish coherent terrain across the whole view"
result_summary: "Publish current terrain without viewport-dependent paint"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on:
  - "202612170718-ERHRS6"
tags:
  - "code"
verify:
  - "cargo run --locked --offline --release --features graphical,test-support --example render_audit"
  - "cargo test --locked --offline -p openburseg --lib presentation::live::"
  - "cargo test --locked --offline -p openburseg --lib scheduler::replay_tests"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:41.494Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T07:51:14.499Z"
  updated_by: "CODER"
  note: "Verified: full library, replay, live presentation, release GPU audit and public provenance checks pass. The crop tests cover both map regions and all Classic edges."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T07:51:14.991Z"
  updated_by: "EVALUATOR"
  note: "Current published terrain is independent of the Classic boundary and legacy paint history."
  evaluated_sha: "977604d52fb10e43d92ddf79de586cbf23b77821"
  blueprint_digest: "9956d6a3bdac434896fe17ef3a22b8e6ab2f5b12326db2fc889b03ade9814771"
  evidence_refs:
    - ".agentplane/tasks/202612170718-YRK4K3/README.md"
    - ".agentplane/tasks/202612170718-YRK4K3/quality/20261217-075114991-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170718-YRK4K3/quality/20261217-075114991-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170718-YRK4K3/quality/20261217-075114991-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170718-YRK4K3/blueprint/resolved-snapshot.json"
    - "Terrain boundary and periodic tests, old save-slot test, release desktop audit, and all eight scheduler replay tests."
  findings:
    - "Reviewed current material, ownership and animation regressions, save-slot compatibility, unchanged authored replay and three-renderer comparison."
commit:
  hash: "977604d52fb10e43d92ddf79de586cbf23b77821"
  message: "✨ YRK4K3 code: publish terrain independently of scrolling"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: one current terrain publication covers both views and preserves timed effects, semantic replay and legacy save decoding."
events:
  -
    type: "status"
    at: "2026-12-17T07:41:04.603Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T07:51:14.499Z"
    author: "CODER"
    state: "ok"
    note: "Verified: full library, replay, live presentation, release GPU audit and public provenance checks pass. The crop tests cover both map regions and all Classic edges."
  -
    type: "status"
    at: "2026-12-17T07:51:15.890Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: one current terrain publication covers both views and preserves timed effects, semantic replay and legacy save decoding."
doc_version: 3
doc_updated_at: "2026-12-17T07:51:15.891Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 03. Reproduce boundary differences, resolve current terrain in a single immutable snapshot and retire scrolling-dependent paint while preserving timed effects and simulation."
sections:
  Summary: "Refactoring 04 block 03. Reproduce boundary differences, resolve current terrain in a single immutable snapshot and retire scrolling-dependent paint while preserving timed effects and simulation."
  Scope: "battlefield terrain publication and mask resolution, current map display events and their tests, relevant semantic replay and audit assertions. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Compare cell, priority and composed results across all viewport edges, before and after restore and with cold or warmed observation. Cover shroud, restoration, impact expiry, ownership and periodic image timing. Confirm that simulation replay fields are unchanged."
  Verify Steps: |-
    Compare cell, priority and composed results across all viewport edges, before and after restore and with cold or warmed observation. Cover shroud, restoration, impact expiry, ownership and periodic image timing. Confirm that simulation replay fields are unchanged.

    - `cargo test --locked --offline -p openburseg --lib presentation::live::`
    - `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
    - `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: |-
    Pass: cargo test --locked --offline -p openburseg --lib presentation::live:: (84 passes).
    Pass: cargo test --locked --offline -p openburseg --lib scheduler::replay_tests (8 passes).
    Pass: cargo test --locked --offline -p openburseg --lib (715 passes).
    Pass: cargo run --locked --offline --release --features graphical,test-support --example render_audit (120 three-path observations, 70 terrain color and priority checks, 492 screen observations).
    Pass: cargo run --locked --offline -q -p openburseg-source-check.
    Pass: python3 -B tools/provenance.py public (387 paths).
    Pass: git diff --check and git diff --cached --check. Reviewed all staged paths and confirmed no replay expectations changed.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T07:51:14.499Z — VERIFY — ok

    By: CODER

    Note: Verified: full library, replay, live presentation, release GPU audit and public provenance checks pass. The crop tests cover both map regions and all Classic edges.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:51:14.137Z, excerpt_hash=sha256:e0ad3e787826b2be3c6dc2d89b86653b514a79dd99dbff1e120ac633c07e7b40

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-YRK4K3/blueprint/resolved-snapshot.json
    - old_digest: 9956d6a3bdac434896fe17ef3a22b8e6ab2f5b12326db2fc889b03ade9814771
    - current_digest: 9956d6a3bdac434896fe17ef3a22b8e6ab2f5b12326db2fc889b03ade9814771
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170718-YRK4K3

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170718-YRK4K3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "Reproduced the full-shroud boundary color mismatch before replacing the rule. The previous tests of edge-impact half paints, stale restoration, and clipped ownership stamps established the other removed view-dependent writes. Periodic phases and deferred banks were already explicit and retain their original clocks. Removed writes had no simulation consumers. Material restoration applies immediately, and impacts retain their normal cues, animation lifetimes and simulation changes. The saved queue slot reads and discards old paints. The authored replay fixture and aggregate checkpoints matched without any updates."
id_source: "generated"
---
## Summary

Refactoring 04 block 03. Reproduce boundary differences, resolve current terrain in a single immutable snapshot and retire scrolling-dependent paint while preserving timed effects and simulation.

## Scope

battlefield terrain publication and mask resolution, current map display events and their tests, relevant semantic replay and audit assertions. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Compare cell, priority and composed results across all viewport edges, before and after restore and with cold or warmed observation. Cover shroud, restoration, impact expiry, ownership and periodic image timing. Confirm that simulation replay fields are unchanged.

## Verify Steps

Compare cell, priority and composed results across all viewport edges, before and after restore and with cold or warmed observation. Cover shroud, restoration, impact expiry, ownership and periodic image timing. Confirm that simulation replay fields are unchanged.

- `cargo test --locked --offline -p openburseg --lib presentation::live::`
- `cargo test --locked --offline -p openburseg --lib scheduler::replay_tests`
- `cargo run --locked --offline --release --features graphical,test-support --example render_audit`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Pass: cargo test --locked --offline -p openburseg --lib presentation::live:: (84 passes).
Pass: cargo test --locked --offline -p openburseg --lib scheduler::replay_tests (8 passes).
Pass: cargo test --locked --offline -p openburseg --lib (715 passes).
Pass: cargo run --locked --offline --release --features graphical,test-support --example render_audit (120 three-path observations, 70 terrain color and priority checks, 492 screen observations).
Pass: cargo run --locked --offline -q -p openburseg-source-check.
Pass: python3 -B tools/provenance.py public (387 paths).
Pass: git diff --check and git diff --cached --check. Reviewed all staged paths and confirmed no replay expectations changed.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T07:51:14.499Z — VERIFY — ok

By: CODER

Note: Verified: full library, replay, live presentation, release GPU audit and public provenance checks pass. The crop tests cover both map regions and all Classic edges.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:51:14.137Z, excerpt_hash=sha256:e0ad3e787826b2be3c6dc2d89b86653b514a79dd99dbff1e120ac633c07e7b40

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-YRK4K3/blueprint/resolved-snapshot.json
- old_digest: 9956d6a3bdac434896fe17ef3a22b8e6ab2f5b12326db2fc889b03ade9814771
- current_digest: 9956d6a3bdac434896fe17ef3a22b8e6ab2f5b12326db2fc889b03ade9814771
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170718-YRK4K3

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170718-YRK4K3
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

Reproduced the full-shroud boundary color mismatch before replacing the rule. The previous tests of edge-impact half paints, stale restoration, and clipped ownership stamps established the other removed view-dependent writes. Periodic phases and deferred banks were already explicit and retain their original clocks. Removed writes had no simulation consumers. Material restoration applies immediately, and impacts retain their normal cues, animation lifetimes and simulation changes. The saved queue slot reads and discards old paints. The authored replay fixture and aggregate checkpoints matched without any updates.
