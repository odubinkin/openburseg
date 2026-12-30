---
id: "202612290628-9MJCDX"
title: "Unify battlefield rules with pinned campaign parity in eight stages"
result_summary: "verified-202612290628-9MJCDX"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 18
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-29T06:37:11.840Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-29T08:42:07.014Z"
  updated_by: "CODER"
  note: "verified-202612290628-9MJCDX"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-29T08:41:43.962Z"
  updated_by: "EVALUATOR"
  note: "Reviewed 149ccbd against refactoring-06 and recorded Verify Steps. The stage history preserves the pinned campaign baseline, isolates the approved inventory repair and covers the specified rule families. Recommend local closure."
  evaluated_sha: "149ccbd17df4c8c80f5b8634fb86ee513629a755"
  blueprint_digest: "24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a"
  evidence_refs:
    - ".agentplane/tasks/202612290628-9MJCDX/README.md"
    - ".agentplane/tasks/202612290628-9MJCDX/quality/20261229-084143962-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612290628-9MJCDX/quality/20261229-084143962-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612290628-9MJCDX/quality/20261229-084143962-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612290628-9MJCDX/blueprint/resolved-snapshot.json"
    - "docs/specs/refactoring-06-results.md"
    - "git diff --check 0fa5868..149ccbd"
    - "python3 -B tools/campaign_parity/run.py --stock --host --browser --wire"
    - "cargo test --locked --workspace"
  findings:
    - "The only reproduced pre-fix campaign difference was Starport cue-1. Post-fix files match, including two resumes around an intervening host match. All default gates, stock seat tests and release qualification passed. Three seats each completed all 660 commands in the full-quota workload."
commit:
  hash: "9b347b2aa8d84dec9de0e6aa07bd6f43d8db0f36"
  message: "🧪 9MJCDX task: record verification and quality evidence"
comments:
  -
    author: "CODER"
    body: "Start: Establish paired baseline before changing battlefield rules."
  -
    author: "CODER"
    body: "Blocked: The mandatory workspace test fails on 406 pre-existing source-check violations in 39 files, independently reproduced on 0fa5868. Awaiting scope decision."
  -
    author: "CODER"
    body: "Start: Repair the approved source-check baseline before paired migration."
  -
    author: "CODER"
    body: "Verified: verified-202612290628-9MJCDX. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-29T06:28:18.669Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Establish paired baseline before changing battlefield rules."
  -
    type: "status"
    at: "2026-12-29T06:35:45.471Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The mandatory workspace test fails on 406 pre-existing source-check violations in 39 files, independently reproduced on 0fa5868. Awaiting scope decision."
  -
    type: "status"
    at: "2026-12-29T06:37:12.251Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Repair the approved source-check baseline before paired migration."
  -
    type: "verify"
    at: "2026-12-29T08:41:24.266Z"
    author: "CODER"
    state: "ok"
    note: "All eight stages and five stage 07 slices verified locally. Final main comparison 1456/1456, Chromium 336/336, replay 8, seats 71 including stock, workspace and release qualification passed. See docs/specs/refactoring-06-results.md for exact scope and timing outliers."
  -
    type: "verify"
    at: "2026-12-29T08:41:29.298Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612290628-9MJCDX"
  -
    type: "verify"
    at: "2026-12-29T08:41:48.686Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612290628-9MJCDX"
  -
    type: "verify"
    at: "2026-12-29T08:42:07.014Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612290628-9MJCDX"
  -
    type: "status"
    at: "2026-12-29T08:42:07.162Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612290628-9MJCDX. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-29T08:42:07.163Z"
