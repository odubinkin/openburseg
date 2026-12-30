---
id: "202612300747-AV7DCN"
title: "Run local asset tests automatically without audio hardware"
result_summary: "Enable local game tests automatically and decouple graphical tests from native audio"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 12
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T07:47:32.504Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T07:58:31.952Z"
  updated_by: "CODER"
  note: "All requested checks passed. Both local runs selected all 99 asset cases automatically, public selection retained all 110 ignored names, production check passed. Supplemental documentation scan findings are confined to seven unchanged files."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T07:58:32.458Z"
  updated_by: "EVALUATOR"
  note: "Device-independent host tests and automatic asset selection passed the approved checks."
  evaluated_sha: "cfc42a97b778442b16e6fbcddf70720e9b6bf959"
  blueprint_digest: "2d2bed26c8da7954b35bc201d1202e143944545d8fb601f32afe3c1b6e4e80a0"
  evidence_refs:
    - ".agentplane/tasks/202612300747-AV7DCN/README.md"
    - ".agentplane/tasks/202612300747-AV7DCN/quality/20261230-075832458-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300747-AV7DCN/quality/20261230-075832458-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300747-AV7DCN/quality/20261230-075832458-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300747-AV7DCN/blueprint/resolved-snapshot.json"
    - "target/auto-end.log"
    - "target/auto-public.log"
    - "src/bin/audio_output/silent.rs"
    - "target/auto-source.log"
  findings:
    - "1035 passed, 11 ignored on macOS. Both selection modes verified. The additional source checker reported documentation issues only in unchanged files."
commit:
  hash: "cfc42a97b778442b16e6fbcddf70720e9b6bf959"
  message: "🧪 AV7DCN code: auto-enable game asset tests and run graphical tests without audio hardware"
comments:
  -
    author: "CODER"
    body: "Start: Enable all 99 asset cases with a local pack and exercise graphical host tests without opening platform audio."
  -
    author: "CODER"
    body: "Blocked: Additional source documentation scan reported 55 pre-existing violations exclusively outside the approved test changes. Record as a separate baseline issue."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: All 99 game asset tests run automatically with graphical features and a local pack, with no native audio device needed for graphics."
events:
  -
    type: "status"
    at: "2026-12-30T07:47:32.924Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Enable all 99 asset cases with a local pack and exercise graphical host tests without opening platform audio."
  -
    type: "status"
    at: "2026-12-30T07:52:23.930Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Additional source documentation scan reported 55 pre-existing violations exclusively outside the approved test changes. Record as a separate baseline issue."
  -
    type: "status"
    at: "2026-12-30T07:52:32.680Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-30T07:58:31.952Z"
    author: "CODER"
    state: "ok"
    note: "All requested checks passed. Both local runs selected all 99 asset cases automatically, public selection retained all 110 ignored names, production check passed. Supplemental documentation scan findings are confined to seven unchanged files."
  -
    type: "status"
    at: "2026-12-30T07:58:35.655Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: All 99 game asset tests run automatically with graphical features and a local pack, with no native audio device needed for graphics."
doc_version: 3
doc_updated_at: "2026-12-30T07:58:35.656Z"
doc_updated_by: "CODER"
description: "Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests."
sections:
  Summary: |-
    Run local asset tests automatically without audio hardware

    Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests.
  Scope: |-
    - In scope: Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests.
    - Out of scope: unrelated refactors not required for "Run local asset tests automatically without audio hardware".
  Plan: "Detect the extracted pack in build.rs and conditionally ignore the 99 asset cases. Keep public coverage independent. Use device-free host audio in graphical tests including launch and bank switches. Document selection and verify both modes."
  Verify Steps: "Run locked offline game tests with graphical features and the local pack. Confirm the 99 cases are selected and pass, and check ignored selection without assets and for public coverage. Verify test audio switching without platform output, production graphical build and changed file formatting."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T07:58:31.952Z — VERIFY — ok

    By: CODER

    Note: All requested checks passed. Both local runs selected all 99 asset cases automatically, public selection retained all 110 ignored names, production check passed. Supplemental documentation scan findings are confined to seven unchanged files.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:58:19.891Z, excerpt_hash=sha256:d5498791769780ee5b72d3dfb212abf378e4a4d43525dea37477dec661040963

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300747-AV7DCN/blueprint/resolved-snapshot.json
    - old_digest: 2d2bed26c8da7954b35bc201d1202e143944545d8fb601f32afe3c1b6e4e80a0
    - current_digest: 2d2bed26c8da7954b35bc201d1202e143944545d8fb601f32afe3c1b6e4e80a0
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300747-AV7DCN

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300747-AV7DCN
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
    The graphical test host runs the real score scheduler with a silent sink on simulated frame time. The native device smoke test remains opt-in. Cargo monitors both pack markers and treats an incomplete installation with either marker as testable. Production output remains native.

    Command: cargo test --locked --offline -p openburseg --all-features --lib --bins --no-fail-fast --message-format short
    Command: cargo test --locked --offline -p openburseg --features graphical --lib --bins --message-format short
    Result: pass
    Evidence: 878 library tests, 156 host tests and one check binary test passed. Compared test names against the previous ignore list and confirmed all 99 asset tests passed. The new silent PCM test confirmed delayed start and reset across a bank switch. The isolated macOS output test and ten network cases stayed ignored.
    Scope: both automatic test selections with local data, including a rebuild after public mode.

    Command: OPENBURSEG_SKIP_ASSET_TESTS=1 cargo test --locked --offline -p openburseg --all-features --lib --bins --no-fail-fast --message-format short -- --ignored --list
    Result: pass
    Evidence: 47 library and 63 host cases ignored, matching all previous names. A separate build script probe in a disposable local directory checked seven states including absent, partial, present, overridden and removed markers.
    Scope: public coverage and no-pack test selection.

    Command: cargo check --locked --offline -p openburseg --features graphical --bin openburseg --message-format short
    Result: pass
    Evidence: Cargo finished the production graphical build check.
    Scope: production audio and graphical host.

    Command: git diff --check
    Result: pass
    Evidence: no whitespace errors. Rustfmt checks on changed Rust files and Python syntax validation passed.
    Scope: changed sources.

    Command: target/cargo/debug/openburseg-source-check
    Result: fail
    Evidence: 55 documentation violations, all in seven paths verified byte-identical to pre-task b520741 with git diff --exit-code. No changed paths reported.
    Scope: additional repository-wide baseline check outside the requested verification contract.
