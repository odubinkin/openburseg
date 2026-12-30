---
id: "202612301017-3XG2VT"
title: "Add relay observability for operators"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 5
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
  state: "pending"
  updated_at: null
  updated_by: null
  note: null
  attempts: 0
commit: null
comments:
  -
    author: "CODER"
    body: "Start: Add private HTTP telemetry, safe lifecycle logs and local regression coverage for the standalone relay."
events:
  -
    type: "status"
    at: "2026-12-30T10:18:25.113Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Add private HTTP telemetry, safe lifecycle logs and local regression coverage for the standalone relay."
doc_version: 3
doc_updated_at: "2026-12-30T10:18:25.113Z"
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
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: ""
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
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings
