---
id: "202612300405-VWFGMD"
title: "Align multiplayer lobby, music, feedback and scouting with campaign"
result_summary: "Preserved lobby readiness and house locks, updated multiplayer controls and layout, restored music and aligned order feedback and scouting."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 19
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-30T04:06:04.012Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-30T04:16:46.022Z"
  updated_by: "CODER"
  note: "Preserved lobby readiness and house locks, updated multiplayer controls and layout, restored music and aligned order feedback and scouting."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-30T04:16:38.012Z"
  updated_by: "EVALUATOR"
  note: "Roster confirmations, keyboard navigation, layout, music, feedback and scouting covered by offline checks."
  evaluated_sha: "d3679a2cbebfc72429814cdce5f4dce16aee2437"
  blueprint_digest: "e8082cccc8222700bf24df71e078a385c1259c0d75ee6bbe7a8f681f2dd87bad"
  evidence_refs:
    - ".agentplane/tasks/202612300405-VWFGMD/README.md"
    - ".agentplane/tasks/202612300405-VWFGMD/quality/20261230-041638012-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612300405-VWFGMD/quality/20261230-041638012-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612300405-VWFGMD/quality/20261230-041638012-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612300405-VWFGMD/blueprint/resolved-snapshot.json"
    - "cargo test --offline"
    - "cargo test --offline --features graphical --bin openburseg"
    - "cargo test --offline --lib stock_ornithopter -- --ignored"
  findings:
    - "Stock flight has zero table sight. The requested multiplayer exploration uses a one-cell minimum."
commit:
  hash: "d3679a2cbebfc72429814cdce5f4dce16aee2437"
  message: "🎮 VWFGMD code: preserve ready players and align multiplayer controls, audio and scouting"
comments:
  -
    author: "CODER"
    body: "Start: Implement approved lobby and gameplay parity changes with offline checks."
  -
    author: "CODER"
    body: "Blocked: Initial playlist test failed during local regression validation."
  -
    author: "CODER"
    body: "Start: Extend the twelve-entry test fixture to include selector 12 and rerun checks."
  -
    author: "CODER"
    body: "Blocked: Resolve obsolete readiness expectation under clarified roster behavior."
  -
    author: "CODER"
    body: "Start: Apply user clarification to all remaining humans and test seat reuse."
  -
    author: "CODER"
    body: "Blocked: Existing bot round-trip test expects the obsolete guest readiness reset."
  -
    author: "CODER"
    body: "Start: Align the bot scenario with the confirmed all-seat readiness rule."
  -
    author: "CODER"
    body: "Verified: Preserved lobby readiness and house locks, updated multiplayer controls and layout, restored music and aligned order feedback and scouting.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-30T04:06:04.612Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Implement approved lobby and gameplay parity changes with offline checks."
  -
    type: "status"
    at: "2026-12-30T04:10:49.651Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Initial playlist test failed during local regression validation."
  -
    type: "status"
    at: "2026-12-30T04:10:55.703Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Extend the twelve-entry test fixture to include selector 12 and rerun checks."
  -
    type: "status"
    at: "2026-12-30T04:13:04.799Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Resolve obsolete readiness expectation under clarified roster behavior."
  -
    type: "status"
    at: "2026-12-30T04:13:09.640Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Apply user clarification to all remaining humans and test seat reuse."
  -
    type: "status"
    at: "2026-12-30T04:14:38.508Z"
    author: "CODER"
    from: "DOING"
    to: "BLOCKED"
    note: "Blocked: Existing bot round-trip test expects the obsolete guest readiness reset."
  -
    type: "status"
    at: "2026-12-30T04:14:39.796Z"
    author: "CODER"
    from: "BLOCKED"
    to: "DOING"
    note: "Start: Align the bot scenario with the confirmed all-seat readiness rule."
  -
    type: "verify"
    at: "2026-12-30T04:16:31.551Z"
    author: "CODER"
    state: "ok"
    note: "955 tests passed across default, graphical and stock asset runs. Graphical check and seven menu tests passed after subtitle removal. Clean diff and formatting."
  -
    type: "verify"
    at: "2026-12-30T04:16:46.022Z"
    author: "CODER"
    state: "ok"
    note: "Preserved lobby readiness and house locks, updated multiplayer controls and layout, restored music and aligned order feedback and scouting."
  -
    type: "status"
    at: "2026-12-30T04:16:46.117Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Preserved lobby readiness and house locks, updated multiplayer controls and layout, restored music and aligned order feedback and scouting.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-30T04:16:46.118Z"
