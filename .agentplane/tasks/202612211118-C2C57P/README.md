---
id: "202612211118-C2C57P"
title: "Specify deterministic LAN and internet skirmishes for OpenBurseg"
result_summary: "verified-202612211118-C2C57P"
status: "DONE"
priority: "med"
owner: "DOCS"
revision: 37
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
  updated_at: "2026-12-21T11:42:47.976Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-21T11:58:02.178Z"
  updated_by: "CODER"
  note: "verified-202612211118-C2C57P"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-21T11:57:36.654Z"
  updated_by: "EVALUATOR"
  note: "The network branch delivers the requested implementation specification. Close the documentation task."
  evaluated_sha: "86f3384abde6ac6078a33b117a9e4f47a68842df"
  blueprint_digest: "32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce"
  evidence_refs:
    - ".agentplane/tasks/202612211118-C2C57P/README.md"
    - ".agentplane/tasks/202612211118-C2C57P/quality/20261221-115736654-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612211118-C2C57P/quality/20261221-115736654-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612211118-C2C57P/quality/20261221-115736654-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json"
    - "docs/specs/network.md"
    - "git diff --check b598568 HEAD -- docs/specs/network.md"
    - "node .agentplane/policy/check-routing.mjs"
    - "ap doctor"
  findings:
    - "Sections 1–3 specify the host-only bot choice, three distinct houses and unchanged single-player 17/49 limits. Sections 4–7 define host authority, per-seat events, snapshot handoff, LAN and Internet relay. Section 8 covers regression and recovery tests."
    - "Reviewed 86f3384 on network against the verified scope. All 62 references, snapshot cutover examples, roster constraints, routing, whitespace and doctor checks passed."
commit:
  hash: "86f3384abde6ac6078a33b117a9e4f47a68842df"
  message: "📝 C2C57P docs: specify host events, full snapshots and three-house matches"
comments:
  -
    author: "DOCS"
    body: "Start: Specify deterministic multiplayer on the requested network branch with engine references and testable rollout gates."
  -
    author: "CODER"
    body: "Verified: verified-202612211118-C2C57P. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-21T11:18:46.432Z"
    author: "DOCS"
    from: "TODO"
    to: "DOING"
    note: "Start: Specify deterministic multiplayer on the requested network branch with engine references and testable rollout gates."
  -
    type: "verify"
    at: "2026-12-21T11:25:11.776Z"
    author: "DOCS"
    state: "ok"
    note: "Verified docs/specs/network.md in f3f30ee on network. Routing and doctor passed. Checked 35 references, Markdown structure, lockstep and recovery examples, universal UNIT budget, delivery gates and staged scope."
  -
    type: "verify"
    at: "2026-12-21T11:25:18.035Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612211118-C2C57P"
  -
    type: "verify"
    at: "2026-12-21T11:35:26.736Z"
    author: "DOCS"
    state: "needs_rework"
    note: "The user revised the rules after verification. Preserve single-player UNIT behavior, limit the fixed budget to network matches and audit the implementation blockers."
  -
    type: "verify"
    at: "2026-12-21T11:37:47.837Z"
    author: "DOCS"
    state: "ok"
    note: "Verified 75a66b0 on network. All 48 references, rule selection, balance safeguards, protocol arithmetic, whitespace, routing and doctor passed. Implementation is outside this documentation task."
  -
    type: "verify"
    at: "2026-12-21T11:41:29.240Z"
    author: "DOCS"
    state: "needs_rework"
    note: "User requested replacement of lockstep with a single authoritative host, event replication and on-demand full player state."
  -
    type: "verify"
    at: "2026-12-21T11:49:06.000Z"
    author: "DOCS"
    state: "ok"
    note: "Verified network specification 86f3384. Checked three valid rosters, host-only bot controls, filtered event streams, full snapshot cutover and gap examples, 62 links, solo balance, routing, doctor and commit scope."
  -
    type: "verify"
    at: "2026-12-21T11:57:41.176Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612211118-C2C57P"
  -
    type: "verify"
    at: "2026-12-21T11:58:02.178Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612211118-C2C57P"
  -
    type: "status"
    at: "2026-12-21T11:58:02.494Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612211118-C2C57P. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-21T11:58:02.497Z"