doc_updated_by: "CODER"
description: "Execute docs/specs/refactoring-06.md changes 01 through 08 sequentially on network with independent commits and main comparisons."
sections:
  Summary: |-
    Unify battlefield rules with pinned campaign parity in eight stages

    Execute docs/specs/refactoring-06.md changes 01 through 08 sequentially on network with independent commits and main comparisons.
  Scope: "Campaign and network adapters, simulation rules, protocol, test harnesses and parity report per refactoring-06. Preserve menu and campaign formats."
  Plan: "Before 01, fix all 406 baseline source-check violations in a separate non-behavioral commit as explicitly approved. Then execute 01 paired baseline and S1-S4, 02 S2 fix and A, 03 repair/orders, 04 wire, 05 production/selection/targets, 06 checkout, 07 palace/policies separately, 08 full comparison and caller table. Verify every slice."
  Verify Steps: "After each slice compare to 624b6e8 per A, run paired cases per B, python3 -B tools/provenance.py public, cargo test --locked -p openburseg --lib scheduler::replay_tests, cargo test --locked -p openburseg --lib world::network_tests, cargo test --locked --workspace. Require nonempty filters and all exit gates in docs/specs/refactoring-06.md."
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-29T08:41:24.266Z — VERIFY — ok

    By: CODER

    Note: All eight stages and five stage 07 slices verified locally. Final main comparison 1456/1456, Chromium 336/336, replay 8, seats 71 including stock, workspace and release qualification passed. See docs/specs/refactoring-06-results.md for exact scope and timing outliers.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:41:23.975Z, excerpt_hash=sha256:36a870033d2457ecbed1e7c395ed4d015dea7e3825841b5fc8e29551494c23ea

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290628-9MJCDX/blueprint/resolved-snapshot.json
    - old_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
    - current_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290628-9MJCDX

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612290628-9MJCDX
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-29T08:41:29.298Z — VERIFY — ok

    By: CODER

    Note: verified-202612290628-9MJCDX
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:41:24.320Z, excerpt_hash=sha256:36a870033d2457ecbed1e7c395ed4d015dea7e3825841b5fc8e29551494c23ea

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290628-9MJCDX/blueprint/resolved-snapshot.json
    - old_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
    - current_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290628-9MJCDX

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612290628-9MJCDX --result verified-202612290628-9MJCDX --commit 149ccbd17df4c8c80f5b8634fb86ee513629a755
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-29T08:41:48.686Z — VERIFY — ok

    By: CODER

    Note: verified-202612290628-9MJCDX
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:41:29.355Z, excerpt_hash=sha256:36a870033d2457ecbed1e7c395ed4d015dea7e3825841b5fc8e29551494c23ea

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290628-9MJCDX/blueprint/resolved-snapshot.json
    - old_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
    - current_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290628-9MJCDX

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612290628-9MJCDX --result verified-202612290628-9MJCDX --commit 149ccbd17df4c8c80f5b8634fb86ee513629a755
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-29T08:42:07.014Z — VERIFY — ok

    By: CODER

    Note: verified-202612290628-9MJCDX
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:41:48.740Z, excerpt_hash=sha256:36a870033d2457ecbed1e7c395ed4d015dea7e3825841b5fc8e29551494c23ea

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290628-9MJCDX/blueprint/resolved-snapshot.json
    - old_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
    - current_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612290628-9MJCDX

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612290628-9MJCDX --result verified-202612290628-9MJCDX --commit 9b347b2aa8d84dec9de0e6aa07bd6f43d8db0f36
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: |-
    Command: cargo test --locked --workspace. Result: fail. Evidence: openburseg-source-check reported 431 issues on the first run. After correcting observer documentation, cargo test --locked -p openburseg-source-check checks_the_real_inventory_and_reports_failed_git_queries reports exactly the same 406 diagnostics as an isolated git archive of 0fa5868 with a fresh local index. Scope: 400 missing Rustdoc entries and six oversized files across 39 pre-existing paths. Fixing these requires scope approval. Command: python3 -B tools/provenance.py public. Result: pass. Evidence: authored Join literal accepted. Scope: public source inventory. Command: cargo test --locked -p openburseg --lib scheduler::replay_tests. Result: pass. Evidence: 8 passed. Scope: synthetic campaign replay. Command: cargo test --locked -p openburseg --lib world::network_tests. Result: pass. Evidence: 55 passed, 3 ignored. Scope: default network tests.

    The user approved all 406 pre-existing inventory repairs. Commit a1fa368 addresses them separately. Implementation commits and paired evidence are recorded in docs/specs/refactoring-06-results.md through 149ccbd.

    Command: python3 -B tools/provenance.py public
    Result: pass. Evidence: 487 paths. Scope: public source, no game data.
    Command: cargo test --locked -p openburseg --lib scheduler::replay_tests
    Result: pass. Evidence: 8 tests on every slice. Scope: authored replay and negative controls.
    Command: cargo test --locked -p openburseg --lib world::network_tests
    Result: pass. Evidence: 68 final default tests. Scope: seats, authority, replicated contacts, commands and receipts.
    Command: cargo test --locked --workspace
    Result: pass. Evidence: 810 main library tests and passing workspace including source checker. Scope: all default workspace targets.
    Command: python3 -B tools/campaign_parity/run.py --stock --host --browser --wire
    Result: pass. Evidence: main 624b6e8 rebuilt, 1456 files with zero differences, 336 identical Chromium ticks, packet vectors pass. Scope: both authored starts, all 27 mission openings, native transitions, overlays, audio, saves and intermission. Browser scope is scenario and protocol, not full graphical shell playback. Stage 01 identified the expected cue-1 difference, corrected at 02. Stages 05-07 reused the stage 04 pinned native reference.
    Command: cargo test --locked -p openburseg --lib world::network_tests -- --include-ignored
    Result: pass. Evidence: 71 tests. Scope: authored and stock seat cases.
    Command: cargo test --locked -p openburseg --lib -- --ignored --skip network::qualification:: --skip network::integration::
    Result: pass. Evidence: 34 tests. Scope: local resources.
    Command: cargo check --locked -p openburseg --features graphical --bin openburseg
    Result: pass. Evidence: successful build. Scope: native panel and result handling.
    Command: python3 -B tools/campaign_parity/load.py
    Result: pass. Evidence: both hosts completed 660 ticks, 660 accepted results per seat. Scope: 60 actors, full quotas, three seats. Repeated isolated candidate median mean 757 us, peak 36497 us. Sustained rate passed with isolated overruns.
    Command: cargo test --locked --release -p openburseg --lib network::qualification:: -- --ignored --nocapture --test-threads=1
    Result: pass. Evidence: 2 tests, six load profiles and bandwidth checks. Scope: simulated links, recovery and replication.
