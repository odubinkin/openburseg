---
id: "202612211401-1YHSYA"
title: "Publish OpenBurseg 0.4.2 desktop builds"
result_summary: "OpenBurseg 0.4.2 published at https://github.com/odubinkin/openburseg/releases/tag/v0.4.2"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 10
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
  state: "ok"
  updated_at: "2026-12-21T14:25:56.977Z"
  updated_by: "CODER"
  note: "Release checks: git diff --check, Cargo manifest/lock/notes parity at 0.4.2, source quality and both Actions runs passed. Verified six published architectures and notices at v0.4.2."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-21T14:26:04.361Z"
  updated_by: "EVALUATOR"
  note: "All six release archives passed architecture and notice checks at the matching tag."
  evaluated_sha: "32efc04cdf5f81994113dd56ccf3f660eb2c7919"
  blueprint_digest: "4f3ca1ec48837fe5cba149e11c65259f6205a1e1d4dd9783c0eecb48776597c4"
  evidence_refs:
    - ".agentplane/tasks/202612211401-1YHSYA/README.md"
    - ".agentplane/tasks/202612211401-1YHSYA/quality/20261221-142604361-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612211401-1YHSYA/quality/20261221-142604361-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612211401-1YHSYA/quality/20261221-142604361-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612211401-1YHSYA/blueprint/resolved-snapshot.json"
    - "https://github.com/odubinkin/openburseg/actions/runs/50819326911"
    - "https://github.com/odubinkin/openburseg/releases/tag/v0.4.2"
  findings:
    - "Nested Intel signing fixed and validated on both macOS targets."
commit:
  hash: "32efc04cdf5f81994113dd56ccf3f660eb2c7919"
  message: "🍎 1YHSYA ops: sign nested macOS binaries before sealing the app"
comments:
  -
    author: "CODER"
    body: "Start: Configure and validate six desktop release packages on GitHub Actions."
  -
    author: "CODER"
    body: "Verified: GitHub Actions published six desktop builds for v0.4.2 with verified machine types and notices."
events:
  -
    type: "status"
    at: "2026-12-21T14:02:14.813Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Configure and validate six desktop release packages on GitHub Actions."
  -
    type: "verify"
    at: "2026-12-21T14:25:56.977Z"
    author: "CODER"
    state: "ok"
    note: "Release checks: git diff --check, Cargo manifest/lock/notes parity at 0.4.2, source quality and both Actions runs passed. Verified six published architectures and notices at v0.4.2."
  -
    type: "status"
    at: "2026-12-21T14:26:15.491Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: GitHub Actions published six desktop builds for v0.4.2 with verified machine types and notices."
doc_version: 3
doc_updated_at: "2026-12-21T14:26:15.491Z"
doc_updated_by: "CODER"
description: "Build six desktop packages with GitHub Actions and publish the current version from main."
sections:
  Summary: "Build and publish OpenBurseg 0.4.2 desktop packages on GitHub Actions."
  Scope: "Release workflow and notes for Linux, Windows and macOS on amd64 and arm64. No game data or version bump."
  Plan: "Release plan: version=0.4.2, tag=v0.4.2, scope=build six desktop archives in GitHub Actions, validate before tagging main and publish via GitHub Release."
  Verify Steps: "Check Cargo.lock and manifest parity, workflow syntax, release notes and git diff. Run the six builds on Actions before tagging and confirm the published asset list after pushing."
  Verification: |-
    Pending Actions checks.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-21T14:25:56.977Z — VERIFY — ok

    By: CODER

    Note: Release checks: git diff --check, Cargo manifest/lock/notes parity at 0.4.2, source quality and both Actions runs passed. Verified six published architectures and notices at v0.4.2.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T14:25:56.619Z, excerpt_hash=sha256:8eaef89ba334d305842d67720bab75ebac21987410592259ae07a2575d4eca00

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211401-1YHSYA/blueprint/resolved-snapshot.json
    - old_digest: 4f3ca1ec48837fe5cba149e11c65259f6205a1e1d4dd9783c0eecb48776597c4
    - current_digest: 4f3ca1ec48837fe5cba149e11c65259f6205a1e1d4dd9783c0eecb48776597c4
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612211401-1YHSYA

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612211401-1YHSYA
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the workflow commit on main. Never move a published tag."
  Findings: "AgentPlane release apply requires a version bump. The user approved Git publication at the current version. Run 50817474040 exposed unsigned Intel helpers, corrected in 32efc04. Command: gh run view 50817990505 and gh run view 50819326911. Result: pass. Evidence: all six builds passed before tagging and on tag push, publication succeeded. Scope: all desktop targets. Source quality 50819326755 passed. Downloaded all six via gh release download v0.4.2 and inspected ELF, PE and Mach-O machine fields and license files. No runtime gameplay checks. macOS signing is ad hoc."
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

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-21T14:25:56.977Z — VERIFY — ok

By: CODER

Note: Release checks: git diff --check, Cargo manifest/lock/notes parity at 0.4.2, source quality and both Actions runs passed. Verified six published architectures and notices at v0.4.2.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-21T14:25:56.619Z, excerpt_hash=sha256:8eaef89ba334d305842d67720bab75ebac21987410592259ae07a2575d4eca00

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612211401-1YHSYA/blueprint/resolved-snapshot.json
- old_digest: 4f3ca1ec48837fe5cba149e11c65259f6205a1e1d4dd9783c0eecb48776597c4
- current_digest: 4f3ca1ec48837fe5cba149e11c65259f6205a1e1d4dd9783c0eecb48776597c4
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612211401-1YHSYA

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612211401-1YHSYA
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the workflow commit on main. Never move a published tag.

## Findings

AgentPlane release apply requires a version bump. The user approved Git publication at the current version. Run 50817474040 exposed unsigned Intel helpers, corrected in 32efc04. Command: gh run view 50817990505 and gh run view 50819326911. Result: pass. Evidence: all six builds passed before tagging and on tag push, publication succeeded. Scope: all desktop targets. Source quality 50819326755 passed. Downloaded all six via gh release download v0.4.2 and inspected ELF, PE and Mach-O machine fields and license files. No runtime gameplay checks. macOS signing is ad hoc.