doc_updated_by: "CODER"
description: "Preserve host readiness, support keyboard navigation, reorder lobby controls and focus, share music preferences, feedback and aircraft exploration."
sections:
  Summary: "Resolve eight multiplayer usability and gameplay issues."
  Scope: "Lobby, keyboard and focus, music preferences and playback, feedback, fog and regression tests."
  Plan: "Preserve host Ready, align keyboard, layout and focus, share music settings and campaign behavior, test locally."
  Verify Steps: |-
    1. Run cargo test --offline for lobby, navigation, gameplay and campaign regressions.
    2. Run git diff --check and inspect control placement, focus, feedback and music routing.
  Verification: |-
    Pending local verification.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-30T04:16:31.551Z — VERIFY — ok

    By: CODER

    Note: 955 tests passed across default, graphical and stock asset runs. Graphical check and seven menu tests passed after subtitle removal. Clean diff and formatting.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:16:31.232Z, excerpt_hash=sha256:f7e62461aa905db1016f4a83324b30bad9bb02dfe18afce1cbeceeb552e1cc30

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300405-VWFGMD/blueprint/resolved-snapshot.json
    - old_digest: e8082cccc8222700bf24df71e078a385c1259c0d75ee6bbe7a8f681f2dd87bad
    - current_digest: e8082cccc8222700bf24df71e078a385c1259c0d75ee6bbe7a8f681f2dd87bad
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300405-VWFGMD

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612300405-VWFGMD
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-30T04:16:46.022Z — VERIFY — ok

    By: CODER

    Note: Preserved lobby readiness and house locks, updated multiplayer controls and layout, restored music and aligned order feedback and scouting.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:16:31.614Z, excerpt_hash=sha256:f7e62461aa905db1016f4a83324b30bad9bb02dfe18afce1cbeceeb552e1cc30

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300405-VWFGMD/blueprint/resolved-snapshot.json
    - old_digest: e8082cccc8222700bf24df71e078a385c1259c0d75ee6bbe7a8f681f2dd87bad
    - current_digest: e8082cccc8222700bf24df71e078a385c1259c0d75ee6bbe7a8f681f2dd87bad
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612300405-VWFGMD

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612300405-VWFGMD --result verified-202612300405-VWFGMD --commit cf2220f1734dd538b8076e4b92b393b21b24a541
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the scoped implementation commit."
  Findings: |-
    User clarified that all remaining humans retain Ready on roster changes and house changes require explicit unready. Removed the private skirmish subtitle. Updated two obsolete reset assertions and expanded the music test fixture for selector 12. All reruns passed.
    Stock campaign reveal_unit uses zero sight for the ornithopter before launch. Multiplayer adds a minimum flight radius of one cell for this unit only, retaining the launch reveal and observer filtering. Campaign remains unchanged.
    Command: cargo test --offline
    Result: pass
    Evidence: 867 passed including both loopback checks.
    Scope: lobby revision, seat reuse, placement, visibility, music and engine regressions.
    Command: cargo test --offline --features graphical --bin openburseg
    Result: pass
    Evidence: 87 passed.
    Scope: graphics host, navigation and persisted music.
    Command: cargo test --offline --lib stock_ornithopter -- --ignored
    Result: pass
    Evidence: 1 passed with local assets.
    Scope: flight and launch sight for owner versus opponent.
    Command: cargo check --offline --features graphical --bin openburseg
    Result: pass
    Evidence: graphical client compiled again after removing subtitle.
    Scope: desktop menu and gameplay bindings.
    Command: cargo test --offline --features graphical --bin openburseg multiplayer_input
    Result: pass
    Evidence: 7 passed after subtitle removal.
    Scope: multiplayer focus and navigation.
    Command: git diff --check
    Result: pass
    Evidence: clean diff and rustfmt checks. Reviewed address width, left refresh icon bounds and audio routing. No interactive playthrough or speaker check.
    Scope: implementation files.