doc_updated_by: "CODER"
description: "Create the requested local network branch and write docs/specs/network.md covering equal UNIT instruction limits, multiplayer rules, lockstep, coordinator, transport, recovery, cross-play and measurable delivery gates."
sections:
  Summary: "Specify host-authoritative LAN and Internet matches for up to three distinct houses, including a bot only at the host's request. Document event-driven views, full snapshots and independent recovery."
  Scope: "Rewrite docs/specs/network.md for network matches with two or three unique houses, at most three total participants including an optional host-run bot, direct LAN, relay, event updates and full player snapshots. No runtime changes."
  Plan: "Specify an authoritative host for 2–3 distinct houses including an optional third-seat bot. Document event streams, solicited full snapshots, direct LAN, Internet relay, bot decisions, elimination, recovery and unchanged single-player rules. Check code links, examples, player matrix, routing, doctor and git scope."
  Verify Steps: |-
    1. Verify branch network, git diff --cached --check and preservation of unrelated edits. Resolve references and check Markdown structure.
    2. Check 2–3 unique houses, simultaneous losses and host elimination, one authority, privacy, command retries, motion, two independent snapshot streams, overflow, reconnect, terminal behavior and unchanged solo 17/49 versus network 49. Remove obsolete lockstep requirements.
    3. Run node .agentplane/policy/check-routing.mjs and ap doctor.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-21T11:25:11.776Z — VERIFY — ok

    By: DOCS

    Note: Verified docs/specs/network.md in f3f30ee on network. Routing and doctor passed. Checked 35 references, Markdown structure, lockstep and recovery examples, universal UNIT budget, delivery gates and staged scope.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:25:11.513Z, excerpt_hash=sha256:529b8bc5b75942641f00fe84911558f2796a34c603ebb003bce06db1540e386b

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
    - old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211118-C2C57P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612211118-C2C57P
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-21T11:25:18.035Z — VERIFY — ok

    By: CODER

    Note: verified-202612211118-C2C57P
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:25:11.827Z, excerpt_hash=sha256:529b8bc5b75942641f00fe84911558f2796a34c603ebb003bce06db1540e386b

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
    - old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211118-C2C57P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit f3f30ee673f4bfc38e9ecaa7c789725859fa613e
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-21T11:35:26.736Z — VERIFY — needs_rework

    By: DOCS

    Note: The user revised the rules after verification. Preserve single-player UNIT behavior, limit the fixed budget to network matches and audit the implementation blockers.
    Attempts: 1

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:25:18.085Z, excerpt_hash=sha256:529b8bc5b75942641f00fe84911558f2796a34c603ebb003bce06db1540e386b

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
    - old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211118-C2C57P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit f3f30ee673f4bfc38e9ecaa7c789725859fa613e
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-21T11:37:47.837Z — VERIFY — ok

    By: DOCS

    Note: Verified 75a66b0 on network. All 48 references, rule selection, balance safeguards, protocol arithmetic, whitespace, routing and doctor passed. Implementation is outside this documentation task.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:37:47.015Z, excerpt_hash=sha256:2938135cb911bded44472edb18af4ac51386e2bf90a2e7691eaa77b86253dbaa

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
    - old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211118-C2C57P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612211118-C2C57P
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-21T11:41:29.240Z — VERIFY — needs_rework

    By: DOCS

    Note: User requested replacement of lockstep with a single authoritative host, event replication and on-demand full player state.
    Attempts: 1

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:37:48.061Z, excerpt_hash=sha256:2938135cb911bded44472edb18af4ac51386e2bf90a2e7691eaa77b86253dbaa

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
    - old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211118-C2C57P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit 75a66b04f3fc86fa0c2e9b56f369c390545447e4
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-21T11:49:06.000Z — VERIFY — ok

    By: DOCS

    Note: Verified network specification 86f3384. Checked three valid rosters, host-only bot controls, filtered event streams, full snapshot cutover and gap examples, 62 links, solo balance, routing, doctor and commit scope.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:48:51.369Z, excerpt_hash=sha256:e36561e2fba80229acf74ae9e8bfe1eadac23a66c2d6da92514ad7e666b9b429

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
    - old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211118-C2C57P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612211118-C2C57P
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-21T11:57:41.176Z — VERIFY — ok

    By: CODER

    Note: verified-202612211118-C2C57P
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:49:06.057Z, excerpt_hash=sha256:e36561e2fba80229acf74ae9e8bfe1eadac23a66c2d6da92514ad7e666b9b429

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
    - old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211118-C2C57P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit 86f3384abde6ac6078a33b117a9e4f47a68842df
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-21T11:58:02.178Z — VERIFY — ok

    By: CODER

    Note: verified-202612211118-C2C57P
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:57:41.292Z, excerpt_hash=sha256:e36561e2fba80229acf74ae9e8bfe1eadac23a66c2d6da92514ad7e666b9b429

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
    - old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211118-C2C57P

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit 58c89f14e3893fadf399e2f10b06e425b4eaa186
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
    Scope: docs/specs/network.md on network. The user replaced lockstep with a host-authoritative event stream and on-demand state recovery, then specified three unique houses and an optional host-selected bot.
    Links: docs/specs/network.md sections 1–8 reference mission, simulation, HUD, radar, AI, visibility, capacity, saves, replay tests and distribution policy.
    Command: node .agentplane/policy/check-routing.mjs
    Result: pass
    Evidence: policy routing OK.
    Command: ap doctor
    Result: pass
    Evidence: doctor OK, zero errors or warnings, one informational blueprint entry.
    Command: git diff --cached --check
    Result: pass
    Evidence: specification-only staged scope during review. Checked 62 local references and line ranges, Markdown tables and fences, all three start rosters and unique house permutations. Checked sample stream 310 through 313, duplicate 310, gap at 312 and independent guest sequence 91. Reviewed single-player 17/49 versus network 49 and removal of lockstep requirements.
    Command: git branch --show-current
    Result: pass
    Evidence: network.
    Review scope: documentation and example arithmetic only. No game implementation or traffic measurements. Original unrelated edits remain byte-identical. The evaluator gate requires clean unrelated tracked paths and remains pending without approval to move those files.
