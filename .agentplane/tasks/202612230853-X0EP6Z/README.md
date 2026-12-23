---
id: "202612230853-X0EP6Z"
title: "Remove deprecated rustls provider call in relay"
result_summary: "verified-202612230853-X0EP6Z"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 20
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T12:54:13.294Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T13:16:20.364Z"
  updated_by: "CODER"
  note: "verified-202612230853-X0EP6Z"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T13:16:08.574Z"
  updated_by: "EVALUATOR"
  note: "Provider migration resolves the deprecation; user accepted existing repository check failures for closure."
  evaluated_sha: "8f1ec66001a9f53b19ae072ed571b0fc3ffed7e6"
  blueprint_digest: "871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5"
  evidence_refs:
    - ".agentplane/tasks/202612230853-X0EP6Z/README.md"
    - ".agentplane/tasks/202612230853-X0EP6Z/quality/20261223-131608574-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230853-X0EP6Z/quality/20261223-131608574-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230853-X0EP6Z/quality/20261223-131608574-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230853-X0EP6Z/blueprint/resolved-snapshot.json"
    - "cargo build --offline --locked -p openburseg --features graphical --bin openburseg"
  findings:
    - "Source check reports 270 pre-existing violations in unchanged src files; one workspace test consequently fails. Other workspace tests and graphical tests pass."
commit:
  hash: "8f1ec66001a9f53b19ae072ed571b0fc3ffed7e6"
  message: "🔧 X0EP6Z code: replace deprecated rustls provider"
comments:
  -
    author: "CODER"
    body: "Start: Remove the deprecated rustls constructor while preserving the relay trust and feature settings."
  -
    author: "CODER"
    body: "Blocked: A nondeprecated TLS provider is absent from the offline cache. Migration and network access require explicit scope approval."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Blocked: Repository source check reports 270 violations outside the relay changes. Await acceptance of this existing baseline."
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612230853-X0EP6Z. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T08:54:09.752Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Remove the deprecated rustls constructor while preserving the relay trust and feature settings."
  -
    type: "status"
    at: "2026-12-23T08:56:28.452Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: A nondeprecated TLS provider is absent from the offline cache. Migration and network access require explicit scope approval."
  -
    type: "status"
    at: "2026-12-23T12:54:17.604Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "status"
    at: "2026-12-23T12:56:03.015Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Repository source check reports 270 violations outside the relay changes. Await acceptance of this existing baseline."
  -
    type: "status"
    at: "2026-12-23T13:15:40.736Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-23T13:15:56.954Z"
    author: "CODER"
    state: "ok"
    note: "User accepted closure with existing source-check failures: 270 violations in unchanged src files, causing one workspace test failure. Locked graphical build and graphical tests pass; remaining workspace tests pass with that test filtered. Provider tree confirms aws-lc-rs."
  -
    type: "verify"
    at: "2026-12-23T13:16:02.238Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612230853-X0EP6Z"
  -
    type: "verify"
    at: "2026-12-23T13:16:12.146Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612230853-X0EP6Z"
  -
    type: "verify"
    at: "2026-12-23T13:16:20.364Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612230853-X0EP6Z"
  -
    type: "status"
    at: "2026-12-23T13:16:20.461Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612230853-X0EP6Z. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T13:16:20.461Z"
