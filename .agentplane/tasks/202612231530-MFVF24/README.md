---
id: "202612231530-MFVF24"
title: "Deploy the WSS relay and persist its endpoint"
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
  updated_at: "2026-12-23T15:30:32.618Z"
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
    body: "Start: implement relay deployment and saved multiplayer endpoint in the current checkout."
events:
  -
    type: "status"
    at: "2026-12-23T15:30:39.097Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: implement relay deployment and saved multiplayer endpoint in the current checkout."
doc_version: 3
doc_updated_at: "2026-12-23T15:30:39.097Z"
doc_updated_by: "CODER"
description: "Add Dokploy Compose deployment and configure multiplayer relay defaults and INI persistence."
sections:
  Summary: "Deploy the relay via Dokploy and remember the multiplayer endpoint."
  Scope: "Relay Dockerfile, Compose, game settings, multiplayer UI, tests and network instructions."
  Plan: "Implement standalone Dokploy relay Compose, WSS default, settings persistence and local validation."
  Verify Steps: |-
    1. Render docker compose -f docker-compose.relay.yml config and check the hostname and port.
    2. Run offline Rust settings tests including relay persistence and check git diff --check.
  Verification: "Pending local checks."
  Rollback Plan: "Revert the implementation commit and remove the relay service if deployed."
  Findings: "No public deployment requested."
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

## Rollback Plan

Revert the implementation commit and remove the relay service if deployed.

## Findings

No public deployment requested.
