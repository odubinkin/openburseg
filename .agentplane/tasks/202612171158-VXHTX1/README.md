---
id: "202612171158-VXHTX1"
title: "Apply Extended effects across game menus"
result_summary: "Apply the active Extended effects throughout menus, production panels, dialogues, and cutscenes."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "Cargo graphical tests, production builds and public provenance"
  - "Synthetic macOS and Chromium frame audit for pause, startup and production menus"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T11:58:50.613Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T12:06:36.640Z"
  updated_by: "CODER"
  note: "Mac and Chromium audits, graphical tests, all three production builds, and source provenance passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T12:06:37.122Z"
  updated_by: "EVALUATOR"
  note: "All fixed-aspect frame routes use session effects and share the drawable mask with gameplay."
  evaluated_sha: "d6e4a1b93b04cc756d0092479b6c8a805250ae9a"
  blueprint_digest: "618302dbfdcc66b7fc8707dd3d524caec16e6e430175c4987c871d9c036b273b"
  evidence_refs:
    - ".agentplane/tasks/202612171158-VXHTX1/README.md"
    - ".agentplane/tasks/202612171158-VXHTX1/quality/20261217-120637122-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612171158-VXHTX1/quality/20261217-120637122-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612171158-VXHTX1/quality/20261217-120637122-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612171158-VXHTX1/blueprint/resolved-snapshot.json"
    - "d6e4a1b93b04cc756d0092479b6c8a805250ae9a"
    - "Completed macOS and Chromium screen and world audits, 794 tests, and public provenance"
  findings:
    - "Verified startup, pause, production, dialogue, cutscene, retained and fade publications against synthetic references. The ordinary build is warning-free."
commit:
  hash: "d6e4a1b93b04cc756d0092479b6c8a805250ae9a"
  message: "✨ VXHTX1 code: apply Extended effects to every game screen"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: All authored screens use the current display effects. Synthetic macOS and Chromium audits, graphical tests, and warning-free offline builds passed."
events:
  -
    type: "status"
    at: "2026-12-17T11:58:57.846Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-17T12:06:36.640Z"
    author: "CODER"
    state: "ok"
    note: "Mac and Chromium audits, graphical tests, all three production builds, and source provenance passed."
  -
    type: "status"
    at: "2026-12-17T12:06:46.342Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: All authored screens use the current display effects. Synthetic macOS and Chromium audits, graphical tests, and warning-free offline builds passed."
doc_version: 3
doc_updated_at: "2026-12-17T12:06:46.343Z"
doc_updated_by: "CODER"
description: "Apply the configured Extended Pixel Filter and Display Effect across fixed-aspect interactive menus, including pause, startup menus and production panels, while preserving Classic output and ROM-free verification."
sections:
  Summary: "Apply the selected Extended Pixel Filter and Display Effect throughout the game, including menus, production panels, dialogues and cutscenes."
  Scope: "Use the active display mode for all fixed-aspect host presentations, including startup, modal screens and fades. Preserve Classic sampling, final cursor ordering, fallback, simulation and preferences. Verify with synthetic data."
  Plan: "Select the same session-wide output effects for every host screen, reuse the drawable display stage across startup and gameplay, and check the resulting frames and transitions with synthetic readbacks."
  Verify Steps: |-
    1. Run `CARGO_NET_OFFLINE=true cargo test --locked --all-targets --features graphical,test-support`.
    2. Run the native and Chromium render audits. Check startup, pause, production, dialogue, and cutscene frames, unchanged retained frames, fade publications, and Classic mode isolation.
    3. Build the macOS and WASM production hosts offline. Run `python3 -B tools/provenance.py public` and review the implementation diff.
  Verification: |-
    - Command `CARGO_NET_OFFLINE=true cargo test --locked --all-targets --features graphical,test-support`. Result pass. Evidence 794 tests passed. Scope graphical and repository integration targets.
    - Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical,test-support --example render_audit` and `target/cargo/release/examples/render_audit`. Result pass. Evidence live selection, pixel comparisons against an independent Smooth and CRT reference for startup, pause, production panels, dialogues, cutscenes, retained frames and fades, 282 battlefield compositions, and audit completion. Scope macOS GPU rendering.
    - Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown` and `node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js`. Result pass. Evidence Chromium 160 and the same render assertions through audit completion. Scope WASM WebGL. Both audit targets were rebuilt after fixing only the summary log interpolation.
    - Command `cargo build --offline --locked -p openburseg --features graphical --bin openburseg`, the same build with `--release`, and the release build with `--target wasm32-unknown-unknown`. Result pass. Evidence all three artifacts compiled without warnings. Scope ordinary desktop launch configuration and native/WASM release builds.
    - Command `python3 -B tools/provenance.py public` and `git diff --check cb5a6f377c39 d6e4a1b93b04`. Result pass. Evidence 401 source paths checked and no whitespace defects. Scope source provenance, synthetic fixtures and the committed diff.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T12:06:36.640Z — VERIFY — ok

    By: CODER

    Note: Mac and Chromium audits, graphical tests, all three production builds, and source provenance passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T12:06:36.335Z, excerpt_hash=sha256:39a450a466c29b46c6a227b364407222bff0331469bd916e99b66eded9efc0be

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171158-VXHTX1/blueprint/resolved-snapshot.json
    - old_digest: 618302dbfdcc66b7fc8707dd3d524caec16e6e430175c4987c871d9c036b273b
    - current_digest: 618302dbfdcc66b7fc8707dd3d524caec16e6e430175c4987c871d9c036b273b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612171158-VXHTX1

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612171158-VXHTX1
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit to restore the previous fixed-aspect effect selection. Saved preferences and missions need no migration."
  Findings: |-
    - Observation: The earlier preview was selected by the Graphics page alone. The ordinary entry point also warned about a method used only by the audit.
      Impact: Other authored pictures did not use the selected Extended effects.
      Resolution: Fixed-aspect screens now select effects by session display mode. Configure is compiled for test support.
