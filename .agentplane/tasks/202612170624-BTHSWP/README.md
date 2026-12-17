---
id: "202612170624-BTHSWP"
title: "Apply Extended display filters to the battlefield pixel grid"
result_summary: "Applied sampling and effects to the Extended battlefield and bounded only the effect output. Implementation 1305361, verification harness b754123."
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
  updated_at: "2026-12-17T06:24:17.749Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-17T07:05:32.783Z"
  updated_by: "CODER"
  note: "User confirmed final behavior. Scope checks passed on desktop and WebGL. Repository source check exception is isolated to the separate radar task and recorded."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-17T07:06:10.134Z"
  updated_by: "EVALUATOR"
  note: "The user verified the full-resolution source and desktop and WebGL checks passed."
  evaluated_sha: "b7541234126f02f73fd990fe6951e27af04d6c69"
  blueprint_digest: "34b1b0a8af56384af7c2078349f80be5c48507f1d0eb0d88e3f9f075c1d66a29"
  evidence_refs:
    - ".agentplane/tasks/202612170624-BTHSWP/README.md"
    - ".agentplane/tasks/202612170624-BTHSWP/quality/20261217-070610134-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612170624-BTHSWP/quality/20261217-070610134-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612170624-BTHSWP/quality/20261217-070610134-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612170624-BTHSWP/blueprint/resolved-snapshot.json"
    - "examples/render_audit.rs"
  findings:
    - "Sampling and effects apply to the battlefield. Upscalers cap the output and retain native detail in the source. Source documentation failures belong to the separate radar task."
commit:
  hash: "b7541234126f02f73fd990fe6951e27af04d6c69"
  message: "🧩 BTHSWP code: update rendering audits for the current pause rows"
comments:
  -
    author: "CODER"
    body: "Start: correct Extended effect and sampling behavior in the approved display work."
  -
    author: "CODER"
    body: "Verified: The user confirmed the final world-pixel source and desktop and WebGL audits passed on the combined checkout."
events:
  -
    type: "status"
    at: "2026-12-17T06:24:18.134Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: correct Extended effect and sampling behavior in the approved display work."
  -
    type: "verify"
    at: "2026-12-17T07:05:32.783Z"
    author: "CODER"
    state: "ok"
    note: "User confirmed final behavior. Scope checks passed on desktop and WebGL. Repository source check exception is isolated to the separate radar task and recorded."
  -
    type: "status"
    at: "2026-12-17T07:06:28.132Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: The user confirmed the final world-pixel source and desktop and WebGL audits passed on the combined checkout."
doc_version: 3
doc_updated_at: "2026-12-17T07:06:28.133Z"
doc_updated_by: "CODER"
description: "Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off."
sections:
  Summary: |-
    Apply Extended display filters to the battlefield pixel grid

    Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off.
  Scope: |-
    - In scope: Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off.
    - Out of scope: unrelated refactors not required for "Apply Extended display filters to the battlefield pixel grid".
  Plan: "Use world pixel targets when filtering is enabled, preserve the full viewport and HUD placement, bound upscaler inputs and validate normal gameplay and fades."
  Verify Steps: "Run source checks and host tests. Verify Extended sampling, every effect, terrain overlap, and bounded targets in desktop and WebGL audits. Run browser smoke and staged provenance."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-17T07:05:32.783Z — VERIFY — ok

    By: CODER

    Note: User confirmed final behavior. Scope checks passed on desktop and WebGL. Repository source check exception is isolated to the separate radar task and recorded.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:05:32.504Z, excerpt_hash=sha256:faa77377ed981a67df151940b0dff4b4f2713e5b571796c5a9eebb5aaef19a6a

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170624-BTHSWP/blueprint/resolved-snapshot.json
    - old_digest: 34b1b0a8af56384af7c2078349f80be5c48507f1d0eb0d88e3f9f075c1d66a29
    - current_digest: 34b1b0a8af56384af7c2078349f80be5c48507f1d0eb0d88e3f9f075c1d66a29
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612170624-BTHSWP

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612170624-BTHSWP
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
    Command: cargo test --locked -p openburseg --lib && cargo test --locked --features graphical --bin openburseg
    Result: pass
    Evidence: 711 library tests and 37 graphical host tests passed on the combined checkout.
    Scope: Replay, host controls and presentation state.

    Command: cargo run --locked -p openburseg-source-check
    Result: fail on combined checkout
    Evidence: Before the intervening radar task, 857 paths passed. The combined checkout reports five unrelated Rustdoc omissions in extended_cursor and radar_target in src/bin/host/pointer.rs, introduced by 5ddc7be. The filter task did not modify that file.
    Scope: Whole-repository source rules. Radar task files were left alone.

    Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js && target/cargo/release/examples/render_audit --local-pack
    Result: pass
    Evidence: Desktop and WebGL verified visible output changes for Linear and all six effects, including bounded Scale3x retaining a 1984 by 1389 source. Both audits matched 120 Classic frames and 492 screen observations. The local loader comparison passed.
    Scope: Filtered battlefield and context recovery. The first combined audit exposed stale pause coordinates after a separate layout change. Updated the test driver and reran it successfully.

    Command: python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
    Result: pass
    Evidence: The browser passed Graphics effect cycling, Extended gameplay, pause and audio after the current pause row updates.
    Scope: Build and local browser integration.

    Command: git diff --cached --check && python3 -B tools/provenance.py public
    Result: pass
    Evidence: User confirmed the final working tree version. Reviewed and committed the full-source correction as 1305361 and audit row updates as b754123. Public provenance checked 380 source paths.
    Scope: Explicit task paths. Other task changes remain outside these commits.
