---
id: "202612211401-1YHSYA"
title: "Publish OpenBurseg 0.4.2 desktop builds"
status: "DOING"
priority: "med"
owner: "CODER"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "ops"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-21T14:02:14.317Z"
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
    body: "Start: Configure and validate six desktop release packages on GitHub Actions."
events:
  -
    type: "status"
    at: "2026-12-21T14:02:14.813Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Configure and validate six desktop release packages on GitHub Actions."
doc_version: 3
doc_updated_at: "2026-12-21T14:05:44.615Z"
doc_updated_by: "CODER"
description: "Build six desktop packages with GitHub Actions and publish the current version from main."
sections:
  Summary: "Build and publish OpenBurseg 0.4.2 desktop packages on GitHub Actions."
  Scope: "Release workflow and notes for Linux, Windows and macOS on amd64 and arm64. No game data or version bump."
  Plan: "Release plan: version=0.4.2, tag=v0.4.2, scope=build six desktop archives in GitHub Actions, validate before tagging main and publish via GitHub Release."
  Verify Steps: "Check Cargo.lock and manifest parity, workflow syntax, release notes and git diff. Run the six builds on Actions before tagging and confirm the published asset list after pushing."
  Verification: "Pending Actions checks."
  Rollback Plan: "Revert the workflow commit on main. Never move a published tag."
  Findings: "AgentPlane release apply bumps versions. The user authorized Git publication for the existing Cargo version. Run 50817474040 exposed unsigned nested Intel macOS code. Sign both helpers before sealing and verifying the app."
id_source: "generated"
---
## Summary

Build and publish OpenBurseg 0.4.2 desktop packages on GitHub Actions.

## Scope

Release workflow and notes for Linux, Windows and macOS on amd64 and arm64. No game data or version bump.

## Plan

Release plan: version=0.4.2, tag=v0.4.2, scope=build six desktop archives in GitHub Actions, validate before tagging main and publish via GitHub Release.

## Verify Steps

Check Cargo.lock and manifest parity, workflow syntax, release notes and git diff. Run the six builds on Actions before tagging and confirm the published asset list after pushing.

## Verification

Pending Actions checks.

## Rollback Plan

Revert the workflow commit on main. Never move a published tag.

## Findings

AgentPlane release apply bumps versions. The user authorized Git publication for the existing Cargo version. Run 50817474040 exposed unsigned nested Intel macOS code. Sign both helpers before sealing and verifying the app.
