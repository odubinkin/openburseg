---
id: "202612300747-AV7DCN"
title: "Run local asset tests automatically without audio hardware"
status: "DOING"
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
  updated_at: "2026-12-30T07:47:32.504Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "pending"
  updated_at: null
  updated_by: null
  note: null
  attempts: 0
commit: null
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
doc_version: 3
doc_updated_at: "2026-12-30T07:58:19.891Z"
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
