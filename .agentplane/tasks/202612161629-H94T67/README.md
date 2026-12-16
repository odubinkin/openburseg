---
id: "202612161629-H94T67"
title: "Set local OpenBurseg application version to 0.2.5"
result_summary: "Set and packaged OpenBurseg 0.2.5 locally"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 9
origin:
  system: "manual"
depends_on:
  - "202612161613-C2N46T"
  - "202612161620-EW3YGW"
tags:
  - "code"
blueprint_request: "code.direct"
verify:
  - "cargo metadata --offline --locked --no-deps --format-version 1"
  - "cargo test --offline --locked --features graphical"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T16:29:24.810Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T16:35:18.062Z"
  updated_by: "CODER"
  note: "The game manifest and lockfile report 0.2.5. Native tests, WASM compilation, source checks, a signed macOS package and both Windows executables with the extractor icon passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T16:35:31.101Z"
  updated_by: "EVALUATOR"
  note: "The local 0.2.5 game version and both desktop packages passed verification."
  evaluated_sha: "f795c0dbeb441cd0f6af928cd0505e2a35095540"
  blueprint_digest: "29b80f1b9ef6d271d0a4d170215f5c5fd9ca4db9be363e843e540b359a1a466e"
  evidence_refs:
    - ".agentplane/tasks/202612161629-H94T67/README.md"
    - ".agentplane/tasks/202612161629-H94T67/quality/20261216-163531101-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161629-H94T67/quality/20261216-163531101-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161629-H94T67/quality/20261216-163531101-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161629-H94T67/blueprint/resolved-snapshot.json"
    - "f795c0dbeb44"
    - "target/H94T67-tests.log"
    - "target/H94T67-wasm.log"
    - "target/H94T67-macos.log"
    - "target/H94T67-windows.log"
  findings:
    - "The Cargo version matches the signed macOS bundle, the Windows extractor includes its icon, and native and browser checks passed."
commit:
  hash: "3a3bec0cc11c8b6e4be1f23640a2db70e03fe77e"
  message: "🧩 H94T67 task: record 0.2.5 verification"
comments:
  -
    author: "CODER"
    body: "Start: Set the OpenBurseg application version to 0.2.5 after the completed campaign autosave and desktop startup work."
  -
    author: "CODER"
    body: "Verified: Set 0.2.5 after the campaign autosave. Native tests, WASM and both desktop packages passed. Scoped version commit f795c0dbeb44."
events:
  -
    type: "status"
    at: "2026-12-16T16:33:26.406Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Set the OpenBurseg application version to 0.2.5 after the completed campaign autosave and desktop startup work."
  -
    type: "verify"
    at: "2026-12-16T16:35:18.062Z"
    author: "CODER"
    state: "ok"
    note: "The game manifest and lockfile report 0.2.5. Native tests, WASM compilation, source checks, a signed macOS package and both Windows executables with the extractor icon passed."
  -
    type: "status"
    at: "2026-12-16T16:35:31.830Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Set 0.2.5 after the campaign autosave. Native tests, WASM and both desktop packages passed. Scoped version commit f795c0dbeb44."
