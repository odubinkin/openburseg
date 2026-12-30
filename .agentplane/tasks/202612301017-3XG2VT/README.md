---
id: "202612301017-3XG2VT"
title: "Add relay observability for operators"
result_summary: "verified-202612301017-3XG2VT"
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
  updated_at: "2026-12-30T10:18:18.952Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T10:23:06.807Z"
  updated_by: "CODER"
  note: "verified-202612301017-3XG2VT"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T10:22:58.619Z"
  updated_by: "EVALUATOR"
  note: "Relay telemetry meets the approved scope with bounded HTTP probes and safe event fields."
  evaluated_sha: "3f205642718d2f5fe5693babed5f61a3dc78e9c3"
  blueprint_digest: "91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f"
  evidence_refs:
    - ".agentplane/tasks/202612301017-3XG2VT/README.md"
    - ".agentplane/tasks/202612301017-3XG2VT/quality/20261230-102258619-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612301017-3XG2VT/quality/20261230-102258619-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612301017-3XG2VT/quality/20261230-102258619-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612301017-3XG2VT/blueprint/resolved-snapshot.json"
    - "relay/tests/observability.rs"
    - "relay/src/telemetry.rs"
    - "docker-compose.relay.yml"
  findings:
    - "Live tests cover credentials exclusion, counting, reconnects, limits and stalled-loop responses. Compose routes only port 8787."
commit:
  hash: "3f205642718d2f5fe5693babed5f61a3dc78e9c3"
  message: "📊 3XG2VT code: add relay JSON logs and private health and Prometheus endpoints"
comments:
  -
    author: "CODER"
    body: "Start: Add private HTTP telemetry, safe lifecycle logs and local regression coverage for the standalone relay."
  -
    author: "CODER"
    body: "Verified: verified-202612301017-3XG2VT. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T10:18:25.113Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Add private HTTP telemetry, safe lifecycle logs and local regression coverage for the standalone relay."
  -
    type: "verify"
    at: "2026-12-30T10:22:46.972Z"
    author: "CODER"
    state: "ok"
    note: "Seven relay tests passed including local WebSocket and HTTP telemetry, privacy and rate limits. TLS, Compose, formatting, diff and source checks passed."
  -
    type: "verify"
    at: "2026-12-30T10:22:51.489Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612301017-3XG2VT"
  -
    type: "verify"
    at: "2026-12-30T10:22:59.138Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612301017-3XG2VT"
  -
    type: "verify"
    at: "2026-12-30T10:23:06.807Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612301017-3XG2VT"
  -
    type: "status"
    at: "2026-12-30T10:23:06.894Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612301017-3XG2VT. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T10:23:06.895Z"
doc_updated_by: "CODER"
description: "Provide safe tracing JSON logs, lifecycle and disconnect events, Prometheus counters and gauges and a separate health endpoint with Compose configuration."
sections:
  Summary: |-
    Add relay observability for operators

    Provide safe tracing JSON logs, lifecycle and disconnect events, Prometheus counters and gauges and a separate health endpoint with Compose configuration.
  Scope: |-
    - In scope: Provide safe tracing JSON logs, lifecycle and disconnect events, Prometheus counters and gauges and a separate health endpoint with Compose configuration.
    - Out of scope: unrelated refactors not required for "Add relay observability for operators".
  Plan: "Instrument room and peer transitions without secrets, serve bounded health and metrics HTTP on a separate listener, configure Compose and test lifecycle, counters and log privacy."
  Verify Steps: |-
    1. Run cargo fmt -p openburseg-relay -- --check and git diff --check for formatting.
    2. Run cargo test --locked -p openburseg-relay to check routing, HTTP, metrics and log privacy with local sockets.
    3. Run cargo check --locked -p openburseg-relay --features tls for client compatibility and review Compose routing.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T10:22:46.972Z — VERIFY — ok

    By: CODER

    Note: Seven relay tests passed including local WebSocket and HTTP telemetry, privacy and rate limits. TLS, Compose, formatting, diff and source checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T10:22:46.703Z, excerpt_hash=sha256:6a826466429fe1be4e6303a6886b698ddb8b525ae3e36ac1eea1d993f8a9764c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301017-3XG2VT/blueprint/resolved-snapshot.json
    - old_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
    - current_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612301017-3XG2VT

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612301017-3XG2VT
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T10:22:51.489Z — VERIFY — ok

    By: CODER

    Note: verified-202612301017-3XG2VT
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T10:22:47.019Z, excerpt_hash=sha256:6a826466429fe1be4e6303a6886b698ddb8b525ae3e36ac1eea1d993f8a9764c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301017-3XG2VT/blueprint/resolved-snapshot.json
    - old_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
    - current_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612301017-3XG2VT

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612301017-3XG2VT --result verified-202612301017-3XG2VT --commit 3f205642718d2f5fe5693babed5f61a3dc78e9c3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T10:22:59.138Z — VERIFY — ok

    By: CODER

    Note: verified-202612301017-3XG2VT
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T10:22:51.538Z, excerpt_hash=sha256:6a826466429fe1be4e6303a6886b698ddb8b525ae3e36ac1eea1d993f8a9764c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301017-3XG2VT/blueprint/resolved-snapshot.json
    - old_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
    - current_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612301017-3XG2VT

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612301017-3XG2VT --result verified-202612301017-3XG2VT --commit 3f205642718d2f5fe5693babed5f61a3dc78e9c3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-30T10:23:06.807Z — VERIFY — ok

    By: CODER

    Note: verified-202612301017-3XG2VT
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T10:22:59.190Z, excerpt_hash=sha256:6a826466429fe1be4e6303a6886b698ddb8b525ae3e36ac1eea1d993f8a9764c

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301017-3XG2VT/blueprint/resolved-snapshot.json
    - old_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
    - current_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612301017-3XG2VT

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612301017-3XG2VT --result verified-202612301017-3XG2VT --commit e22d23934055b47e75a3935a5f46cc841e1729c7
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
    Command: cargo test --locked -p openburseg-relay
    Result: pass
    Evidence: 7 tests passed including live WebSockets, recovery, both rate limits, redaction, metrics and HTTP 503.
    Scope: standalone relay and transport.

    Command: cargo fmt -p openburseg-relay -- --check && git diff --check && cargo check --locked -p openburseg-relay --features tls && RUST_LOG=info TRAEFIK_DOMAIN=relay.example.org docker compose -f docker-compose.relay.yml config --quiet && cargo run --locked --target-dir target/source-check -p openburseg-source-check
    Result: pass
    Evidence: clean formatting, TLS check, valid Compose model with Traefik targeting 8787, source checks passed.
    Scope: local verification only. The unauthenticated monitor is accessible to the shared Dokploy network. Set RUST_LOG=info explicitly to avoid inherited warn settings. No deployment performed. Commit subject scope corrected from relay to code after hook validation.