extensions:
  implementation_commit:
    hash: "149ccbd17df4c8c80f5b8634fb86ee513629a755"
    message: "🧪 9MJCDX code: 08 verify wire parity, guest capacity and full-roster timing"
id_source: "generated"
---
## Summary

Unify battlefield rules with pinned campaign parity in eight stages

Execute docs/specs/refactoring-06.md changes 01 through 08 sequentially on network with independent commits and main comparisons.

## Scope

Campaign and network adapters, simulation rules, protocol, test harnesses and parity report per refactoring-06. Preserve menu and campaign formats.

## Plan

Before 01, fix all 406 baseline source-check violations in a separate non-behavioral commit as explicitly approved. Then execute 01 paired baseline and S1-S4, 02 S2 fix and A, 03 repair/orders, 04 wire, 05 production/selection/targets, 06 checkout, 07 palace/policies separately, 08 full comparison and caller table. Verify every slice.

## Verify Steps

After each slice compare to 624b6e8 per A, run paired cases per B, python3 -B tools/provenance.py public, cargo test --locked -p openburseg --lib scheduler::replay_tests, cargo test --locked -p openburseg --lib world::network_tests, cargo test --locked --workspace. Require nonempty filters and all exit gates in docs/specs/refactoring-06.md.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-29T08:41:24.266Z — VERIFY — ok

By: CODER

Note: All eight stages and five stage 07 slices verified locally. Final main comparison 1456/1456, Chromium 336/336, replay 8, seats 71 including stock, workspace and release qualification passed. See docs/specs/refactoring-06-results.md for exact scope and timing outliers.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:41:23.975Z, excerpt_hash=sha256:36a870033d2457ecbed1e7c395ed4d015dea7e3825841b5fc8e29551494c23ea

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290628-9MJCDX/blueprint/resolved-snapshot.json
- old_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
- current_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290628-9MJCDX

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612290628-9MJCDX
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-29T08:41:29.298Z — VERIFY — ok

By: CODER

Note: verified-202612290628-9MJCDX
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:41:24.320Z, excerpt_hash=sha256:36a870033d2457ecbed1e7c395ed4d015dea7e3825841b5fc8e29551494c23ea

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290628-9MJCDX/blueprint/resolved-snapshot.json
- old_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
- current_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290628-9MJCDX

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612290628-9MJCDX --result verified-202612290628-9MJCDX --commit 149ccbd17df4c8c80f5b8634fb86ee513629a755
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-29T08:41:48.686Z — VERIFY — ok

By: CODER