id_source: "generated"
---
## Summary

Specify host-authoritative LAN and Internet matches for up to three distinct houses, including a bot only at the host's request. Document event-driven views, full snapshots and independent recovery.

## Scope

Rewrite docs/specs/network.md for network matches with two or three unique houses, at most three total participants including an optional host-run bot, direct LAN, relay, event updates and full player snapshots. No runtime changes.

## Plan

Specify an authoritative host for 2–3 distinct houses including an optional third-seat bot. Document event streams, solicited full snapshots, direct LAN, Internet relay, bot decisions, elimination, recovery and unchanged single-player rules. Check code links, examples, player matrix, routing, doctor and git scope.

## Verify Steps

1. Verify branch network, git diff --cached --check and preservation of unrelated edits. Resolve references and check Markdown structure.
2. Check 2–3 unique houses, simultaneous losses and host elimination, one authority, privacy, command retries, motion, two independent snapshot streams, overflow, reconnect, terminal behavior and unchanged solo 17/49 versus network 49. Remove obsolete lockstep requirements.
3. Run node .agentplane/policy/check-routing.mjs and ap doctor.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-21T11:25:11.776Z — VERIFY — ok

By: DOCS

Note: Verified docs/specs/network.md in f3f30ee on network. Routing and doctor passed. Checked 35 references, Markdown structure, lockstep and recovery examples, universal UNIT budget, delivery gates and staged scope.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:25:11.513Z, excerpt_hash=sha256:529b8bc5b75942641f00fe84911558f2796a34c603ebb003bce06db1540e386b

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
- old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211118-C2C57P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612211118-C2C57P
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-21T11:25:18.035Z — VERIFY — ok

By: CODER

Note: verified-202612211118-C2C57P
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:25:11.827Z, excerpt_hash=sha256:529b8bc5b75942641f00fe84911558f2796a34c603ebb003bce06db1540e386b

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
- old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211118-C2C57P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit f3f30ee673f4bfc38e9ecaa7c789725859fa613e
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-21T11:35:26.736Z — VERIFY — needs_rework

