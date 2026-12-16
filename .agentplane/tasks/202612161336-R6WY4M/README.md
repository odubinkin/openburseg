---
id: "202612161336-R6WY4M"
title: "Audition three Enhanced mixes in place of Classic"
result_summary: "Removed Classic and delivered three Enhanced mixes with local audition WAVs."
status: "DONE"
priority: "med"
owner: "CODER"
revision: 8
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify: []
plan_approval:
  state: "approved"
  updated_at: "2026-12-16T13:36:46.730Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-16T13:40:01.754Z"
  updated_by: "CODER"
  note: "723 tests passed. Visual checks, reference render identity, relative levels, clipping checks and diff checks passed."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-16T13:40:02.051Z"
  updated_by: "EVALUATOR"
  note: "Three Enhanced mixes share the same synth and can be auditioned live."
  evaluated_sha: "1a6e69e7b154d952e37fe2270201599f17b1fe0a"
  blueprint_digest: "8ac9c3574fdbe4231bc8a3d5f10a8de49c969083ae4254c2658f5b80d834a48b"
  evidence_refs:
    - ".agentplane/tasks/202612161336-R6WY4M/README.md"
    - ".agentplane/tasks/202612161336-R6WY4M/quality/20261216-134002051-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612161336-R6WY4M/quality/20261216-134002051-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612161336-R6WY4M/quality/20261216-134002051-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612161336-R6WY4M/blueprint/resolved-snapshot.json"
    - "cargo test --offline -p openburseg --features graphical"
    - "target/audio-audition"
  findings:
    - "Mode changes preserve score, filter history and sample position. Clear retains the prior Enhanced signal."
commit:
  hash: "1a6e69e7b154d952e37fe2270201599f17b1fe0a"
  message: "🧩 R6WY4M code: replace Classic with three live Enhanced listening profiles"
comments:
  -
    author: "CODER"
    body: "Start: Retire Classic and implement the three listening profiles."
  -
    author: "CODER"
    body: "Verified: Clear, Balanced and Warm live audio profiles, settings navigation and stock audio comparisons."
events:
  -
    type: "status"
    at: "2026-12-16T13:36:47.119Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: Retire Classic and implement the three listening profiles."
  -
    type: "verify"
    at: "2026-12-16T13:40:01.754Z"
    author: "CODER"
    state: "ok"
    note: "723 tests passed. Visual checks, reference render identity, relative levels, clipping checks and diff checks passed."
  -
    type: "status"
    at: "2026-12-16T13:40:04.651Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: Clear, Balanced and Warm live audio profiles, settings navigation and stock audio comparisons."
doc_version: 3
doc_updated_at: "2026-12-16T13:40:04.652Z"
doc_updated_by: "CODER"
description: "Retire Classic, preserve a reference, and tune two smoother Enhanced profiles with live audition in the settings menu."
sections:
  Summary: "Replace Classic with three Enhanced listening profiles."
  Scope: "Audio mix, options selection, tests and local ignored audition renders from installed assets. No release."
  Plan: "Keep Enhanced as Clear, make Balanced the default, add Warm and crossfade without interrupting audio. Check representative music, voices and settings."
  Verify Steps: "Run cargo test --offline -p openburseg --features graphical and git diff --check. Compare local renders for levels and clipping."
  Verification: |-
    Pending.

    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-16T13:40:01.754Z — VERIFY — ok

    By: CODER

    Note: 723 tests passed. Visual checks, reference render identity, relative levels, clipping checks and diff checks passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:40:01.475Z, excerpt_hash=sha256:32c7293ebd633dc6bc0b7d5333f2c296fe29817865dc3466f2e97194835b3834

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161336-R6WY4M/blueprint/resolved-snapshot.json
    - old_digest: 8ac9c3574fdbe4231bc8a3d5f10a8de49c969083ae4254c2658f5b80d834a48b
    - current_digest: 8ac9c3574fdbe4231bc8a3d5f10a8de49c969083ae4254c2658f5b80d834a48b
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612161336-R6WY4M

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612161336-R6WY4M
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the implementation commit."
  Findings: |-
    Command: cargo test --offline -p openburseg --features graphical
    Result: pass
    Evidence: 723 passed, 100 ignored. Profile navigation, crossfades, bass retention and percussion response verified.
    Scope: shared synth and settings.
    Command: git diff --check
    Result: pass
    Evidence: clean.
    Scope: feature diff.
    Command: target/audio-audition
    Result: pass
    Evidence: title, game sequences 7, 1, 0, 67. Clear matched the previous Enhanced float streams byte for byte. No clipping in any of the 15 renders. Game sequence 7, seconds 14 to 22, RMS spread 0.85 dB. Compared menu images for all profiles. Listening WAVs have matched RMS per excerpt and are kept outside version control.
    Scope: local assets and live controls. Final profile preference awaits listening.
id_source: "generated"
---
## Summary

Replace Classic with three Enhanced listening profiles.

## Scope

Audio mix, options selection, tests and local ignored audition renders from installed assets. No release.

## Plan

Keep Enhanced as Clear, make Balanced the default, add Warm and crossfade without interrupting audio. Check representative music, voices and settings.

## Verify Steps

Run cargo test --offline -p openburseg --features graphical and git diff --check. Compare local renders for levels and clipping.

## Verification

Pending.

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-16T13:40:01.754Z — VERIFY — ok

By: CODER

Note: 723 tests passed. Visual checks, reference render identity, relative levels, clipping checks and diff checks passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-16T13:40:01.475Z, excerpt_hash=sha256:32c7293ebd633dc6bc0b7d5333f2c296fe29817865dc3466f2e97194835b3834

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612161336-R6WY4M/blueprint/resolved-snapshot.json
- old_digest: 8ac9c3574fdbe4231bc8a3d5f10a8de49c969083ae4254c2658f5b80d834a48b
- current_digest: 8ac9c3574fdbe4231bc8a3d5f10a8de49c969083ae4254c2658f5b80d834a48b
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612161336-R6WY4M

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612161336-R6WY4M
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the implementation commit.

## Findings

Command: cargo test --offline -p openburseg --features graphical
Result: pass
Evidence: 723 passed, 100 ignored. Profile navigation, crossfades, bass retention and percussion response verified.
Scope: shared synth and settings.
Command: git diff --check
Result: pass
Evidence: clean.
Scope: feature diff.
Command: target/audio-audition
Result: pass
Evidence: title, game sequences 7, 1, 0, 67. Clear matched the previous Enhanced float streams byte for byte. No clipping in any of the 15 renders. Game sequence 7, seconds 14 to 22, RMS spread 0.85 dB. Compared menu images for all profiles. Listening WAVs have matched RMS per excerpt and are kept outside version control.
Scope: local assets and live controls. Final profile preference awaits listening.
