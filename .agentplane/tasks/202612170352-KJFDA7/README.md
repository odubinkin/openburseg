---
id: "202612170352-KJFDA7"
title: "Review rendering requirements and correct Extended projection"
result_summary: "Fixed fractional zoom seams, placement targeting and radar coverage. Expanded screen fade verification and documented limitations."
status: "DONE"
priority: "high"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "cargo test --locked -p openburseg --lib scheduler::replay_tests"
  - "python3 -B tools/provenance.py public"
plan_approval:
  state: "approved"
  updated_at: "2026-12-17T03:52:53.619Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T04:23:49.399Z"
  updated_by: "CODER"
  note: "Verified the Extended corrections with headless tests, replay, desktop and WebGL comparison, full local and public suites plus staged inventory review."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T04:23:56.717Z"
  updated_by: "EVALUATOR"
  note: "The Extended projection fixes and expanded regression checks pass on desktop and Chromium SwiftShader."
  evaluated_sha: "10fc4781f0c5f77a0f7b85fe7f06b69f7db85ac0"
  blueprint_digest: "3ba372afb2e9a98dde6ea3a176681a8a059f63aaf632b638f31d26b889d425fe"
  evidence_refs:
    - ".agentplane/tasks/202612170352-KJFDA7/README.md"
    - ".agentplane/tasks/202612170352-KJFDA7/quality/20261217-042356717-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170352-KJFDA7/quality/20261217-042356717-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170352-KJFDA7/quality/20261217-042356717-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170352-KJFDA7/blueprint/resolved-snapshot.json"
    - "docs/render-audit.md"
  findings:
    - "Reviewed all eleven rendering blocks. The atlas covers sample ties, placement publishes its scoring cell, and the radar projects clipped coverage. Device and campaign coverage limits remain documented."
commit:
  hash: "10fc4781f0c5f77a0f7b85fe7f06b69f7db85ac0"
  message: "🧩 KJFDA7 code: align Extended shroud, construction previews and radar with the visible map"
comments:
  -
    author: "CODER"
    body: "Start: Review the full rendering change and repair Extended coordinate handling."
  -
    author: "CODER"
    body: "Blocked: The newly shared placement fixture needs a Rustdoc module summary to meet the source checks."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout and document the shared fixture."
  -
    author: "CODER"
    body: "Verified: Extended shroud, construction previews and radar pass desktop and WebGL audits with full local and public suites."
events:
  -
    type: "status"
    at: "2026-12-17T03:52:53.988Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Review the full rendering change and repair Extended coordinate handling."
  -
    type: "status"
    at: "2026-12-17T04:03:07.638Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The newly shared placement fixture needs a Rustdoc module summary to meet the source checks."
  -
    type: "status"
    at: "2026-12-17T04:03:13.021Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout and document the shared fixture."
  -
    type: "verify"
    at: "2026-12-17T04:23:49.399Z"
    author: "CODER"
    state: "ok"
    note: "Verified the Extended corrections with headless tests, replay, desktop and WebGL comparison, full local and public suites plus staged inventory review."
  -
    type: "status"
    at: "2026-12-17T04:24:10.478Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Extended shroud, construction previews and radar pass desktop and WebGL audits with full local and public suites."
doc_version: 3
doc_updated_at: "2026-12-17T04:24:10.479Z"
doc_updated_by: "CODER"
description: "Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data."
sections:
  Summary: |-
    Review rendering requirements and correct Extended projection

    Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data.
  Scope: |-
    - In scope: Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data.
    - Out of scope: unrelated refactors not required for "Review rendering requirements and correct Extended projection".
  Plan: "Audit all requirements, align tile sampling, world placement and radar with Extended projections, verify synthetic and local parity and document coverage limits."
  Verify Steps: |-
    1. Run cargo test --locked -p openburseg --lib and replay tests, including fractional viewport and placement cases.
    2. Run the release render_audit on desktop and WebGL for fractional shroud, placement, radar and Classic parity.
    3. Review all blocks and run python3 -B tools/provenance.py public with staged inventory review.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T04:23:49.399Z — VERIFY — ok

    By: CODER

    Note: Verified the Extended corrections with headless tests, replay, desktop and WebGL comparison, full local and public suites plus staged inventory review.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T04:23:49.135Z, excerpt_hash=sha256:f63a47624437342d672345d2031b35f21a8f413fe6a6041478301f46c5d63aa6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170352-KJFDA7/blueprint/resolved-snapshot.json
    - old_digest: 3ba372afb2e9a98dde6ea3a176681a8a059f63aaf632b638f31d26b889d425fe
    - current_digest: 3ba372afb2e9a98dde6ea3a176681a8a059f63aaf632b638f31d26b889d425fe
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170352-KJFDA7

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170352-KJFDA7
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
    Command: cargo run --locked -p openburseg-source-check
    Result: fail
    Evidence: Sharing placement_tests.rs with test-support required module Rustdoc. Added the summary before retrying.
    Scope: Synthetic fixture documentation.

    Command: cargo run --locked -p openburseg-source-check
    Result: pass
    Evidence: 832 paths checked before the task records were committed.
    Scope: Rust documentation and size limits.

    Command: cargo test --locked -p openburseg --lib && cargo test --locked -p openburseg --lib scheduler::replay_tests && cargo test --locked -p openburseg --features graphical --bin openburseg && cargo test --locked --features graphical,test-support --example render_audit
    Result: pass
    Evidence: 711 library tests including the radar and cursor cases, eight replay tests, 32 host tests and the injected pixel fault. The host mock has an unused set_filter warning.
    Scope: Headless behavior, input and publication timing, host and comparison diagnostics.

    Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js && target/cargo/release/examples/render_audit --local-pack
    Result: pass
    Evidence: Desktop and Chromium SwiftShader matched 120 Classic frames, 70 terrain and priority pairs, 16 placement observations and 492 screen observations. Seven fractional zooms showed no seams. Two device radar outlines passed. Local comparison matched 120 Classic frames and 492 screen observations.
    Scope: See docs/render-audit.md for the eleven blocks, measurements and limits. Hardware browser GPUs, physical gamepads, actual driver loss and exhaustive campaign paths remain unverified.

    Command: python3 -B tools/test_coverage.py public --browser --offline && CARGO_PROFILE_TEST_OPT_LEVEL=1 python3 -B tools/test_coverage.py full --offline
    Result: pass
    Evidence: Public line coverage 87.0972%, both public web inventories free of game data. Full line coverage 97.5499% and 859 native tests passed. Full browser smoke passed.
    Scope: Public build, synthetic suite, optional local inputs and default browser path.

    Command: OPENBURSEG_VIEW=extended OPENBURSEG_RENDERER=macroquad python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")' && OPENBURSEG_VIEW=classic OPENBURSEG_RENDERER=software python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
    Result: pass
    Evidence: Both browser overrides passed scrolling, graphics menu navigation, password return and audio checks. The native smoke checks transfer counts and uses a fixed Classic log label for both native modes.
    Scope: WASM host startup and interaction with the local pack. No image files or pack contents retained.

    Command: git diff --cached --name-status && git diff --cached --numstat && git diff --cached --check && git diff --cached && python3 -B tools/provenance.py public
    Result: pass
    Evidence: Reviewed 13 text paths in 10fc478. Public inventory passed for 378 source paths.
    Scope: Intentional code, independent synthetic data, documentation and task records.
