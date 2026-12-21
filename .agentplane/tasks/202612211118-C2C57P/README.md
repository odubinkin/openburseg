---
id: "202612211118-C2C57P"
title: "Specify deterministic LAN and internet skirmishes for OpenBurseg"
status: "DOING"
priority: "med"
owner: "DOCS"
revision: 6
origin:
  system: "manual"
depends_on: []
tags:
  - "docs"
verify:
  - "ap doctor"
  - "node .agentplane/policy/check-routing.mjs"
plan_approval:
  state: "approved"
  updated_at: "2026-12-21T11:18:39.716Z"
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
    author: "DOCS"
    body: "Start: Specify deterministic multiplayer on the requested network branch with engine references and testable rollout gates."
events:
  -
    type: "status"
    at: "2026-12-21T11:18:46.432Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Specify deterministic multiplayer on the requested network branch with engine references and testable rollout gates."
doc_version: 3
doc_updated_at: "2026-12-21T11:18:46.432Z"
doc_updated_by: "DOCS"
description: "Create the requested local network branch and write docs/specs/network.md covering equal UNIT instruction limits, multiplayer rules, lockstep, coordinator, transport, recovery, cross-play and measurable delivery gates."
sections:
  Summary: |-
    Specify deterministic LAN and internet skirmishes for OpenBurseg

    Create the requested local network branch and write docs/specs/network.md covering equal UNIT instruction limits, multiplayer rules, lockstep, coordinator, transport, recovery, cross-play and measurable delivery gates.
  Scope: |-
    - In scope: Create the requested local network branch and write docs/specs/network.md covering equal UNIT instruction limits, multiplayer rules, lockstep, coordinator, transport, recovery, cross-play and measurable delivery gates.
    - Out of scope: unrelated refactors not required for "Specify deterministic LAN and internet skirmishes for OpenBurseg".
  Plan: "1. Create and switch to network from main without staging existing edits. 2. Author docs/specs/network.md with engine dependencies, skirmish semantics, lockstep protocol, LAN and online topology, failure handling and acceptance criteria. 3. Review references, verify branch and scope, run documentation checks and record results."
  Verify Steps: |-
    1. Check git branch --show-current equals network, verify the three original modified files retain their content and review the staged scope with git diff --cached --check.
    2. Resolve relative links and review docs/specs/network.md against engine call sites, the universal 49-instruction rule, a complete input and reconnect sequence, and measurable LAN, Internet and cross-play gates.
    3. Run node .agentplane/policy/check-routing.mjs and ap doctor and record results.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: |-
    - Revert task-related commit(s).
    - Re-run required checks to confirm rollback safety.
  Findings: "Baseline main b598568 has two unrelated modified task records and src/bin/host/gamepad.rs. Keep all three outside this change. No implementation, external connections or publication."
id_source: "generated"
---
## Summary

Specify deterministic LAN and internet skirmishes for OpenBurseg

Create the requested local network branch and write docs/specs/network.md covering equal UNIT instruction limits, multiplayer rules, lockstep, coordinator, transport, recovery, cross-play and measurable delivery gates.

## Scope

- In scope: Create the requested local network branch and write docs/specs/network.md covering equal UNIT instruction limits, multiplayer rules, lockstep, coordinator, transport, recovery, cross-play and measurable delivery gates.
- Out of scope: unrelated refactors not required for "Specify deterministic LAN and internet skirmishes for OpenBurseg".

## Plan

1. Create and switch to network from main without staging existing edits. 2. Author docs/specs/network.md with engine dependencies, skirmish semantics, lockstep protocol, LAN and online topology, failure handling and acceptance criteria. 3. Review references, verify branch and scope, run documentation checks and record results.

## Verify Steps

1. Check git branch --show-current equals network, verify the three original modified files retain their content and review the staged scope with git diff --cached --check.
2. Resolve relative links and review docs/specs/network.md against engine call sites, the universal 49-instruction rule, a complete input and reconnect sequence, and measurable LAN, Internet and cross-play gates.
3. Run node .agentplane/policy/check-routing.mjs and ap doctor and record results.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
<!-- END VERIFICATION RESULTS -->

## Rollback Plan

- Revert task-related commit(s).
- Re-run required checks to confirm rollback safety.

## Findings

Baseline main b598568 has two unrelated modified task records and src/bin/host/gamepad.rs. Keep all three outside this change. No implementation, external connections or publication.
