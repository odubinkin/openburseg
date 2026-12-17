---
id: "202612170718-PFA85V"
title: "Unify battlefield radar and retire its sprite"
result_summary: "Share the battlefield radar outline and retire its packed sprite"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on:
  - "202612170718-ERHRS6"
tags:
  - "code"
verify:
  - "cargo test --locked --offline --features graphical,test-support"
  - "cargo test --locked --offline --workspace"
  - "cargo test --locked --offline -p openburseg --lib presentation::live::"
  - "git diff --check"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T07:18:41.268Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T07:40:32.913Z"
  updated_by: "CODER"
  note: "Verified: locked offline workspace and graphical suites, authored pack compatibility, every fade step in retained recovery, release desktop parity and public provenance passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T07:40:05.745Z"
  updated_by: "EVALUATOR"
  note: "Radar geometry, retained recovery and asset compatibility pass without a proprietary dependency."
  evaluated_sha: "3d9e2a29a9455230783d82f2b0a79a2920e379ca"
  blueprint_digest: "b9e71a4206c55b2a148f7102b265cfe71981e11b8f79b28af1afb1b5bbe74ca9"
  evidence_refs:
    - ".agentplane/tasks/202612170718-PFA85V/README.md"
    - ".agentplane/tasks/202612170718-PFA85V/quality/20261217-074005745-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170718-PFA85V/quality/20261217-074005745-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170718-PFA85V/quality/20261217-074005745-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170718-PFA85V/blueprint/resolved-snapshot.json"
    - "Focused and workspace tests, synthetic directory and browser archive load test, locked release audit, and staged source review."
  findings:
    - "Checked Classic parity and all fade steps, and reviewed authored replay fields independently of scheduler results."
commit:
  hash: "3d9e2a29a9455230783d82f2b0a79a2920e379ca"
  message: "✨ PFA85V code: share the procedural battlefield radar outline"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: shared radar spans and fade recovery across Classic and Extended, with authored directory and browser pack backwards compatibility."
events:
  -
    type: "status"
    at: "2026-12-17T07:27:01.109Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T07:39:43.681Z"
    author: "CODER"
    state: "ok"
    note: "The authored HUD directory and browser archive cases accept both layouts and reject an unrelated missing resource. Desktop release parity, 84 live presentation tests, the workspace and source checks pass. All 50 authored replay observations preserved semantic fields and changed only the radar-driven publication and pixels."
  -
    type: "verify"
    at: "2026-12-17T07:40:32.913Z"
    author: "CODER"
    state: "ok"
    note: "Verified: locked offline workspace and graphical suites, authored pack compatibility, every fade step in retained recovery, release desktop parity and public provenance passed."
  -
    type: "status"
    at: "2026-12-17T07:40:51.845Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: shared radar spans and fade recovery across Classic and Extended, with authored directory and browser pack backwards compatibility."
doc_version: 3
doc_updated_at: "2026-12-17T07:40:51.845Z"
doc_updated_by: "CODER"
description: "Refactoring 04 block 02. Share clipped radar spans, colors and hit conversion. Retire the old cursor export and requirement with old and new pack compatibility."
sections:
  Summary: "Refactoring 04 block 02. Share clipped radar spans, colors and hit conversion. Retire the old cursor export and requirement with old and new pack compatibility."
  Scope: "battlefield presentation, host HUD and recovery, radar loader/extractor, pack path requirements, synthetic fixtures, relevant replay and audit assertions. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit."
  Plan: "Require one clipped outline when visible and none when hidden. Verify independent camera, pointer, HUD scale and zoom, bounds, fractional DPI and fade recovery. Verify old and new local pack layouts with authored resources and rejection of unrelated missing resources."
  Verify Steps: |-
    Require one clipped outline when visible and none when hidden. Verify independent camera, pointer, HUD scale and zoom, bounds, fractional DPI and fade recovery. Verify old and new local pack layouts with authored resources and rejection of unrelated missing resources.

    - `cargo test --locked --offline -p openburseg --lib presentation::live::`
    - `cargo test --locked --offline --features graphical,test-support`
    - `cargo test --locked --offline --workspace`
    - `python3 -B tools/provenance.py public`
    - `git diff --check`
  Verification: |-
    Pass: cargo test --locked --offline -p openburseg --lib presentation::live:: (84 passes, 1 ignored).
    Pass: cargo test --locked --offline --features graphical,test-support (library and graphical host).
    Pass: cargo test --locked --offline --workspace (workspace and source inventory).
    Pass: cargo run --locked --offline --release --features graphical,test-support --example render_audit (120 three-path observations, 5 injected faults, 492 screen observations).
    Pass: python3 -B tools/provenance.py public (387 source paths).
    Pass: git diff --check and git diff --cached --check. All staged files are text, and the replay fixture changes only the two reviewed display fields.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T07:40:32.913Z — VERIFY — ok

    By: CODER

    Note: Verified: locked offline workspace and graphical suites, authored pack compatibility, every fade step in retained recovery, release desktop parity and public provenance passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:40:05.291Z, excerpt_hash=sha256:f419246035c71489671ecf9d10a5af8af1c5d8e03f31c6176af0409252718ae5

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-PFA85V/blueprint/resolved-snapshot.json
    - old_digest: b9e71a4206c55b2a148f7102b265cfe71981e11b8f79b28af1afb1b5bbe74ca9
    - current_digest: b9e71a4206c55b2a148f7102b265cfe71981e11b8f79b28af1afb1b5bbe74ca9
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170718-PFA85V

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612170718-PFA85V --result verified-202612170718-PFA85V --commit f0523443a4e0c861a1c45aa8d561e9dcac453d59
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files."
  Findings: "Intentional radar changes: Classic display.publication no longer contains the obsolete pointer sprite, and display.pixels now includes the shared outlined viewport. All other fields in the 50-record authored replay matched byte for byte. The two aggregate display checkpoints were updated from the same synthetic simulation. Both source loaders accept malformed surplus versions of the two retired files, and both reject a missing credit-font. Actual browser rendering and platform qualification remain in block 08. The published camera and hit-test handoff remain in block 04."