id_source: "generated"
---
## Summary

Apply the selected Extended Pixel Filter and Display Effect throughout the game, including menus, production panels, dialogues and cutscenes.

## Scope

Use the active display mode for all fixed-aspect host presentations, including startup, modal screens and fades. Preserve Classic sampling, final cursor ordering, fallback, simulation and preferences. Verify with synthetic data.

## Plan

Select the same session-wide output effects for every host screen, reuse the drawable display stage across startup and gameplay, and check the resulting frames and transitions with synthetic readbacks.

## Verify Steps

1. Run `CARGO_NET_OFFLINE=true cargo test --locked --all-targets --features graphical,test-support`.
2. Run the native and Chromium render audits. Check startup, pause, production, dialogue, and cutscene frames, unchanged retained frames, fade publications, and Classic mode isolation.
3. Build the macOS and WASM production hosts offline. Run `python3 -B tools/provenance.py public` and review the implementation diff.

## Verification

- Command `CARGO_NET_OFFLINE=true cargo test --locked --all-targets --features graphical,test-support`. Result pass. Evidence 794 tests passed. Scope graphical and repository integration targets.
- Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical,test-support --example render_audit` and `target/cargo/release/examples/render_audit`. Result pass. Evidence live selection, pixel comparisons against an independent Smooth and CRT reference for startup, pause, production panels, dialogues, cutscenes, retained frames and fades, 282 battlefield compositions, and audit completion. Scope macOS GPU rendering.
- Command `CARGO_NET_OFFLINE=true cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown` and `node tools/render_audit.cjs target/audit-loader/mq_js_bundle.js`. Result pass. Evidence Chromium 160 and the same render assertions through audit completion. Scope WASM WebGL. Both audit targets were rebuilt after fixing only the summary log interpolation.
- Command `cargo build --offline --locked -p openburseg --features graphical --bin openburseg`, the same build with `--release`, and the release build with `--target wasm32-unknown-unknown`. Result pass. Evidence all three artifacts compiled without warnings. Scope ordinary desktop launch configuration and native/WASM release builds.
- Command `python3 -B tools/provenance.py public` and `git diff --check cb5a6f377c39 d6e4a1b93b04`. Result pass. Evidence 401 source paths checked and no whitespace defects. Scope source provenance, synthetic fixtures and the committed diff.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T12:06:36.640Z — VERIFY — ok

By: CODER

Note: Mac and Chromium audits, graphical tests, all three production builds, and source provenance passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T12:06:36.335Z, excerpt_hash=sha256:39a450a466c29b46c6a227b364407222bff0331469bd916e99b66eded9efc0be

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612171158-VXHTX1/blueprint/resolved-snapshot.json
- old_digest: 618302dbfdcc66b7fc8707dd3d524caec16e6e430175c4987c871d9c036b273b
- current_digest: 618302dbfdcc66b7fc8707dd3d524caec16e6e430175c4987c871d9c036b273b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612171158-VXHTX1

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612171158-VXHTX1
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit to restore the previous fixed-aspect effect selection. Saved preferences and missions need no migration.

## Findings

- Observation: The earlier preview was selected by the Graphics page alone. The ordinary entry point also warned about a method used only by the audit.
  Impact: Other authored pictures did not use the selected Extended effects.
  Resolution: Fixed-aspect screens now select effects by session display mode. Configure is compiled for test support.