doc_version: 3
doc_updated_at: "2026-12-16T16:35:31.830Z"
doc_updated_by: "CODER"
description: "Update the local game manifest and lockfile after the desktop ROM and campaign autosave changes. Build desktop packages for local use without publication or a tag."
sections:
  Summary: "Set the local application version to 0.2.5 after the desktop ROM and autosave tasks."
  Scope: "The game manifest and lockfile, local macOS and Windows desktop packages, and release evidence. No release tag or publication."
  Plan: "Release plan: version=0.2.5, tag=none, scope=local application version and desktop package verification after both feature tasks."
  Verify Steps: |-
    1. Check `cargo metadata --offline --locked --no-deps --format-version 1` for game version 0.2.5 and verify Cargo.lock matches.
    2. Run `cargo test --offline --locked --features graphical` and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
    3. Build the macOS and Windows packages offline with the repository packaging tool. Validate the macOS bundle version and signature and the Windows extractor icon resources.
    4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.
  Verification: |-
    Pending.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T16:35:18.062Z — VERIFY — ok

    By: CODER

    Note: The game manifest and lockfile report 0.2.5. Native tests, WASM compilation, source checks, a signed macOS package and both Windows executables with the extractor icon passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:35:17.710Z, excerpt_hash=sha256:b8620000f7664d18aad2c01c1f5d5bfcf4527e3ca4cb7511f7ea6a1a26d3a490

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161629-H94T67/blueprint/resolved-snapshot.json
    - old_digest: 29b80f1b9ef6d271d0a4d170215f5c5fd9ca4db9be363e843e540b359a1a466e
    - current_digest: 29b80f1b9ef6d271d0a4d170215f5c5fd9ca4db9be363e843e540b359a1a466e
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161629-H94T67

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161629-H94T67
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped version commit."
  Findings: |-
    Command: cargo metadata --offline --locked --no-deps --format-version 1
    Result: pass
    Evidence: Package version and lockfile agree on 0.2.5.
    Scope: local application version.

    Command: cargo test --offline --locked --features graphical
    Result: pass
    Evidence: 765 passed, 112 ignored by default.
    Scope: native runtime, host, checker, library and extractor CLI.

    Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: The browser target compiled.
    Scope: web host.

    Command: python3 tools/build_desktop.py --output target/desktop/OpenBurseg-0.2.5.app
    Result: pass
    Evidence: The signed app bundle reports 0.2.5 in both version fields.
    Scope: native macOS desktop package.

    Command: python3 tools/build_desktop.py --target x86_64-pc-windows-gnullvm --output target/desktop/OpenBurseg-0.2.5-Windows
    Result: pass
    Evidence: Both Windows executables built with the local cross toolchain. The extractor embeds the correct PNG and both icon resources.
    Scope: local Windows package. Interactive Windows operation was not available on this host.

    Command: cargo run --offline --locked -p openburseg-source-check
    Result: pass
    Evidence: Source and diff checks passed.
    Scope: repository source policy.

    Version 0.2.5 includes default shared asset storage, desktop ROM drop startup, the extractor icon, and an autosave for the next mission after victory. No active agentplane incidents, release tag or publication.
extensions:
  implementation_commit:
    hash: "f795c0dbeb441cd0f6af928cd0505e2a35095540"
    message: "✨ H94T67 code: set OpenBurseg version to 0.2.5"
id_source: "generated"
---
## Summary

Set the local application version to 0.2.5 after the desktop ROM and autosave tasks.

## Scope

The game manifest and lockfile, local macOS and Windows desktop packages, and release evidence. No release tag or publication.

## Plan

Release plan: version=0.2.5, tag=none, scope=local application version and desktop package verification after both feature tasks.

## Verify Steps

1. Check `cargo metadata --offline --locked --no-deps --format-version 1` for game version 0.2.5 and verify Cargo.lock matches.
2. Run `cargo test --offline --locked --features graphical` and `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
3. Build the macOS and Windows packages offline with the repository packaging tool. Validate the macOS bundle version and signature and the Windows extractor icon resources.
4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`.

## Verification

Pending.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T16:35:18.062Z — VERIFY — ok

By: CODER

Note: The game manifest and lockfile report 0.2.5. Native tests, WASM compilation, source checks, a signed macOS package and both Windows executables with the extractor icon passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:35:17.710Z, excerpt_hash=sha256:b8620000f7664d18aad2c01c1f5d5bfcf4527e3ca4cb7511f7ea6a1a26d3a490

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161629-H94T67/blueprint/resolved-snapshot.json
- old_digest: 29b80f1b9ef6d271d0a4d170215f5c5fd9ca4db9be363e843e540b359a1a466e
- current_digest: 29b80f1b9ef6d271d0a4d170215f5c5fd9ca4db9be363e843e540b359a1a466e
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161629-H94T67

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161629-H94T67
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped version commit.

## Findings

Command: cargo metadata --offline --locked --no-deps --format-version 1
Result: pass
Evidence: Package version and lockfile agree on 0.2.5.
Scope: local application version.

Command: cargo test --offline --locked --features graphical
Result: pass
Evidence: 765 passed, 112 ignored by default.
Scope: native runtime, host, checker, library and extractor CLI.

Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: The browser target compiled.
Scope: web host.

Command: python3 tools/build_desktop.py --output target/desktop/OpenBurseg-0.2.5.app
Result: pass
Evidence: The signed app bundle reports 0.2.5 in both version fields.
Scope: native macOS desktop package.

Command: python3 tools/build_desktop.py --target x86_64-pc-windows-gnullvm --output target/desktop/OpenBurseg-0.2.5-Windows
Result: pass
Evidence: Both Windows executables built with the local cross toolchain. The extractor embeds the correct PNG and both icon resources.
Scope: local Windows package. Interactive Windows operation was not available on this host.

Command: cargo run --offline --locked -p openburseg-source-check
Result: pass
Evidence: Source and diff checks passed.
Scope: repository source policy.

Version 0.2.5 includes default shared asset storage, desktop ROM drop startup, the extractor icon, and an autosave for the next mission after victory. No active agentplane incidents, release tag or publication.