id_source: "generated"
---
## Summary

Run local asset tests automatically without audio hardware

Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests.

## Scope

- In scope: Detect local game assets, auto-enable 99 tests across the game library and graphical host, keep public coverage independent and remove native device access from graphical tests.
- Out of scope: unrelated refactors not required for "Run local asset tests automatically without audio hardware".

## Plan

Detect the extracted pack in build.rs and conditionally ignore the 99 asset cases. Keep public coverage independent. Use device-free host audio in graphical tests including launch and bank switches. Document selection and verify both modes.

## Verify Steps

Run locked offline game tests with graphical features and the local pack. Confirm the 99 cases are selected and pass, and check ignored selection without assets and for public coverage. Verify test audio switching without platform output, production graphical build and changed file formatting.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T07:58:31.952Z — VERIFY — ok

By: CODER

Note: All requested checks passed. Both local runs selected all 99 asset cases automatically, public selection retained all 110 ignored names, production check passed. Supplemental documentation scan findings are confined to seven unchanged files.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T07:58:19.891Z, excerpt_hash=sha256:d5498791769780ee5b72d3dfb212abf378e4a4d43525dea37477dec661040963

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300747-AV7DCN/blueprint/resolved-snapshot.json
- old_digest: 2d2bed26c8da7954b35bc201d1202e143944545d8fb601f32afe3c1b6e4e80a0
- current_digest: 2d2bed26c8da7954b35bc201d1202e143944545d8fb601f32afe3c1b6e4e80a0
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300747-AV7DCN

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300747-AV7DCN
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

The graphical test host runs the real score scheduler with a silent sink on simulated frame time. The native device smoke test remains opt-in. Cargo monitors both pack markers and treats an incomplete installation with either marker as testable. Production output remains native.

Command: cargo test --locked --offline -p openburseg --all-features --lib --bins --no-fail-fast --message-format short
Command: cargo test --locked --offline -p openburseg --features graphical --lib --bins --message-format short
Result: pass
Evidence: 878 library tests, 156 host tests and one check binary test passed. Compared test names against the previous ignore list and confirmed all 99 asset tests passed. The new silent PCM test confirmed delayed start and reset across a bank switch. The isolated macOS output test and ten network cases stayed ignored.
Scope: both automatic test selections with local data, including a rebuild after public mode.

Command: OPENBURSEG_SKIP_ASSET_TESTS=1 cargo test --locked --offline -p openburseg --all-features --lib --bins --no-fail-fast --message-format short -- --ignored --list
Result: pass
Evidence: 47 library and 63 host cases ignored, matching all previous names. A separate build script probe in a disposable local directory checked seven states including absent, partial, present, overridden and removed markers.
Scope: public coverage and no-pack test selection.

Command: cargo check --locked --offline -p openburseg --features graphical --bin openburseg --message-format short
Result: pass
Evidence: Cargo finished the production graphical build check.
Scope: production audio and graphical host.

Command: git diff --check
Result: pass
Evidence: no whitespace errors. Rustfmt checks on changed Rust files and Python syntax validation passed.
Scope: changed sources.

Command: target/cargo/debug/openburseg-source-check
Result: fail
Evidence: 55 documentation violations, all in seven paths verified byte-identical to pre-task b520741 with git diff --exit-code. No changed paths reported.
Scope: additional repository-wide baseline check outside the requested verification contract.