id_source: "generated"
---
## Summary

Apply Extended display filters to the battlefield pixel grid

Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off.

## Scope

- In scope: Make the selected sampling and effects visible in Extended gameplay by rendering a bounded filter source for the same world rectangle. Preserve direct rendering when filters are off.
- Out of scope: unrelated refactors not required for "Apply Extended display filters to the battlefield pixel grid".

## Plan

Use world pixel targets when filtering is enabled, preserve the full viewport and HUD placement, bound upscaler inputs and validate normal gameplay and fades.

## Verify Steps

Run source checks and host tests. Verify Extended sampling, every effect, terrain overlap, and bounded targets in desktop and WebGL audits. Run browser smoke and staged provenance.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-17T07:05:32.783Z — VERIFY — ok

By: CODER

Note: User confirmed final behavior. Scope checks passed on desktop and WebGL. Repository source check exception is isolated to the separate radar task and recorded.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-17T07:05:32.504Z, excerpt_hash=sha256:faa77377ed981a67df151940b0dff4b4f2713e5b571796c5a9eebb5aaef19a6a

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612170624-BTHSWP/blueprint/resolved-snapshot.json
- old_digest: 34b1b0a8af56384af7c2078349f80be5c48507f1d0eb0d88e3f9f075c1d66a29
- current_digest: 34b1b0a8af56384af7c2078349f80be5c48507f1d0eb0d88e3f9f075c1d66a29
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612170624-BTHSWP

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612170624-BTHSWP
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

Command: cargo test --locked -p openburseg --lib && cargo test --locked --features graphical --bin openburseg
Result: pass
Evidence: 711 library tests and 37 graphical host tests passed on the combined checkout.
Scope: Replay, host controls and presentation state.

Command: cargo run --locked -p openburseg-source-check
Result: fail on combined checkout
Evidence: Before the intervening radar task, 857 paths passed. The combined checkout reports five unrelated Rustdoc omissions in extended_cursor and radar_target in src/bin/host/pointer.rs, introduced by 5ddc7be. The filter task did not modify that file.
Scope: Whole-repository source rules. Radar task files were left alone.

Command: cargo build --locked --release --features graphical,test-support --example render_audit && target/cargo/release/examples/render_audit && cargo build --locked --release --features graphical,test-support --example render_audit --target wasm32-unknown-unknown && node tools/render_audit.cjs target/linux-coverage/vendor/miniquad-0.4.11/js/gl.js && target/cargo/release/examples/render_audit --local-pack
Result: pass
Evidence: Desktop and WebGL verified visible output changes for Linear and all six effects, including bounded Scale3x retaining a 1984 by 1389 source. Both audits matched 120 Classic frames and 492 screen observations. The local loader comparison passed.
Scope: Filtered battlefield and context recovery. The first combined audit exposed stale pause coordinates after a separate layout change. Updated the test driver and reran it successfully.

Command: python3 -B -c 'from tools.test_coverage import run_browser; run_browser("full")'
Result: pass
Evidence: The browser passed Graphics effect cycling, Extended gameplay, pause and audio after the current pause row updates.
Scope: Build and local browser integration.

Command: git diff --cached --check && python3 -B tools/provenance.py public
Result: pass
Evidence: User confirmed the final working tree version. Reviewed and committed the full-source correction as 1305361 and audit row updates as b754123. Public provenance checked 380 source paths.
Scope: Explicit task paths. Other task changes remain outside these commits.