Note: verified-202612290628-9MJCDX
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:41:29.355Z, excerpt_hash=sha256:36a870033d2457ecbed1e7c395ed4d015dea7e3825841b5fc8e29551494c23ea

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290628-9MJCDX/blueprint/resolved-snapshot.json
- old_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
- current_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290628-9MJCDX

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612290628-9MJCDX --result verified-202612290628-9MJCDX --commit 149ccbd17df4c8c80f5b8634fb86ee513629a755
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-29T08:42:07.014Z — VERIFY — ok

By: CODER

Note: verified-202612290628-9MJCDX
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-29T08:41:48.740Z, excerpt_hash=sha256:36a870033d2457ecbed1e7c395ed4d015dea7e3825841b5fc8e29551494c23ea

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612290628-9MJCDX/blueprint/resolved-snapshot.json
- old_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
- current_digest: 24474fd2dc250d300f63c8929b06e18582647928ed231d9bc61d3d832f01033a
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612290628-9MJCDX

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612290628-9MJCDX --result verified-202612290628-9MJCDX --commit 9b347b2aa8d84dec9de0e6aa07bd6f43d8db0f36
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Command: cargo test --locked --workspace. Result: fail. Evidence: openburseg-source-check reported 431 issues on the first run. After correcting observer documentation, cargo test --locked -p openburseg-source-check checks_the_real_inventory_and_reports_failed_git_queries reports exactly the same 406 diagnostics as an isolated git archive of 0fa5868 with a fresh local index. Scope: 400 missing Rustdoc entries and six oversized files across 39 pre-existing paths. Fixing these requires scope approval. Command: python3 -B tools/provenance.py public. Result: pass. Evidence: authored Join literal accepted. Scope: public source inventory. Command: cargo test --locked -p openburseg --lib scheduler::replay_tests. Result: pass. Evidence: 8 passed. Scope: synthetic campaign replay. Command: cargo test --locked -p openburseg --lib world::network_tests. Result: pass. Evidence: 55 passed, 3 ignored. Scope: default network tests.

The user approved all 406 pre-existing inventory repairs. Commit a1fa368 addresses them separately. Implementation commits and paired evidence are recorded in docs/specs/refactoring-06-results.md through 149ccbd.

Command: python3 -B tools/provenance.py public
Result: pass. Evidence: 487 paths. Scope: public source, no game data.
Command: cargo test --locked -p openburseg --lib scheduler::replay_tests
Result: pass. Evidence: 8 tests on every slice. Scope: authored replay and negative controls.
Command: cargo test --locked -p openburseg --lib world::network_tests
Result: pass. Evidence: 68 final default tests. Scope: seats, authority, replicated contacts, commands and receipts.
Command: cargo test --locked --workspace
Result: pass. Evidence: 810 main library tests and passing workspace including source checker. Scope: all default workspace targets.
Command: python3 -B tools/campaign_parity/run.py --stock --host --browser --wire
Result: pass. Evidence: main 624b6e8 rebuilt, 1456 files with zero differences, 336 identical Chromium ticks, packet vectors pass. Scope: both authored starts, all 27 mission openings, native transitions, overlays, audio, saves and intermission. Browser scope is scenario and protocol, not full graphical shell playback. Stage 01 identified the expected cue-1 difference, corrected at 02. Stages 05-07 reused the stage 04 pinned native reference.
Command: cargo test --locked -p openburseg --lib world::network_tests -- --include-ignored
Result: pass. Evidence: 71 tests. Scope: authored and stock seat cases.
Command: cargo test --locked -p openburseg --lib -- --ignored --skip network::qualification:: --skip network::integration::
Result: pass. Evidence: 34 tests. Scope: local resources.
Command: cargo check --locked -p openburseg --features graphical --bin openburseg
Result: pass. Evidence: successful build. Scope: native panel and result handling.
Command: python3 -B tools/campaign_parity/load.py
Result: pass. Evidence: both hosts completed 660 ticks, 660 accepted results per seat. Scope: 60 actors, full quotas, three seats. Repeated isolated candidate median mean 757 us, peak 36497 us. Sustained rate passed with isolated overruns.
Command: cargo test --locked --release -p openburseg --lib network::qualification:: -- --ignored --nocapture --test-threads=1
Result: pass. Evidence: 2 tests, six load profiles and bandwidth checks. Scope: simulated links, recovery and replication.