By: DOCS

Note: The user revised the rules after verification. Preserve single-player UNIT behavior, limit the fixed budget to network matches and audit the implementation blockers.
Attempts: 1

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:25:18.085Z, excerpt_hash=sha256:529b8bc5b75942641f00fe84911558f2796a34c603ebb003bce06db1540e386b

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
- old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211118-C2C57P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit f3f30ee673f4bfc38e9ecaa7c789725859fa613e
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-21T11:37:47.837Z — VERIFY — ok

By: DOCS

Note: Verified 75a66b0 on network. All 48 references, rule selection, balance safeguards, protocol arithmetic, whitespace, routing and doctor passed. Implementation is outside this documentation task.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:37:47.015Z, excerpt_hash=sha256:2938135cb911bded44472edb18af4ac51386e2bf90a2e7691eaa77b86253dbaa

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
- old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211118-C2C57P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612211118-C2C57P
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-21T11:41:29.240Z — VERIFY — needs_rework

By: DOCS

Note: User requested replacement of lockstep with a single authoritative host, event replication and on-demand full player state.
Attempts: 1

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:37:48.061Z, excerpt_hash=sha256:2938135cb911bded44472edb18af4ac51386e2bf90a2e7691eaa77b86253dbaa

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
- old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211118-C2C57P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit 75a66b04f3fc86fa0c2e9b56f369c390545447e4
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-21T11:49:06.000Z — VERIFY — ok

By: DOCS

Note: Verified network specification 86f3384. Checked three valid rosters, host-only bot controls, filtered event streams, full snapshot cutover and gap examples, 62 links, solo balance, routing, doctor and commit scope.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:48:51.369Z, excerpt_hash=sha256:e36561e2fba80229acf74ae9e8bfe1eadac23a66c2d6da92514ad7e666b9b429

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
- old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211118-C2C57P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612211118-C2C57P
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-21T11:57:41.176Z — VERIFY — ok

By: CODER

Note: verified-202612211118-C2C57P
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:49:06.057Z, excerpt_hash=sha256:e36561e2fba80229acf74ae9e8bfe1eadac23a66c2d6da92514ad7e666b9b429

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
- old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211118-C2C57P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit 86f3384abde6ac6078a33b117a9e4f47a68842df
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-21T11:58:02.178Z — VERIFY — ok

By: CODER

Note: verified-202612211118-C2C57P
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T11:57:41.292Z, excerpt_hash=sha256:e36561e2fba80229acf74ae9e8bfe1eadac23a66c2d6da92514ad7e666b9b429

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211118-C2C57P/blueprint/resolved-snapshot.json
- old_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- current_digest: 32b02971768cf95d8d3c39651021e0f78b53eae23b52f3aa00603da4963444ce
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211118-C2C57P

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612211118-C2C57P --result verified-202612211118-C2C57P --commit 58c89f14e3893fadf399e2f10b06e425b4eaa186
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

Scope: docs/specs/network.md on network. The user replaced lockstep with a host-authoritative event stream and on-demand state recovery, then specified three unique houses and an optional host-selected bot.
Links: docs/specs/network.md sections 1–8 reference mission, simulation, HUD, radar, AI, visibility, capacity, saves, replay tests and distribution policy.
Command: node .agentplane/policy/check-routing.mjs
Result: pass
Evidence: policy routing OK.
Command: ap doctor
Result: pass
Evidence: doctor OK, zero errors or warnings, one informational blueprint entry.
Command: git diff --cached --check
Result: pass
Evidence: specification-only staged scope during review. Checked 62 local references and line ranges, Markdown tables and fences, all three start rosters and unique house permutations. Checked sample stream 310 through 313, duplicate 310, gap at 312 and independent guest sequence 91. Reviewed single-player 17/49 versus network 49 and removal of lockstep requirements.
Command: git branch --show-current
Result: pass
Evidence: network.
Review scope: documentation and example arithmetic only. No game implementation or traffic measurements. Original unrelated edits remain byte-identical. The evaluator gate requires clean unrelated tracked paths and remains pending without approval to move those files.
