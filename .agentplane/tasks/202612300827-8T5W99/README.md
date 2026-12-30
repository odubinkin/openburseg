---
id: "202612300827-8T5W99"
title: "Unify ROM selection with native dialogs and browser drops"
result_summary: "Unified desktop and browser ROM selection with native file dialog, drag and drop, and MD5"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 14
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T08:27:55.281Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T08:32:59.163Z"
  updated_by: "CODER"
  note: "Unified desktop and browser ROM selection with native file dialog, drag and drop, and MD5"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T08:32:50.863Z"
  updated_by: "EVALUATOR"
  note: "Both launch screens expose the requested controls and hashes, with the same layout and recovery behavior."
  evaluated_sha: "3185e411ee53a09acd032be11b6dbefab2544ef2"
  blueprint_digest: "b0eb8dad2b50d9672d88264bad41d1fbdd7cbb979010784c0485c95fa25934e5"
  evidence_refs:
    - ".agentplane/tasks/202612300827-8T5W99/README.md"
    - ".agentplane/tasks/202612300827-8T5W99/quality/20261230-083250863-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300827-8T5W99/quality/20261230-083250863-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300827-8T5W99/quality/20261230-083250863-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300827-8T5W99/blueprint/resolved-snapshot.json"
    - "target/picker-modal.log"
    - "target/picker-verified.log"
    - "target/picker-smoke.log"
    - "target/picker-test.log"
    - "target/picker-js.log"
  findings:
    - "Checked matching panel geometry, successful native modal cancellation, file drop validation, hosted pack priority and JS coverage."
commit:
  hash: "3185e411ee53a09acd032be11b6dbefab2544ef2"
  message: "🎮 8T5W99 code: unify ROM chooser and drop support with SHA-256 and MD5"
comments:
  -
    author: "CODER"
    body: "Start: Implement approved native dialog, web drop handling and matching ROM prompts."
  -
    author: "CODER"
    body: "Verified: Unified desktop and browser ROM selection with native file dialog, drag and drop, and MD5. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T08:27:55.736Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved native dialog, web drop handling and matching ROM prompts."
  -
    type: "verify"
    at: "2026-12-30T08:32:50.329Z"
    author: "CODER"
    state: "ok"
    note: "Verified 156 native tests and 18 JS tests, browser play, native dialog cancellation, matching prompts, MD5 and ROM drop retry."
  -
    type: "verify"
    at: "2026-12-30T08:32:59.163Z"
    author: "CODER"
    state: "ok"
    note: "Unified desktop and browser ROM selection with native file dialog, drag and drop, and MD5"
  -
    type: "status"
    at: "2026-12-30T08:32:59.260Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Unified desktop and browser ROM selection with native file dialog, drag and drop, and MD5. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T08:32:59.261Z"