id_source: "generated"
---
## Summary

Refactoring 04 block 02. Share clipped radar spans, colors and hit conversion. Retire the old cursor export and requirement with old and new pack compatibility.

## Scope

battlefield presentation, host HUD and recovery, radar loader/extractor, pack path requirements, synthetic fixtures, relevant replay and audit assertions. Only independently authored synthetic data may enter source, tests or task evidence. No ROM or extracted data, images, captures, derived baselines or logs may enter Git. Review staged paths and content before every commit.

## Plan

Require one clipped outline when visible and none when hidden. Verify independent camera, pointer, HUD scale and zoom, bounds, fractional DPI and fade recovery. Verify old and new local pack layouts with authored resources and rejection of unrelated missing resources.

## Verify Steps

Require one clipped outline when visible and none when hidden. Verify independent camera, pointer, HUD scale and zoom, bounds, fractional DPI and fade recovery. Verify old and new local pack layouts with authored resources and rejection of unrelated missing resources.

- `cargo test --locked --offline -p openburseg --lib presentation::live::`
- `cargo test --locked --offline --features graphical,test-support`
- `cargo test --locked --offline --workspace`
- `python3 -B tools/provenance.py public`
- `git diff --check`

## Verification

Pass: cargo test --locked --offline -p openburseg --lib presentation::live:: (84 passes, 1 ignored).
Pass: cargo test --locked --offline --features graphical,test-support (library and graphical host).
Pass: cargo test --locked --offline --workspace (workspace and source inventory).
Pass: cargo run --locked --offline --release --features graphical,test-support --example render_audit (120 three-path observations, 5 injected faults, 492 screen observations).
Pass: python3 -B tools/provenance.py public (387 source paths).
Pass: git diff --check and git diff --cached --check. All staged files are text, and the replay fixture changes only the two reviewed display fields.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T07:40:32.913Z — VERIFY — ok

By: CODER

Note: Verified: locked offline workspace and graphical suites, authored pack compatibility, every fade step in retained recovery, release desktop parity and public provenance passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:40:05.291Z, excerpt_hash=sha256:f419246035c71489671ecf9d10a5af8af1c5d8e03f31c6176af0409252718ae5

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170718-PFA85V/blueprint/resolved-snapshot.json
- old_digest: b9e71a4206c55b2a148f7102b265cfe71981e11b8f79b28af1afb1b5bbe74ca9
- current_digest: b9e71a4206c55b2a148f7102b265cfe71981e11b8f79b28af1afb1b5bbe74ca9
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170718-PFA85V

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612170718-PFA85V --result verified-202612170718-PFA85V --commit f0523443a4e0c861a1c45aa8d561e9dcac453d59
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert this block and its changed expectations together while keeping synthetic reproducers where applicable. Use a forced complete redraw of the same publication to bypass incremental rendering. Keep the software reference available and never restore retired asset files.

## Findings

Intentional radar changes: Classic display.publication no longer contains the obsolete pointer sprite, and display.pixels now includes the shared outlined viewport. All other fields in the 50-record authored replay matched byte for byte. The two aggregate display checkpoints were updated from the same synthetic simulation. Both source loaders accept malformed surplus versions of the two retired files, and both reject a missing credit-font. Actual browser rendering and platform qualification remain in block 08. The published camera and hit-test handoff remain in block 04.
