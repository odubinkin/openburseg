---
id: "202612270451-SRVNZQ"
title: "Match campaign effect visibility in multiplayer"
result_summary: "Matched campaign effect visibility and kept legacy saves readable without a live victim field."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-27T04:51:39.637Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-27T04:53:34.873Z"
  updated_by: "CODER"
  note: "Matched campaign effect visibility and kept legacy saves readable without a live victim field."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-27T04:53:32.106Z"
  updated_by: "EVALUATOR"
  note: "Sprite visibility matches campaign and legacy save prefixes are consumed."
  evaluated_sha: "830256c3e367c8cd0f743b08cdf3e0a84a15930e"
  blueprint_digest: "fb2ebfefe488d02a6081943bf17d8cfa6a31eeb9053f4f6b95abfb745c27b73b"
  evidence_refs:
    - ".agentplane/tasks/202612270451-SRVNZQ/README.md"
    - ".agentplane/tasks/202612270451-SRVNZQ/quality/20261227-045332106-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612270451-SRVNZQ/quality/20261227-045332106-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612270451-SRVNZQ/quality/20261227-045332106-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612270451-SRVNZQ/blueprint/resolved-snapshot.json"
    - "cargo test --offline --lib"
    - "src/world/map/tests.rs"
  findings:
    - "The regression checks published effect frames and hidden units. No multiplayer save feature or unrelated actor filtering changes."
commit:
  hash: "830256c3e367c8cd0f743b08cdf3e0a84a15930e"
  message: "🎮 SRVNZQ code: show campaign effects over shroud and skip legacy victim bytes"
comments:
  -
    author: "CODER"
    body: "Start: match campaign effects and preserve both legacy save layouts."
  -
    author: "CODER"
    body: "Verified: Matched campaign effect visibility and kept legacy saves readable without a live victim field.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-27T04:51:40.051Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: match campaign effects and preserve both legacy save layouts."
  -
    type: "verify"
    at: "2026-12-27T04:53:31.596Z"
    author: "CODER"
    state: "ok"
    note: "Campaign-style shrouded effects render without unit or terrain disclosure. Legacy saves normalize on write. All 818 enabled library tests passed."
  -
    type: "verify"
    at: "2026-12-27T04:53:34.873Z"
    author: "CODER"
    state: "ok"
    note: "Matched campaign effect visibility and kept legacy saves readable without a live victim field."
  -
    type: "status"
    at: "2026-12-27T04:53:34.966Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Matched campaign effect visibility and kept legacy saves readable without a live victim field.. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-27T04:53:34.967Z"
doc_updated_by: "CODER"
description: "Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding."
sections:
  Summary: |-
    Match campaign effect visibility in multiplayer

    Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding.
  Scope: |-
    - In scope: Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding.
    - Out of scope: unrelated refactors not required for "Match campaign effect visibility in multiplayer".
  Plan: "Match campaign sprite visibility over shroud, retain actor and map filtering, remove the live victim marker and discard its legacy bytes. Exercise network and save regressions."
  Verify Steps: |-
    1. Run cargo test --offline --lib save for canonical and legacy effect layouts.
    2. Run cargo test --offline --lib and check multiplayer effects through shroud, lifetime and hidden actor isolation.
    3. Run git diff --check and inspect staged paths.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-27T04:53:31.596Z — VERIFY — ok

    By: CODER

    Note: Campaign-style shrouded effects render without unit or terrain disclosure. Legacy saves normalize on write. All 818 enabled library tests passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:53:31.310Z, excerpt_hash=sha256:c270d214dded77ee956c1d9c1ffec61d3c6eb0921b89cab0988065b6a54ad518

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270451-SRVNZQ/blueprint/resolved-snapshot.json
    - old_digest: fb2ebfefe488d02a6081943bf17d8cfa6a31eeb9053f4f6b95abfb745c27b73b
    - current_digest: fb2ebfefe488d02a6081943bf17d8cfa6a31eeb9053f4f6b95abfb745c27b73b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612270451-SRVNZQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612270451-SRVNZQ
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-27T04:53:34.873Z — VERIFY — ok

    By: CODER

    Note: Matched campaign effect visibility and kept legacy saves readable without a live victim field.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:53:31.648Z, excerpt_hash=sha256:c270d214dded77ee956c1d9c1ffec61d3c6eb0921b89cab0988065b6a54ad518

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270451-SRVNZQ/blueprint/resolved-snapshot.json
    - old_digest: fb2ebfefe488d02a6081943bf17d8cfa6a31eeb9053f4f6b95abfb745c27b73b
    - current_digest: fb2ebfefe488d02a6081943bf17d8cfa6a31eeb9053f4f6b95abfb745c27b73b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612270451-SRVNZQ

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612270451-SRVNZQ --result verified-202612270451-SRVNZQ --commit abd842cc4923b34c9267cba66fba23df4f8bafdb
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
    Effect positions and palettes are visible over shroud as in campaign. Unit contacts, terrain and sound filtering are unchanged. Positional snapshots have no field tags, so the reader skips the known optional house only in the legacy layout.

    - Command: cargo test --offline --lib save
    - Result: pass
    - Evidence: 10 passed including both optional prefix values and canonical re-encoding.
    - Scope: campaign saves.

    - Command: cargo test --offline --lib campaign_effects_play_over_shroud
    - Result: pass
    - Evidence: both effects published in the rendered sprite list, no hidden contacts or added sight.
    - Scope: network snapshot and presentation.

    - Command: cargo test --offline --lib
    - Result: pass
    - Evidence: 818 passed, 49 ignored by default.
    - Scope: workspace libraries.

    - Command: git diff --check
    - Result: pass
    - Evidence: clean whitespace and seven reviewed Rust paths.
    - Scope: implementation.