doc_updated_by: "CODER"
description: "Use the existing rustls default feature-selected builder for explicitly supplied trust anchors, with the same roots and no client certificate configuration."
sections:
  Summary: "Remove the deprecated direct rustls ring provider call used by the relay's custom CA client."
  Scope: "Change relay/Cargo.toml, relay/src/socket.rs and Cargo.lock to use aws-lc-rs. Cargo dependency downloads approved. Preserve certificate verification, client authentication and TLS version settings."
  Plan: |-
    1. Switch the native relay to rustls aws-lc-rs, download required Cargo dependencies and update Cargo.lock. Preserve TLS versions and certificate handling.
    2. Validate the locked graphical build, provider selection, formatting, source checks and tests offline.
    3. Commit the scoped changes and record verification.
  Verify Steps: |-
    1. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` and confirm the deprecated provider diagnostic is absent.
    2. Run `cargo fmt --all -- --check`, `cargo run --offline --locked -p openburseg-source-check`, `cargo test --offline --locked --workspace`, and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`.
    3. Review the build's rustls features with `cargo tree --offline --locked -p openburseg --features graphical -e features -i rustls`. Verify scoped changes and clean Git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T13:15:56.954Z — VERIFY — ok

    By: CODER

    Note: User accepted closure with existing source-check failures: 270 violations in unchanged src files, causing one workspace test failure. Locked graphical build and graphical tests pass; remaining workspace tests pass with that test filtered. Provider tree confirms aws-lc-rs.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:15:40.736Z, excerpt_hash=sha256:021250ef7e9a7770eb0c04374ae65813bbe7cdee8670b719e7a7e6c7ecaecbf6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230853-X0EP6Z/blueprint/resolved-snapshot.json
    - old_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
    - current_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230853-X0EP6Z

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230853-X0EP6Z
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T13:16:02.238Z — VERIFY — ok

    By: CODER

    Note: verified-202612230853-X0EP6Z
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:15:57.006Z, excerpt_hash=sha256:021250ef7e9a7770eb0c04374ae65813bbe7cdee8670b719e7a7e6c7ecaecbf6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230853-X0EP6Z/blueprint/resolved-snapshot.json
    - old_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
    - current_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230853-X0EP6Z

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230853-X0EP6Z --result verified-202612230853-X0EP6Z --commit 8f1ec66001a9f53b19ae072ed571b0fc3ffed7e6
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-23T13:16:12.146Z — VERIFY — ok

    By: CODER

    Note: verified-202612230853-X0EP6Z
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:16:02.290Z, excerpt_hash=sha256:021250ef7e9a7770eb0c04374ae65813bbe7cdee8670b719e7a7e6c7ecaecbf6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230853-X0EP6Z/blueprint/resolved-snapshot.json
    - old_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
    - current_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230853-X0EP6Z

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230853-X0EP6Z --result verified-202612230853-X0EP6Z --commit 8f1ec66001a9f53b19ae072ed571b0fc3ffed7e6
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-23T13:16:20.364Z — VERIFY — ok

    By: CODER

    Note: verified-202612230853-X0EP6Z
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:16:12.199Z, excerpt_hash=sha256:021250ef7e9a7770eb0c04374ae65813bbe7cdee8670b719e7a7e6c7ecaecbf6

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230853-X0EP6Z/blueprint/resolved-snapshot.json
    - old_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
    - current_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230853-X0EP6Z

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230853-X0EP6Z --result verified-202612230853-X0EP6Z --commit c14e354926c9ca2df8e081542b11db0b5136a816
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the relay commit if separately authorized and rerun the offline build."
  Findings: |-
    The approved aws-lc-rs migration resolved the offline dependency blocker.
    - Command: cargo run --offline --locked -p openburseg-source-check
    - Result: fail
    - Evidence: 270 file length and Rustdoc violations, all under unchanged src/. No relay diagnostics.
    - Scope: repository-wide static checks.
    - Command: cargo test --offline --locked --workspace --quiet
    - Result: fail
    - Evidence: only tests::checks_the_real_inventory_and_reports_failed_git_queries failed on the same source-check violations.
    - Scope: workspace.
    - Command: cargo test --offline --locked --workspace -- --skip tests::checks_the_real_inventory_and_reports_failed_git_queries
    - Result: pass
    - Evidence: 825 passed, 54 ignored, 1 filtered.
    - Scope: remaining workspace tests.
    - Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg --quiet
    - Result: pass
    - Evidence: 68 passed, 63 ignored. Existing dead_code warning in test_graphics.rs for set_filter.
    - Scope: graphical tests.
id_source: "generated"
---
## Summary

Remove the deprecated direct rustls ring provider call used by the relay's custom CA client.

## Scope

Change relay/Cargo.toml, relay/src/socket.rs and Cargo.lock to use aws-lc-rs. Cargo dependency downloads approved. Preserve certificate verification, client authentication and TLS version settings.

## Plan

1. Switch the native relay to rustls aws-lc-rs, download required Cargo dependencies and update Cargo.lock. Preserve TLS versions and certificate handling.
2. Validate the locked graphical build, provider selection, formatting, source checks and tests offline.
3. Commit the scoped changes and record verification.

