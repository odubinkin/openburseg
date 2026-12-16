---
id: "202612161613-C2N46T"
title: "Use shared desktop asset storage and open dropped ROMs in 0.2.5"
result_summary: "Aligned desktop asset storage and packaged ROM drop startup with an extractor icon"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 16
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
blueprint_request: "code.direct"
verify:
  - "cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown"
  - "cargo run --offline --locked -p openburseg-source-check"
  - "cargo test --offline --locked --features graphical"
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T16:23:17.950Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T16:31:06.980Z"
  updated_by: "CODER"
  note: "Passed native tests, WASM compilation, stock ROM extraction, Finder startup, and embedded Windows icon checks. Scoped implementation commit 58bf6f01ad50."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T16:30:44.421Z"
  updated_by: "EVALUATOR"
  note: "Desktop startup, CLI discovery, default extraction and package checks passed."
  evaluated_sha: "2c271b4e12f2216df92a3213b0a6b515706ff24c"
  blueprint_digest: "42db2d8b96f1c7452611629e954d9ff11e94cecb1e7f09efaf3ea258f29f74c3"
  evidence_refs:
    - ".agentplane/tasks/202612161613-C2N46T/README.md"
    - ".agentplane/tasks/202612161613-C2N46T/quality/20261216-163044421-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161613-C2N46T/quality/20261216-163044421-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161613-C2N46T/quality/20261216-163044421-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161613-C2N46T/blueprint/resolved-snapshot.json"
    - "target/C2N46T-stock.log"
    - "target/C2N46T-package.log"
    - "target/C2N46T-windows.log"
  findings:
    - "Launch Services forwarded ROM paths, a valid export started the game, and the Windows extractor embeds ICON and GROUP_ICON."
commit:
  hash: "2c271b4e12f2216df92a3213b0a6b515706ff24c"
  message: "✨ EW3YGW code: autosave the next mission after victory"
comments:
  -
    author: "CODER"
    body: "Start: Implement the approved OpenBurseg 0.2.5 CLI, native asset discovery, ROM drop startup and desktop packages."
  -
    author: "CODER"
    body: "Verified: Native tests, WASM compilation, default extraction, Finder startup and Windows icon resources passed. Scoped implementation commit 58bf6f01ad50."
events:
  -
    type: "status"
    at: "2026-12-16T16:14:41.259Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement the approved OpenBurseg 0.2.5 CLI, native asset discovery, ROM drop startup and desktop packages."
  -
    type: "verify"
    at: "2026-12-16T16:25:49.747Z"
    author: "CODER"
    state: "ok"
    note: "Native test groups passed, including five extractor CLI tests. The stock-ROM test extracted the default pack beside an existing save and loaded all 27 missions. WASM and source checks passed. The signed macOS package routed both invalid and valid ROM paths from Launch Services; Windows cross-build succeeded with the embedded extractor icon. A native Windows console was unavailable for timing and Enter checks."
  -
    type: "verify"
    at: "2026-12-16T16:31:06.980Z"
    author: "CODER"
    state: "ok"
    note: "Passed native tests, WASM compilation, stock ROM extraction, Finder startup, and embedded Windows icon checks. Scoped implementation commit 58bf6f01ad50."
  -
    type: "status"
    at: "2026-12-16T16:31:15.730Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Native tests, WASM compilation, default extraction, Finder startup and Windows icon resources passed. Scoped implementation commit 58bf6f01ad50."