id_source: "generated"
---
## Summary

Resolve eight multiplayer usability and gameplay issues.

## Scope

Lobby, keyboard and focus, music preferences and playback, feedback, fog and regression tests.

## Plan

Preserve host Ready, align keyboard, layout and focus, share music settings and campaign behavior, test locally.

## Verify Steps

1. Run cargo test --offline for lobby, navigation, gameplay and campaign regressions.
2. Run git diff --check and inspect control placement, focus, feedback and music routing.

## Verification

Pending local verification.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-30T04:16:31.551Z — VERIFY — ok

By: CODER

Note: 955 tests passed across default, graphical and stock asset runs. Graphical check and seven menu tests passed after subtitle removal. Clean diff and formatting.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:16:31.232Z, excerpt_hash=sha256:f7e62461aa905db1016f4a83324b30bad9bb02dfe18afce1cbeceeb552e1cc30

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300405-VWFGMD/blueprint/resolved-snapshot.json
- old_digest: e8082cccc8222700bf24df71e078a385c1259c0d75ee6bbe7a8f681f2dd87bad
- current_digest: e8082cccc8222700bf24df71e078a385c1259c0d75ee6bbe7a8f681f2dd87bad
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300405-VWFGMD

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612300405-VWFGMD
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-30T04:16:46.022Z — VERIFY — ok

By: CODER

Note: Preserved lobby readiness and house locks, updated multiplayer controls and layout, restored music and aligned order feedback and scouting.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-30T04:16:31.614Z, excerpt_hash=sha256:f7e62461aa905db1016f4a83324b30bad9bb02dfe18afce1cbeceeb552e1cc30

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612300405-VWFGMD/blueprint/resolved-snapshot.json
- old_digest: e8082cccc8222700bf24df71e078a385c1259c0d75ee6bbe7a8f681f2dd87bad
- current_digest: e8082cccc8222700bf24df71e078a385c1259c0d75ee6bbe7a8f681f2dd87bad
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612300405-VWFGMD

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612300405-VWFGMD --result verified-202612300405-VWFGMD --commit cf2220f1734dd538b8076e4b92b393b21b24a541
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the scoped implementation commit.

## Findings

User clarified that all remaining humans retain Ready on roster changes and house changes require explicit unready. Removed the private skirmish subtitle. Updated two obsolete reset assertions and expanded the music test fixture for selector 12. All reruns passed.
Stock campaign reveal_unit uses zero sight for the ornithopter before launch. Multiplayer adds a minimum flight radius of one cell for this unit only, retaining the launch reveal and observer filtering. Campaign remains unchanged.
Command: cargo test --offline
Result: pass
Evidence: 867 passed including both loopback checks.
Scope: lobby revision, seat reuse, placement, visibility, music and engine regressions.
Command: cargo test --offline --features graphical --bin openburseg
Result: pass
Evidence: 87 passed.
Scope: graphics host, navigation and persisted music.
Command: cargo test --offline --lib stock_ornithopter -- --ignored
Result: pass
Evidence: 1 passed with local assets.
Scope: flight and launch sight for owner versus opponent.
Command: cargo check --offline --features graphical --bin openburseg
Result: pass
Evidence: graphical client compiled again after removing subtitle.
Scope: desktop menu and gameplay bindings.
Command: cargo test --offline --features graphical --bin openburseg multiplayer_input
Result: pass
Evidence: 7 passed after subtitle removal.
Scope: multiplayer focus and navigation.
Command: git diff --check
Result: pass
Evidence: clean diff and rustfmt checks. Reviewed address width, left refresh icon bounds and audio routing. No interactive playthrough or speaker check.
Scope: implementation files.
