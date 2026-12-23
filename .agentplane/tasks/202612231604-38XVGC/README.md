---
id: "202612231604-38XVGC"
title: "Listen on all LAN interfaces when hosting"
status: "DOING"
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
  updated_at: "2026-12-23T16:05:48.363Z"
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
    body: "Start: Separate LAN hosting from direct join input and verify IPv4 and IPv6 listeners locally."
  -
    author: "CODER"
    body: "Blocked: The commit hook requires the code scope for this task. Retrying with the permitted scope."
  -
    author: "CODER"
    body: "Start: Resume after identifying the allowed code scope, with unchanged implementation and validation."
events:
  -
    type: "status"
    at: "2026-12-23T16:05:06.889Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Separate LAN hosting from direct join input and verify IPv4 and IPv6 listeners locally."
  -
    type: "status"
    at: "2026-12-23T16:08:20.915Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: The commit hook requires the code scope for this task. Retrying with the permitted scope."
  -
    type: "status"
    at: "2026-12-23T16:08:25.800Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Resume after identifying the allowed code scope, with unchanged implementation and validation."
doc_version: 3
doc_updated_at: "2026-12-23T16:08:25.800Z"
doc_updated_by: "CODER"
description: "Separate direct join input from hosting, listen on available IPv4 and IPv6 interfaces on port 8788, preserve relay and test locally."
sections:
  Summary: |-
    Listen on all LAN interfaces when hosting

    Separate direct join input from hosting, listen on available IPv4 and IPv6 interfaces on port 8788, preserve relay and test locally.
  Scope: "Host on IPv4 and IPv6 wildcard interfaces, keep IP input for join only, enumerate and copy non-loopback LAN endpoints in the lobby using native Cargo dependencies. Preserve relay behavior and trusted peer checks."
  Plan: "Separate host and join controls. Bind wildcard sockets on port 8788. List and copy non-loopback LAN addresses in the lobby. Test filtering and loopback connections and build the client."
  Verify Steps: |-
    1. Run cargo test --offline --lib network:: to check LAN address filtering, loopback connections and parsing.
    2. Run cargo check --offline --features graphical --bin openburseg to validate the menu build.
    3. Inspect join-only input, address copying and relay routing. Run git diff --check.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "The commit hook rejected the multiplayer scope. Retry with the allowed code scope and unchanged paths. The first verify-show output was truncated by head and was re-read successfully. No external multiplayer tests or interactive UI checks were run."
id_source: "generated"
---
## Summary

Listen on all LAN interfaces when hosting

Separate direct join input from hosting, listen on available IPv4 and IPv6 interfaces on port 8788, preserve relay and test locally.

## Scope

Host on IPv4 and IPv6 wildcard interfaces, keep IP input for join only, enumerate and copy non-loopback LAN endpoints in the lobby using native Cargo dependencies. Preserve relay behavior and trusted peer checks.

## Plan

Separate host and join controls. Bind wildcard sockets on port 8788. List and copy non-loopback LAN addresses in the lobby. Test filtering and loopback connections and build the client.

## Verify Steps

1. Run cargo test --offline --lib network:: to check LAN address filtering, loopback connections and parsing.
2. Run cargo check --offline --features graphical --bin openburseg to validate the menu build.
3. Inspect join-only input, address copying and relay routing. Run git diff --check.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

The commit hook rejected the multiplayer scope. Retry with the allowed code scope and unchanged paths. The first verify-show output was truncated by head and was re-read successfully. No external multiplayer tests or interactive UI checks were run.