id_source: "generated"
---
## Summary

Review rendering requirements and correct Extended projection

Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data.

## Scope

- In scope: Review all eleven refactoring-03 blocks, fix fractional terrain seams, placement and radar projection and related regressions, verify desktop and WebGL without embedding pack data.
- Out of scope: unrelated refactors not required for "Review rendering requirements and correct Extended projection".

## Plan

Audit all requirements, align tile sampling, world placement and radar with Extended projections, verify synthetic and local parity and document coverage limits.

## Verify Steps

1. Run cargo test --locked -p openburseg --lib and replay tests, including fractional viewport and placement cases.
2. Run the release render_audit on desktop and WebGL for fractional shroud, placement, radar and Classic parity.
3. Review all blocks and run python3 -B tools/provenance.py public with staged inventory review.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T04:23:49.399Z — VERIFY — ok

By: CODER

Note: Verified the Extended corrections with headless tests, replay, desktop and WebGL comparison, full local and public suites plus staged inventory review.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T04:23:49.135Z, excerpt_hash=sha256:f63a47624437342d672345d2031b35f21a8f413fe6a6041478301f46c5d63aa6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170352-KJFDA7/blueprint/resolved-snapshot.json
- old_digest: 3ba372afb2e9a98dde6ea3a176681a8a059f63aaf632b638f31d26b889d425fe
- current_digest: 3ba372afb2e9a98dde6ea3a176681a8a059f63aaf632b638f31d26b889d425fe
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170352-KJFDA7

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170352-KJFDA7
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

Command: cargo run --locked -p openburseg-source-check
Result: fail
Evidence: Sharing placement_tests.rs with test-support required module Rustdoc. Added the summary before retrying.
Scope: Synthetic fixture documentation.

Command: cargo run --locked -p openburseg-source-check
Result: pass
Evidence: 832 paths checked before the task records were committed.
Scope: Rust documentation and size limits.

Command: cargo test --locked -p openburseg --lib && cargo test --locked -p openburseg --lib scheduler::replay_tests && cargo test --locked -p openburseg --features graphical --bin openburseg && cargo test --locked --features graphical,test-support --example render_audit
Result: pass
Evidence: 711 library tests including the radar and cursor cases, eight replay tests, 32 host tests and the injected pixel fault. The host mock has an unused set_filter warning.
Scope: Headless behavior, input and publication timing, host and comparison diagnostics.

Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js && target/cargo/release/examples/render_audit --local-pack
Result: pass
Evidence: Desktop and Chromium SwiftShader matched 120 Classic frames, 70 terrain and priority pairs, 16 placement observations and 492 screen observations. Seven fractional zooms showed no seams. Two device radar outlines passed. Local comparison matched 120 Classic frames and 492 screen observations.
Scope: See docs/render-audit.md for the eleven blocks, measurements and limits. Hardware browser GPUs, physical gamepads, actual driver loss and exhaustive campaign paths remain unverified.

Command: python3 -B tools/test_coverage.py public --browser --offline && CARGO_PROFILE_TEST_OPT_LEVEL=1 python3 -B tools/test_coverage.py full --offline
Result: pass
Evidence: Public line coverage 87.0972%, both public web inventories free of game data. Full line coverage 97.5499% and 859 native tests passed. Full browser smoke passed.
Scope: Public build, synthetic suite, optional local inputs and default browser path.

Command: OPENBURSEG_VIEW=extended OPENBURSEG_RENDERER=macroquad python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")' && OPENBURSEG_VIEW=classic OPENBURSEG_RENDERER=software python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
Result: pass
Evidence: Both browser overrides passed scrolling, graphics menu navigation, password return and audio checks. The native smoke checks transfer counts and uses a fixed Classic log label for both native modes.
Scope: WASM host startup and interaction with the local pack. No image files or pack contents retained.

Command: git diff --cached --name-status && git diff --cached --numstat && git diff --cached --check && git diff --cached && python3 -B tools/provenance.py public
Result: pass
Evidence: Reviewed 13 text paths in 10fc478. Public inventory passed for 378 source paths.
Scope: Intentional code, independent synthetic data, documentation and task records.