id_source: "generated"
---
## Summary

Match campaign effect visibility in multiplayer

Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding.

## Scope

- In scope: Publish sprite effects over shroud without revealing actors or terrain. Remove victim from live effects and consume its optional legacy prefix only during save decoding.
- Out of scope: unrelated refactors not required for "Match campaign effect visibility in multiplayer".

## Plan

Match campaign sprite visibility over shroud, retain actor and map filtering, remove the live victim marker and discard its legacy bytes. Exercise network and save regressions.

## Verify Steps

1. Run cargo test --offline --lib save for canonical and legacy effect layouts.
2. Run cargo test --offline --lib and check multiplayer effects through shroud, lifetime and hidden actor isolation.
3. Run git diff --check and inspect staged paths.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-27T04:53:31.596Z — VERIFY — ok

By: CODER

Note: Campaign-style shrouded effects render without unit or terrain disclosure. Legacy saves normalize on write. All 818 enabled library tests passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:53:31.310Z, excerpt_hash=sha256:c270d214dded77ee956c1d9c1ffec61d3c6eb0921b89cab0988065b6a54ad518

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270451-SRVNZQ/blueprint/resolved-snapshot.json
- old_digest: fb2ebfefe488d02a6081943bf17d8cfa6a31eeb9053f4f6b95abfb745c27b73b
- current_digest: fb2ebfefe488d02a6081943bf17d8cfa6a31eeb9053f4f6b95abfb745c27b73b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612270451-SRVNZQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612270451-SRVNZQ
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-27T04:53:34.873Z — VERIFY — ok

By: CODER

Note: Matched campaign effect visibility and kept legacy saves readable without a live victim field.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-27T04:53:31.648Z, excerpt_hash=sha256:c270d214dded77ee956c1d9c1ffec61d3c6eb0921b89cab0988065b6a54ad518

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612270451-SRVNZQ/blueprint/resolved-snapshot.json
- old_digest: fb2ebfefe488d02a6081943bf17d8cfa6a31eeb9053f4f6b95abfb745c27b73b
- current_digest: fb2ebfefe488d02a6081943bf17d8cfa6a31eeb9053f4f6b95abfb745c27b73b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612270451-SRVNZQ

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612270451-SRVNZQ --result verified-202612270451-SRVNZQ --commit abd842cc4923b34c9267cba66fba23df4f8bafdb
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

Effect positions and palettes are visible over shroud as in campaign. Unit contacts, terrain and sound filtering are unchanged. Positional snapshots have no field tags, so the reader skips the known optional house only in the legacy layout.

- Command: cargo test --offline --lib save
- Result: pass
- Evidence: 10 passed including both optional prefix values and canonical re-encoding.
- Scope: campaign saves.

- Command: cargo test --offline --lib campaign_effects_play_over_shroud
- Result: pass
- Evidence: both effects published in the rendered sprite list, no hidden contacts or added sight.
- Scope: network snapshot and presentation.

- Command: cargo test --offline --lib
- Result: pass
- Evidence: 818 passed, 49 ignored by default.
- Scope: workspace libraries.

- Command: git diff --check
- Result: pass
- Evidence: clean whitespace and seven reviewed Rust paths.
- Scope: implementation.