doc_updated_by: "CODER"
description: "Match ROM onboarding on desktop and web, support picker and drag and drop on both, show MD5 instead of SHA-1."
sections:
  Summary: "Offer file selection and drops in both ROM prompts."
  Scope: "Graphical native builds, browser onboarding, ROM digests, tests and documentation."
  Plan: "Add native file selection and browser drops, align both prompts, replace SHA-1 with MD5, update instructions and verify."
  Verify Steps: "Build the native graphical host and web distribution, run native graphical tests and node --test web/*.test.cjs. Check picker, drop, retry, matching screenshots and MD5 against local ROM. Check formatting for changed Rust files."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T08:32:50.329Z — VERIFY — ok

    By: CODER

    Note: Verified 156 native tests and 18 JS tests, browser play, native dialog cancellation, matching prompts, MD5 and ROM drop retry.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:32:50.030Z, excerpt_hash=sha256:26bf337e73bdf429fa68035296cfe43f820b4679a2fb1f8dfaf9ac8a0d7f4219

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300827-8T5W99/blueprint/resolved-snapshot.json
    - old_digest: b0eb8dad2b50d9672d88264bad41d1fbdd7cbb979010784c0485c95fa25934e5
    - current_digest: b0eb8dad2b50d9672d88264bad41d1fbdd7cbb979010784c0485c95fa25934e5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300827-8T5W99

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300827-8T5W99
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T08:32:59.163Z — VERIFY — ok

    By: CODER

    Note: Unified desktop and browser ROM selection with native file dialog, drag and drop, and MD5
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:32:50.383Z, excerpt_hash=sha256:26bf337e73bdf429fa68035296cfe43f820b4679a2fb1f8dfaf9ac8a0d7f4219

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300827-8T5W99/blueprint/resolved-snapshot.json
    - old_digest: b0eb8dad2b50d9672d88264bad41d1fbdd7cbb979010784c0485c95fa25934e5
    - current_digest: b0eb8dad2b50d9672d88264bad41d1fbdd7cbb979010784c0485c95fa25934e5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300827-8T5W99

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300827-8T5W99 --result verified-202612300827-8T5W99 --commit 487ae633b7533ee11af3bc58f3d77d116be3be31
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit to restore the previous prompts."
  Findings: |-
    Command: cargo build --locked --offline --features graphical --bin openburseg
    Result: pass. Evidence: macOS graphical build succeeded. Scope: native host.
    Command: cargo test --locked --offline --features graphical --bin openburseg
    Result: pass. Evidence: 156 passed, 1 device-specific test ignored by default. Scope: graphical tests.
    Command: node --test web/*.test.cjs
    Result: pass. Evidence: 18 tests passed including duplicate and oversized drops. Scope: browser adapter.
    Command: python3 tools/build_web.py --output target/rom-preview/chooser-release
    Result: pass. Evidence: optimized web distribution. Scope: WASM.
    Command: PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs target/rom-preview/chooser target/rom-preview/oversize.bin rom/*.md
    Result: pass. Evidence: invalid drop, valid retry, battlefield, audio and settings. Scope: browser.
    Command: target/rom-preview/modal
    Result: pass. Evidence: NSOpenPanel opened and cancelled in a local Macroquad harness. Scope: macOS. No Windows or Linux runtime check.
    Command: md5 rom/*.md
    Result: pass. Evidence: a0797d35cfb48d68ebb8b977d057ba3e matches both prompts and README. Scope: local ROM.
    Command: rustfmt --check --edition 2021 src/bin/host/native_launch.rs
    Result: pass. Evidence: clean. Scope: modified Rust file.
    Compared native and browser renders at 960x672. Local Chromium harness exercised file chooser rejection and successful drag retry plus valid and malformed server packs.
id_source: "generated"
---
## Summary

Offer file selection and drops in both ROM prompts.

## Scope

Graphical native builds, browser onboarding, ROM digests, tests and documentation.

## Plan

Add native file selection and browser drops, align both prompts, replace SHA-1 with MD5, update instructions and verify.

## Verify Steps

Build the native graphical host and web distribution, run native graphical tests and node --test web/*.test.cjs. Check picker, drop, retry, matching screenshots and MD5 against local ROM. Check formatting for changed Rust files.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T08:32:50.329Z — VERIFY — ok

By: CODER

Note: Verified 156 native tests and 18 JS tests, browser play, native dialog cancellation, matching prompts, MD5 and ROM drop retry.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:32:50.030Z, excerpt_hash=sha256:26bf337e73bdf429fa68035296cfe43f820b4679a2fb1f8dfaf9ac8a0d7f4219

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300827-8T5W99/blueprint/resolved-snapshot.json
- old_digest: b0eb8dad2b50d9672d88264bad41d1fbdd7cbb979010784c0485c95fa25934e5
- current_digest: b0eb8dad2b50d9672d88264bad41d1fbdd7cbb979010784c0485c95fa25934e5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300827-8T5W99

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300827-8T5W99
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T08:32:59.163Z — VERIFY — ok

By: CODER

Note: Unified desktop and browser ROM selection with native file dialog, drag and drop, and MD5
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T08:32:50.383Z, excerpt_hash=sha256:26bf337e73bdf429fa68035296cfe43f820b4679a2fb1f8dfaf9ac8a0d7f4219

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300827-8T5W99/blueprint/resolved-snapshot.json
- old_digest: b0eb8dad2b50d9672d88264bad41d1fbdd7cbb979010784c0485c95fa25934e5
- current_digest: b0eb8dad2b50d9672d88264bad41d1fbdd7cbb979010784c0485c95fa25934e5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300827-8T5W99

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300827-8T5W99 --result verified-202612300827-8T5W99 --commit 487ae633b7533ee11af3bc58f3d77d116be3be31
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit to restore the previous prompts.

## Findings

Command: cargo build --locked --offline --features graphical --bin openburseg
Result: pass. Evidence: macOS graphical build succeeded. Scope: native host.
Command: cargo test --locked --offline --features graphical --bin openburseg
Result: pass. Evidence: 156 passed, 1 device-specific test ignored by default. Scope: graphical tests.
Command: node --test web/*.test.cjs
Result: pass. Evidence: 18 tests passed including duplicate and oversized drops. Scope: browser adapter.
Command: python3 tools/build_web.py --output target/rom-preview/chooser-release
Result: pass. Evidence: optimized web distribution. Scope: WASM.
Command: PLAYWRIGHT_BROWSERS_PATH="$PWD/target/web-smoke/browsers" node tools/smoke_web.cjs target/rom-preview/chooser target/rom-preview/oversize.bin rom/*.md
Result: pass. Evidence: invalid drop, valid retry, battlefield, audio and settings. Scope: browser.
Command: target/rom-preview/modal
Result: pass. Evidence: NSOpenPanel opened and cancelled in a local Macroquad harness. Scope: macOS. No Windows or Linux runtime check.
Command: md5 rom/*.md
Result: pass. Evidence: a0797d35cfb48d68ebb8b977d057ba3e matches both prompts and README. Scope: local ROM.
Command: rustfmt --check --edition 2021 src/bin/host/native_launch.rs
Result: pass. Evidence: clean. Scope: modified Rust file.
Compared native and browser renders at 960x672. Local Chromium harness exercised file chooser rejection and successful drag retry plus valid and malformed server packs.
