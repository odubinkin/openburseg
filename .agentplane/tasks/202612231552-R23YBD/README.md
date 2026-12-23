---
id: "202612231552-R23YBD"
title: "Default multiplayer clients to the public WSS relay"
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
  updated_at: "2026-12-23T15:53:15.188Z"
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
    body: "Start: apply the user-requested public relay default to the multiplayer field and verify INI priority."
events:
  -
    type: "status"
    at: "2026-12-23T15:53:15.817Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: apply the user-requested public relay default to the multiplayer field and verify INI priority."
doc_version: 3
doc_updated_at: "2026-12-23T15:53:15.817Z"
doc_updated_by: "CODER"
description: "Use the requested public relay for standard builds while retaining build and INI overrides."
sections:
  Summary: "Prefill the multiplayer menu with the public relay in ordinary builds."
  Scope: "Settings, menu hint, persistence tests and network instructions."
  Plan: "Set the requested client default, retain INI and build overrides, document and test precedence."
  Verify Steps: |-
    1. Run offline relay_settings tests with unset, empty and custom BURSEG_RELAY values.
    2. Check the graphical client offline and run git diff --check.
  Verification: "Pending local checks."
  Rollback Plan: "Revert the client default commit."
  Findings: "Deployment remains unchanged."
id_source: "generated"
---
## Summary

Prefill the multiplayer menu with the public relay in ordinary builds.

## Scope

Settings, menu hint, persistence tests and network instructions.

## Plan

Set the requested client default, retain INI and build overrides, document and test precedence.

## Verify Steps

1. Run offline relay_settings tests with unset, empty and custom BURSEG_RELAY values.
2. Check the graphical client offline and run git diff --check.

## Verification

Pending local checks.

## Rollback Plan

Revert the client default commit.

## Findings

Deployment remains unchanged.