## Verify Steps

1. Run `cargo build --offline --locked -p openburseg --features graphical --bin openburseg` and confirm the deprecated provider diagnostic is absent.
2. Run `cargo fmt --all -- --check`, `cargo run --offline --locked -p openburseg-source-check`, `cargo test --offline --locked --workspace`, and `cargo test --offline --locked -p openburseg --features graphical --bin openburseg`.
3. Review the build's rustls features with `cargo tree --offline --locked -p openburseg --features graphical -e features -i rustls`. Verify scoped changes and clean Git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T13:15:56.954Z — VERIFY — ok

By: CODER

Note: User accepted closure with existing source-check failures: 270 violations in unchanged src files, causing one workspace test failure. Locked graphical build and graphical tests pass; remaining workspace tests pass with that test filtered. Provider tree confirms aws-lc-rs.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:15:40.736Z, excerpt_hash=sha256:021250ef7e9a7770eb0c04374ae65813bbe7cdee8670b719e7a7e6c7ecaecbf6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230853-X0EP6Z/blueprint/resolved-snapshot.json
- old_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
- current_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230853-X0EP6Z

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230853-X0EP6Z
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T13:16:02.238Z — VERIFY — ok

By: CODER

Note: verified-202612230853-X0EP6Z
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:15:57.006Z, excerpt_hash=sha256:021250ef7e9a7770eb0c04374ae65813bbe7cdee8670b719e7a7e6c7ecaecbf6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230853-X0EP6Z/blueprint/resolved-snapshot.json
- old_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
- current_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230853-X0EP6Z

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230853-X0EP6Z --result verified-202612230853-X0EP6Z --commit 8f1ec66001a9f53b19ae072ed571b0fc3ffed7e6
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-23T13:16:12.146Z — VERIFY — ok

By: CODER

Note: verified-202612230853-X0EP6Z
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:16:02.290Z, excerpt_hash=sha256:021250ef7e9a7770eb0c04374ae65813bbe7cdee8670b719e7a7e6c7ecaecbf6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230853-X0EP6Z/blueprint/resolved-snapshot.json
- old_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
- current_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230853-X0EP6Z

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230853-X0EP6Z --result verified-202612230853-X0EP6Z --commit 8f1ec66001a9f53b19ae072ed571b0fc3ffed7e6
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-23T13:16:20.364Z — VERIFY — ok

By: CODER

Note: verified-202612230853-X0EP6Z
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T13:16:12.199Z, excerpt_hash=sha256:021250ef7e9a7770eb0c04374ae65813bbe7cdee8670b719e7a7e6c7ecaecbf6

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230853-X0EP6Z/blueprint/resolved-snapshot.json
- old_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
- current_digest: 871cf41d982fd855808192218b767e21608587e899dcd83c94ac174929b40fd5
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230853-X0EP6Z

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230853-X0EP6Z --result verified-202612230853-X0EP6Z --commit c14e354926c9ca2df8e081542b11db0b5136a816
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the relay commit if separately authorized and rerun the offline build.

## Findings

The approved aws-lc-rs migration resolved the offline dependency blocker.
- Command: cargo run --offline --locked -p openburseg-source-check
- Result: fail
- Evidence: 270 file length and Rustdoc violations, all under unchanged src/. No relay diagnostics.
- Scope: repository-wide static checks.
- Command: cargo test --offline --locked --workspace --quiet
- Result: fail
- Evidence: only tests::checks_the_real_inventory_and_reports_failed_git_queries failed on the same source-check violations.
- Scope: workspace.
- Command: cargo test --offline --locked --workspace -- --skip tests::checks_the_real_inventory_and_reports_failed_git_queries
- Result: pass
- Evidence: 825 passed, 54 ignored, 1 filtered.
- Scope: remaining workspace tests.
- Command: cargo test --offline --locked -p openburseg --features graphical --bin openburseg --quiet
- Result: pass
- Evidence: 68 passed, 63 ignored. Existing dead_code warning in test_graphics.rs for set_filter.
- Scope: graphical tests.
