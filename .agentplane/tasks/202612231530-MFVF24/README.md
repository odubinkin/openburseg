---
id: "202612231530-MFVF24"
title: "Deploy the WSS relay and persist its endpoint"
result_summary: "Deploy relay independently and configure WSS in web builds"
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
  updated_at: "2026-12-23T15:30:32.618Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T15:35:22.270Z"
  updated_by: "CODER"
  note: "Validated independent Compose projects, desktop and WASM cargo checks, relay tests and settings persistence with and without a build endpoint."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T15:35:22.559Z"
  updated_by: "EVALUATOR"
  note: "Independent relay and client configuration verified offline."
  evaluated_sha: "d0349a692eb0b5e04b6fea38817ea7c73672ca93"
  blueprint_digest: "0f2c89287e1ea2e045ff4515f8d4c9bc2ce1f73ebf55a1afb5added16c70588f"
  evidence_refs:
    - ".agentplane/tasks/202612231530-MFVF24/README.md"
    - ".agentplane/tasks/202612231530-MFVF24/quality/20261223-153522559-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612231530-MFVF24/quality/20261223-153522559-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612231530-MFVF24/quality/20261223-153522559-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612231530-MFVF24/blueprint/resolved-snapshot.json"
    - "d0349a692eb0"
    - "cargo test --offline --locked --features graphical --bin openburseg settings"
  findings:
    - "No public hostname embedded. Browser origins explicitly configured."
commit:
  hash: "d0349a692eb0b5e04b6fea38817ea7c73672ca93"
  message: "✨ MFVF24 code: deploy the relay separately and preserve multiplayer endpoints"
comments:
  -
    author: "CODER"
    body: "Start: implement relay deployment and saved multiplayer endpoint in the current checkout."
  -
    author: "CODER"
    body: "Verified: independent relay routing, client defaults, desktop persistence and browser compilation passed local checks."
events:
  -
    type: "status"
    at: "2026-12-23T15:30:39.097Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement relay deployment and saved multiplayer endpoint in the current checkout."
  -
    type: "verify"
    at: "2026-12-23T15:35:22.270Z"
    author: "CODER"
    state: "ok"
    note: "Validated independent Compose projects, desktop and WASM cargo checks, relay tests and settings persistence with and without a build endpoint."
  -
    type: "status"
    at: "2026-12-23T15:35:29.716Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: independent relay routing, client defaults, desktop persistence and browser compilation passed local checks."
doc_version: 3
doc_updated_at: "2026-12-23T15:35:29.717Z"
doc_updated_by: "CODER"
description: "Add Dokploy Compose deployment and configure multiplayer relay defaults and INI persistence."
sections:
  Summary: "Deploy the relay via Dokploy and remember the multiplayer endpoint."
  Scope: "Relay Dockerfile, Compose, game settings, multiplayer UI, tests and network instructions."
  Plan: "Implement standalone Dokploy relay Compose, WSS default, settings persistence and local validation."
  Verify Steps: |-
    1. Render docker compose -f docker-compose.relay.yml config and check the hostname and port.
    2. Run offline Rust settings tests including relay persistence and check git diff --check.
  Verification: |-
    Pending local checks.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T15:35:22.270Z — VERIFY — ok

    By: CODER

    Note: Validated independent Compose projects, desktop and WASM cargo checks, relay tests and settings persistence with and without a build endpoint.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T15:35:22.007Z, excerpt_hash=sha256:cadddf6f254818f92fb9a8c65f96508fb59ea0fada6c1019445a58356bb7c437

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231530-MFVF24/blueprint/resolved-snapshot.json
    - old_digest: 0f2c89287e1ea2e045ff4515f8d4c9bc2ce1f73ebf55a1afb5added16c70588f
    - current_digest: 0f2c89287e1ea2e045ff4515f8d4c9bc2ce1f73ebf55a1afb5added16c70588f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612231530-MFVF24

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612231530-MFVF24
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit and remove the relay service if deployed."
  Findings: |-
    The user selected independent TRAEFIK_DOMAIN for relay routing and BURSEG_RELAY in web-build. No production hostname is embedded. Public DNS, TLS and full image build were not exercised.
    Command: TRAEFIK_DOMAIN=relay.example.com BURSEG_ORIGINS=https://game.example.com docker compose -f docker-compose.relay.yml config
    Result: pass. Evidence: Host relay.example.com, port 8787. Scope: relay routing.
    Command: FRONTEND_TRAEFIK_DOMAIN=game.example.com BURSEG_RELAY=wss://relay.example.com docker compose -f docker-compose.web.yml config
    Result: pass. Evidence: web-build receives the WSS URL. Scope: web build.
    Command: cargo test --offline --locked --features graphical --bin openburseg settings
    Result: pass. Evidence: six passed, seven fixture-dependent tests ignored. Scope: INI persistence.
    Command: BURSEG_RELAY=wss://relay.example.com cargo test --offline --locked --features graphical --bin openburseg relay_settings
    Result: pass. Evidence: one passed. Scope: build override and reset.
    Command: git diff --cached --check
    Result: pass. Evidence: no errors. Scope: implementation diff.
id_source: "generated"
---
## Summary

Deploy the relay via Dokploy and remember the multiplayer endpoint.

## Scope

Relay Dockerfile, Compose, game settings, multiplayer UI, tests and network instructions.

## Plan

Implement standalone Dokploy relay Compose, WSS default, settings persistence and local validation.

## Verify Steps

1. Render docker compose -f docker-compose.relay.yml config and check the hostname and port.
2. Run offline Rust settings tests including relay persistence and check git diff --check.

## Verification

Pending local checks.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T15:35:22.270Z — VERIFY — ok

By: CODER

Note: Validated independent Compose projects, desktop and WASM cargo checks, relay tests and settings persistence with and without a build endpoint.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T15:35:22.007Z, excerpt_hash=sha256:cadddf6f254818f92fb9a8c65f96508fb59ea0fada6c1019445a58356bb7c437

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612231530-MFVF24/blueprint/resolved-snapshot.json
- old_digest: 0f2c89287e1ea2e045ff4515f8d4c9bc2ce1f73ebf55a1afb5added16c70588f
- current_digest: 0f2c89287e1ea2e045ff4515f8d4c9bc2ce1f73ebf55a1afb5added16c70588f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612231530-MFVF24

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612231530-MFVF24
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit and remove the relay service if deployed.

## Findings

The user selected independent TRAEFIK_DOMAIN for relay routing and BURSEG_RELAY in web-build. No production hostname is embedded. Public DNS, TLS and full image build were not exercised.
Command: TRAEFIK_DOMAIN=relay.example.com BURSEG_ORIGINS=https://game.example.com docker compose -f docker-compose.relay.yml config
Result: pass. Evidence: Host relay.example.com, port 8787. Scope: relay routing.
Command: FRONTEND_TRAEFIK_DOMAIN=game.example.com BURSEG_RELAY=wss://relay.example.com docker compose -f docker-compose.web.yml config
Result: pass. Evidence: web-build receives the WSS URL. Scope: web build.
Command: cargo test --offline --locked --features graphical --bin openburseg settings
Result: pass. Evidence: six passed, seven fixture-dependent tests ignored. Scope: INI persistence.
Command: BURSEG_RELAY=wss://relay.example.com cargo test --offline --locked --features graphical --bin openburseg relay_settings
Result: pass. Evidence: one passed. Scope: build override and reset.
Command: git diff --cached --check
Result: pass. Evidence: no errors. Scope: implementation diff.