id_source: "generated"
---
## Summary

Add relay observability for operators

Provide safe tracing JSON logs, lifecycle and disconnect events, Prometheus counters and gauges and a separate health endpoint with Compose configuration.

## Scope

- In scope: Provide safe tracing JSON logs, lifecycle and disconnect events, Prometheus counters and gauges and a separate health endpoint with Compose configuration.
- Out of scope: unrelated refactors not required for "Add relay observability for operators".

## Plan

Instrument room and peer transitions without secrets, serve bounded health and metrics HTTP on a separate listener, configure Compose and test lifecycle, counters and log privacy.

## Verify Steps

1. Run cargo fmt -p openburseg-relay -- --check and git diff --check for formatting.
2. Run cargo test --locked -p openburseg-relay to check routing, HTTP, metrics and log privacy with local sockets.
3. Run cargo check --locked -p openburseg-relay --features tls for client compatibility and review Compose routing.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T10:22:46.972Z — VERIFY — ok

By: CODER

Note: Seven relay tests passed including local WebSocket and HTTP telemetry, privacy and rate limits. TLS, Compose, formatting, diff and source checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T10:22:46.703Z, excerpt_hash=sha256:6a826466429fe1be4e6303a6886b698ddb8b525ae3e36ac1eea1d993f8a9764c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301017-3XG2VT/blueprint/resolved-snapshot.json
- old_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
- current_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612301017-3XG2VT

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612301017-3XG2VT
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T10:22:51.489Z — VERIFY — ok

By: CODER

Note: verified-202612301017-3XG2VT
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T10:22:47.019Z, excerpt_hash=sha256:6a826466429fe1be4e6303a6886b698ddb8b525ae3e36ac1eea1d993f8a9764c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301017-3XG2VT/blueprint/resolved-snapshot.json
- old_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
- current_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612301017-3XG2VT

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612301017-3XG2VT --result verified-202612301017-3XG2VT --commit 3f205642718d2f5fe5693babed5f61a3dc78e9c3
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T10:22:59.138Z — VERIFY — ok

By: CODER

Note: verified-202612301017-3XG2VT
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T10:22:51.538Z, excerpt_hash=sha256:6a826466429fe1be4e6303a6886b698ddb8b525ae3e36ac1eea1d993f8a9764c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301017-3XG2VT/blueprint/resolved-snapshot.json
- old_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
- current_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612301017-3XG2VT

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612301017-3XG2VT --result verified-202612301017-3XG2VT --commit 3f205642718d2f5fe5693babed5f61a3dc78e9c3
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-30T10:23:06.807Z — VERIFY — ok

By: CODER

Note: verified-202612301017-3XG2VT
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T10:22:59.190Z, excerpt_hash=sha256:6a826466429fe1be4e6303a6886b698ddb8b525ae3e36ac1eea1d993f8a9764c

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612301017-3XG2VT/blueprint/resolved-snapshot.json
- old_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
- current_digest: 91b6e75f399d176bd1a5ca430df25e4e7afa63c890d3f1801a261dfc635a338f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612301017-3XG2VT

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612301017-3XG2VT --result verified-202612301017-3XG2VT --commit e22d23934055b47e75a3935a5f46cc841e1729c7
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

Command: cargo test --locked -p openburseg-relay
Result: pass
Evidence: 7 tests passed including live WebSockets, recovery, both rate limits, redaction, metrics and HTTP 503.
Scope: standalone relay and transport.

Command: cargo fmt -p openburseg-relay -- --check && git diff --check && cargo check --locked -p openburseg-relay --features tls && RUST_LOG=info TRAEFIK_DOMAIN=relay.example.org docker compose -f docker-compose.relay.yml config --quiet && cargo run --locked --target-dir target/source-check -p openburseg-source-check
Result: pass
Evidence: clean formatting, TLS check, valid Compose model with Traefik targeting 8787, source checks passed.
Scope: local verification only. The unauthenticated monitor is accessible to the shared Dokploy network. Set RUST_LOG=info explicitly to avoid inherited warn settings. No deployment performed. Commit subject scope corrected from relay to code after hook validation.
