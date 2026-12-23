---
id: "202612230507-CM6ZKD"
title: "Create the web assets volume automatically"
result_summary: "Create the web assets volume automatically and document first deployment"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 11
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "Resolve the Compose configuration with the default and overridden asset-volume names."
  - "Run git diff --check and confirm clean final git status."
  - "Run the documented bootstrap against a disposable Compose project without a precreated assets volume. Verify the volume is created, the build waits on an empty volume, and the deployment starts after the pack fixture is copied."
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T05:07:31.080Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T05:09:06.478Z"
  updated_by: "CODER"
  note: "Verified automatic volume creation, the empty-volume gate, the documented upload and startup, HTTP responses, and pack retention after down."
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T05:09:11.333Z"
  updated_by: "EVALUATOR"
  note: "A fresh deployment creates its assets volume and follows the documented workflow."
  evaluated_sha: "88d0477ab1f22f8627b23a0339dd5877e10e843e"
  blueprint_digest: "adf29a0f983fed4186a6e5efb6b8a98e4610dbd280d695a473b410b9901446c6"
  evidence_refs:
    - ".agentplane/tasks/202612230507-CM6ZKD/README.md"
    - ".agentplane/tasks/202612230507-CM6ZKD/quality/20261223-050911333-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230507-CM6ZKD/quality/20261223-050911333-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230507-CM6ZKD/quality/20261223-050911333-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230507-CM6ZKD/blueprint/resolved-snapshot.json"
    - "Resolved Compose config, isolated deployment, HTTP checks, README upload command, git diff --check, AgentPlane doctor, and routing check."
  findings:
    - "The empty volume gates compilation, the documented upload opens the gate, and a regular Compose down preserves the pack."
commit:
  hash: "88d0477ab1f22f8627b23a0339dd5877e10e843e"
  message: "🐛 CM6ZKD code: create the web assets volume on deployment"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: a fresh Docker Compose deployment creates the assets volume, waits for the documented upload, and serves the generated WASM."
events:
  -
    type: "status"
    at: "2026-12-23T05:07:35.738Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-23T05:09:06.478Z"
    author: "CODER"
    state: "ok"
    note: "Verified automatic volume creation, the empty-volume gate, the documented upload and startup, HTTP responses, and pack retention after down."
  -
    type: "status"
    at: "2026-12-23T05:09:18.817Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: a fresh Docker Compose deployment creates the assets volume, waits for the documented upload, and serves the generated WASM."
doc_version: 3
doc_updated_at: "2026-12-23T05:09:18.818Z"
doc_updated_by: "CODER"
description: "Make Docker Compose provision the named volume on first deployment and document how to populate it and start the web stack."
sections:
  Summary: |-
    Create the web assets volume automatically

    Make Docker Compose provision the named volume on first deployment and document how to populate it and start the web stack.
  Scope: "Update docker-compose.web.yml and README.md only. Make Compose create the configured assets volume, retain its existing default name and override, and document initialization, asset upload, deployment, and volume retention."
  Plan: "Remove the external declaration for the assets volume, document first deployment, and check the workflow with an isolated project on the local Docker engine."
  Verify Steps: |-
    1. Resolve the Compose config and check both default and overridden volume names.
    2. Run the README bootstrap against an isolated Compose project with no assets volume. Check automatic creation and the empty-volume gate. Upload a non-empty fixture with the README command, start Nginx, and verify HTTP 200 for WASM and 404 for assets.pack.
    3. Run git diff --check and inspect final git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T05:09:06.478Z — VERIFY — ok

    By: CODER

    Note: Verified automatic volume creation, the empty-volume gate, the documented upload and startup, HTTP responses, and pack retention after down.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:09:06.220Z, excerpt_hash=sha256:3a5d9e19cd651281844a21f9d5ad9d228f84e9e4b4ee6035590d295ee4d235f2

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230507-CM6ZKD/blueprint/resolved-snapshot.json
    - old_digest: adf29a0f983fed4186a6e5efb6b8a98e4610dbd280d695a473b410b9901446c6
    - current_digest: adf29a0f983fed4186a6e5efb6b8a98e4610dbd280d695a473b410b9901446c6
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230507-CM6ZKD

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230507-CM6ZKD
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the two scope files and leave any populated Docker volumes in place."
  Findings: |-
    Command: docker compose -f docker-compose.web.yml config --format json. Result: pass. Evidence: default and overridden asset volume names are managed by Compose. Scope: volume configuration.

    Commands: docker compose -p openburseg-web-check-cm6zkd -f docker-compose.web.yml -f - up --build -d web-build; docker compose -p openburseg-web-check-cm6zkd -f docker-compose.web.yml -f - up -d --no-build. Result: pass. Evidence: first startup created the missing volume and blocked at the asset gate. The README upload command let the build complete, WASM returned HTTP 200 with application/wasm, and assets.pack returned HTTP 404. A regular down preserved the fixture, and test-only cleanup removed the isolated resources. Scope: first deployment and asset retention.

    Commands: git diff --check; node .agentplane/policy/check-routing.mjs; ap doctor. Result: pass. Evidence: no errors. Scope: diff and task routing.
id_source: "generated"
---
## Summary

Create the web assets volume automatically

Make Docker Compose provision the named volume on first deployment and document how to populate it and start the web stack.

## Scope

Update docker-compose.web.yml and README.md only. Make Compose create the configured assets volume, retain its existing default name and override, and document initialization, asset upload, deployment, and volume retention.

## Plan

Remove the external declaration for the assets volume, document first deployment, and check the workflow with an isolated project on the local Docker engine.

## Verify Steps

1. Resolve the Compose config and check both default and overridden volume names.
2. Run the README bootstrap against an isolated Compose project with no assets volume. Check automatic creation and the empty-volume gate. Upload a non-empty fixture with the README command, start Nginx, and verify HTTP 200 for WASM and 404 for assets.pack.
3. Run git diff --check and inspect final git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T05:09:06.478Z — VERIFY — ok

By: CODER

Note: Verified automatic volume creation, the empty-volume gate, the documented upload and startup, HTTP responses, and pack retention after down.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:09:06.220Z, excerpt_hash=sha256:3a5d9e19cd651281844a21f9d5ad9d228f84e9e4b4ee6035590d295ee4d235f2

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230507-CM6ZKD/blueprint/resolved-snapshot.json
- old_digest: adf29a0f983fed4186a6e5efb6b8a98e4610dbd280d695a473b410b9901446c6
- current_digest: adf29a0f983fed4186a6e5efb6b8a98e4610dbd280d695a473b410b9901446c6
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230507-CM6ZKD

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230507-CM6ZKD
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the two scope files and leave any populated Docker volumes in place.

## Findings

Command: docker compose -f docker-compose.web.yml config --format json. Result: pass. Evidence: default and overridden asset volume names are managed by Compose. Scope: volume configuration.

Commands: docker compose -p openburseg-web-check-cm6zkd -f docker-compose.web.yml -f - up --build -d web-build; docker compose -p openburseg-web-check-cm6zkd -f docker-compose.web.yml -f - up -d --no-build. Result: pass. Evidence: first startup created the missing volume and blocked at the asset gate. The README upload command let the build complete, WASM returned HTTP 200 with application/wasm, and assets.pack returned HTTP 404. A regular down preserved the fixture, and test-only cleanup removed the isolated resources. Scope: first deployment and asset retention.

Commands: git diff --check; node .agentplane/policy/check-routing.mjs; ap doctor. Result: pass. Evidence: no errors. Scope: diff and task routing.
