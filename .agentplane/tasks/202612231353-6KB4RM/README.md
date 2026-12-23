---
id: "202612231353-6KB4RM"
title: "Gate multiplayer building upgrades by campaign infrastructure"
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
  updated_at: "2026-12-23T13:53:14.821Z"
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
    body: "Start: Enforce multiplayer infrastructure requirements and cover initial levels and loss of prerequisites."
events:
  -
    type: "status"
    at: "2026-12-23T13:53:20.412Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Enforce multiplayer infrastructure requirements and cover initial levels and loss of prerequisites."
doc_version: 3
doc_updated_at: "2026-12-23T13:53:20.412Z"
doc_updated_by: "CODER"
description: "Start network buildings at level zero and enforce campaign building dependencies without stage gates on host and panel."
sections:
  Summary: "Apply campaign infrastructure requirements to multiplayer upgrades without mission progression."
  Scope: "World construction, network eligibility and relevant tests. Preserve campaign behavior."
  Plan: "Check zero levels across multiplayer construction, enforce campaign building dependencies without mission gates for host and panel, and test infrastructure changes and campaign regressions."
  Verify Steps: "Run cargo test --offline --lib for campaign and network regression coverage. Run git diff --check and inspect the scoped diff for zero levels, building requirements and stage independence."
  Verification: "Pending execution."
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: "No known gaps at planning time."
id_source: "generated"
---
## Summary

Apply campaign infrastructure requirements to multiplayer upgrades without mission progression.

## Scope

World construction, network eligibility and relevant tests. Preserve campaign behavior.

## Plan

Check zero levels across multiplayer construction, enforce campaign building dependencies without mission gates for host and panel, and test infrastructure changes and campaign regressions.

## Verify Steps

Run cargo test --offline --lib for campaign and network regression coverage. Run git diff --check and inspect the scoped diff for zero levels, building requirements and stage independence.

## Verification

Pending execution.

## Rollback Plan

Revert the scoped implementation commit.

## Findings

No known gaps at planning time.