doc_version: 3
doc_updated_at: "2026-12-16T16:31:15.731Z"
doc_updated_by: "CODER"
description: "Update the standalone extractor CLI and native startup, support dropping a ROM onto the desktop game, package the extractor and macOS document launcher, and set the local game version to 0.2.5."
sections:
  Summary: "Align native assets with mission saves, accept dropped ROM paths in the extractor and game, and set the local game version to 0.2.5."
  Scope: "Shared storage, game launch arguments, CLI and Windows wait, desktop packaging and Finder document delivery, original derivative icon, targeted tests and user instructions. Local commits. The game version is deferred until the separate autosave task is complete."
  Plan: "Route native asset discovery and standalone extraction to shared per-user storage, accept positional ROMs and Finder drops, and package the extractor with an icon derived from the game icon. The application version bump follows the separate autosave task."
  Verify Steps: |-
    1. Run `cargo test --offline --locked --features graphical` and the opt-in extractor CLI test for the locally supplied ROM.
    2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
    3. Build the macOS package and exercise Finder document dispatch for a ROM path. Run the Windows package and console checks where tooling permits and record any remaining gaps.
    4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`. Verify that package metadata matches the existing game version and that local ROMs and exports are absent from Git.
  Verification: |-
    Pending.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T16:25:49.747Z — VERIFY — ok

    By: CODER

    Note: Native test groups passed, including five extractor CLI tests. The stock-ROM test extracted the default pack beside an existing save and loaded all 27 missions. WASM and source checks passed. The signed macOS package routed both invalid and valid ROM paths from Launch Services; Windows cross-build succeeded with the embedded extractor icon. A native Windows console was unavailable for timing and Enter checks.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:23:16.719Z, excerpt_hash=sha256:55c023451853b76ddfd98e1679a10b42775c67ead953eef670a396fe53472d33

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161613-C2N46T/blueprint/resolved-snapshot.json
    - old_digest: 42db2d8b96f1c7452611629e954d9ff11e94cecb1e7f09efaf3ea258f29f74c3
    - current_digest: 42db2d8b96f1c7452611629e954d9ff11e94cecb1e7f09efaf3ea258f29f74c3
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161613-C2N46T

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161613-C2N46T
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-16T16:31:06.980Z — VERIFY — ok

    By: CODER

    Note: Passed native tests, WASM compilation, stock ROM extraction, Finder startup, and embedded Windows icon checks. Scoped implementation commit 58bf6f01ad50.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:30:44.147Z, excerpt_hash=sha256:55c023451853b76ddfd98e1679a10b42775c67ead953eef670a396fe53472d33

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161613-C2N46T/blueprint/resolved-snapshot.json
    - old_digest: 42db2d8b96f1c7452611629e954d9ff11e94cecb1e7f09efaf3ea258f29f74c3
    - current_digest: 42db2d8b96f1c7452611629e954d9ff11e94cecb1e7f09efaf3ea258f29f74c3
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161613-C2N46T

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612161613-C2N46T --result verified-202612161613-C2N46T --commit 2c271b4e12f2216df92a3213b0a6b515706ff24c
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped local commits."
  Findings: |-
    Command: cargo test --offline --locked --features graphical
    Result: pass
    Evidence: CLI and native host tests passed.
    Scope: positional ROM parsing, discovery order, occupied destinations and native arguments.

    Command: cargo test --offline --locked -p openburseg-extractor --test extractor_cli extracts_default_asset_pack_that_loads_all_campaign_missions -- --ignored
    Result: pass
    Evidence: All 27 missions loaded after default extraction beside an existing save.
    Scope: normal extraction with a locally supplied ROM.

    Command: python3 tools/build_desktop.py --output target/desktop/OpenBurseg-C2N46T.app
    Result: pass
    Evidence: macOS signature and version checked. Launch Services forwarded valid and invalid documents, and the game ran after valid extraction.
    Scope: Finder startup and package.

    Command: python3 tools/build_desktop.py --target x86_64-pc-windows-gnullvm --output target/desktop/OpenBurseg-Windows-C2N46T
    Result: pass
    Evidence: Windows LLVM MinGW cross-build and inspection of ICON and GROUP_ICON resources passed.
    Scope: both Windows executables and extractor artwork.

    Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
    Result: pass
    Evidence: Browser target compiled. Source checker and git diff --check also passed.
    Scope: browser entry point and repo checks.

    Skipped: Interactive Windows console and Explorer runtime checks.
    Reason: No Windows runtime is installed on the local host.
    Risk: Console timing and Enter handling were cross-compiled but not exercised.
    Approval: The approved verification plan allows unavailable Windows checks to be recorded.
id_source: "generated"
---
## Summary

Align native assets with mission saves, accept dropped ROM paths in the extractor and game, and set the local game version to 0.2.5.

## Scope

Shared storage, game launch arguments, CLI and Windows wait, desktop packaging and Finder document delivery, original derivative icon, targeted tests and user instructions. Local commits. The game version is deferred until the separate autosave task is complete.

## Plan

Route native asset discovery and standalone extraction to shared per-user storage, accept positional ROMs and Finder drops, and package the extractor with an icon derived from the game icon. The application version bump follows the separate autosave task.

## Verify Steps

1. Run `cargo test --offline --locked --features graphical` and the opt-in extractor CLI test for the locally supplied ROM.
2. Run `cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown`.
3. Build the macOS package and exercise Finder document dispatch for a ROM path. Run the Windows package and console checks where tooling permits and record any remaining gaps.
4. Run `cargo run --offline --locked -p openburseg-source-check` and `git diff --check`. Verify that package metadata matches the existing game version and that local ROMs and exports are absent from Git.

## Verification

Pending.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T16:25:49.747Z — VERIFY — ok

By: CODER

Note: Native test groups passed, including five extractor CLI tests. The stock-ROM test extracted the default pack beside an existing save and loaded all 27 missions. WASM and source checks passed. The signed macOS package routed both invalid and valid ROM paths from Launch Services; Windows cross-build succeeded with the embedded extractor icon. A native Windows console was unavailable for timing and Enter checks.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:23:16.719Z, excerpt_hash=sha256:55c023451853b76ddfd98e1679a10b42775c67ead953eef670a396fe53472d33

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161613-C2N46T/blueprint/resolved-snapshot.json
- old_digest: 42db2d8b96f1c7452611629e954d9ff11e94cecb1e7f09efaf3ea258f29f74c3
- current_digest: 42db2d8b96f1c7452611629e954d9ff11e94cecb1e7f09efaf3ea258f29f74c3
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161613-C2N46T

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161613-C2N46T
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-16T16:31:06.980Z — VERIFY — ok

By: CODER

Note: Passed native tests, WASM compilation, stock ROM extraction, Finder startup, and embedded Windows icon checks. Scoped implementation commit 58bf6f01ad50.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T16:30:44.147Z, excerpt_hash=sha256:55c023451853b76ddfd98e1679a10b42775c67ead953eef670a396fe53472d33

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161613-C2N46T/blueprint/resolved-snapshot.json
- old_digest: 42db2d8b96f1c7452611629e954d9ff11e94cecb1e7f09efaf3ea258f29f74c3
- current_digest: 42db2d8b96f1c7452611629e954d9ff11e94cecb1e7f09efaf3ea258f29f74c3
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161613-C2N46T

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612161613-C2N46T --result verified-202612161613-C2N46T --commit 2c271b4e12f2216df92a3213b0a6b515706ff24c
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped local commits.

## Findings

Command: cargo test --offline --locked --features graphical
Result: pass
Evidence: CLI and native host tests passed.
Scope: positional ROM parsing, discovery order, occupied destinations and native arguments.

Command: cargo test --offline --locked -p openburseg-extractor --test extractor_cli extracts_default_asset_pack_that_loads_all_campaign_missions -- --ignored
Result: pass
Evidence: All 27 missions loaded after default extraction beside an existing save.
Scope: normal extraction with a locally supplied ROM.

Command: python3 tools/build_desktop.py --output target/desktop/OpenBurseg-C2N46T.app
Result: pass
Evidence: macOS signature and version checked. Launch Services forwarded valid and invalid documents, and the game ran after valid extraction.
Scope: Finder startup and package.

Command: python3 tools/build_desktop.py --target x86_64-pc-windows-gnullvm --output target/desktop/OpenBurseg-Windows-C2N46T
Result: pass
Evidence: Windows LLVM MinGW cross-build and inspection of ICON and GROUP_ICON resources passed.
Scope: both Windows executables and extractor artwork.

Command: cargo check --offline --locked -p openburseg --features graphical --bin openburseg --target wasm32-unknown-unknown
Result: pass
Evidence: Browser target compiled. Source checker and git diff --check also passed.
Scope: browser entry point and repo checks.

Skipped: Interactive Windows console and Explorer runtime checks.
Reason: No Windows runtime is installed on the local host.
Risk: Console timing and Enter handling were cross-compiled but not exercised.
Approval: The approved verification plan allows unavailable Windows checks to be recorded.
