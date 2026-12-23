---
id: "202612230457-V753D3"
title: "Add a Docker Compose deployment for the web build"
result_summary: "verified-202612230457-V753D3"
status: "DONE"
priority: "med"
owner: "CODER"
revision: 17
origin:
  system: "manual"
depends_on: []
tags:
  - "code"
verify:
  - "FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config"
  - "Run an isolated Compose stack with an empty asset volume, add a non-empty fixture, then verify that Nginx serves the WASM with application/wasm and returns 404 for assets.pack."
  - "git diff --check"
plan_approval:
  state: "approved"
  updated_at: "2026-12-23T05:00:30.550Z"
  updated_by: "ORCHESTRATOR"
  note: null
verification:
  state: "ok"
  updated_at: "2026-12-23T05:02:10.924Z"
  updated_by: "CODER"
  note: "verified-202612230457-V753D3"
  attempts: 0
quality_review:
  state: "pass"
  updated_at: "2026-12-23T05:01:55.690Z"
  updated_by: "EVALUATOR"
  note: "The Docker Compose web deployment passed its local acceptance checks."
  evaluated_sha: "89abbf9af510ee14aff2a35c9e32300b108ad8d3"
  blueprint_digest: "6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f"
  evidence_refs:
    - ".agentplane/tasks/202612230457-V753D3/README.md"
    - ".agentplane/tasks/202612230457-V753D3/quality/20261223-050155690-recovery-context/quality-report.json"
    - ".agentplane/tasks/202612230457-V753D3/quality/20261223-050155690-recovery-context/evaluator-prompt.md"
    - ".agentplane/tasks/202612230457-V753D3/quality/20261223-050155690-recovery-context/evaluator-opinion.md"
    - ".agentplane/tasks/202612230457-V753D3/blueprint/resolved-snapshot.json"
    - "Compose config, end-to-end Docker test, CLI reserve defaults, git show --check, AgentPlane doctor, and policy routing checks."
  findings:
    - "The pack gates the isolated build. Nginx reads only the generated distribution and returns 404 for the pack."
commit:
  hash: "2a59a70067a8e763ad3a34b179c7127008d17f29"
  message: "🧩 V753D3 task: persist verification evidence"
comments:
  -
    author: "CODER"
    body: "Start: continue direct-mode task in current checkout."
  -
    author: "CODER"
    body: "Verified: verified-202612230457-V753D3. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
events:
  -
    type: "status"
    at: "2026-12-23T04:57:37.649Z"
    author: "CODER"
    from: "TODO"
    to: "DOING"
    note: "Start: continue direct-mode task in current checkout."
  -
    type: "verify"
    at: "2026-12-23T05:01:28.802Z"
    author: "CODER"
    state: "ok"
    note: "Compose config and isolated Docker lifecycle passed, including the empty assets gate, offline WASM build, Nginx MIME type, and pack exclusion. Existing local and CI reserve defaults also passed."
  -
    type: "verify"
    at: "2026-12-23T05:02:00.254Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612230457-V753D3"
  -
    type: "verify"
    at: "2026-12-23T05:02:10.924Z"
    author: "CODER"
    state: "ok"
    note: "verified-202612230457-V753D3"
  -
    type: "status"
    at: "2026-12-23T05:02:11.054Z"
    author: "CODER"
    from: "DOING"
    to: "DONE"
    note: "Verified: verified-202612230457-V753D3. Guided shortcut recorded verification and is closing the direct task with traceable commit metadata."
doc_version: 3
doc_updated_at: "2026-12-23T05:02:11.055Z"
doc_updated_by: "CODER"
description: "Build the data-free WASM distribution after a read-only named volume contains assets.pack, then serve the result behind Traefik."
sections:
  Summary: "Build and serve a data-free OpenBurseg WebAssembly distribution with Docker Compose."
  Scope: "Add docker-compose.web.yml and its builder Dockerfile. Gate the offline application build on a non-empty assets.pack in a read-only named volume, then serve the generated distribution using Nginx and Traefik. Add a disk-reserve option to tools/build_web.py for the disposable Docker builder and preserve existing defaults for local and CI builds. Verification uses an isolated Docker stack and approved image and dependency downloads."
  Plan: |-
    1. Add the toolchain image and one-shot, volume-gated build service.
    2. Publish the data-free distribution to a shared output volume and serve it through Nginx with Traefik routing.
    3. Set a smaller reserve for the disposable Docker builder using a build_web.py option that preserves existing defaults.
    4. Check Compose configuration and exercise the wait, successful build, and asset exclusion in Docker.
  Verify Steps: |-
    1. Run FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config and inspect the resolved router, network, and volume mounts.
    2. Bring up an isolated stack with an empty asset volume. Check that the builder is waiting and Nginx is stopped. Add a non-empty fixture, then verify successful build, HTTP 200 for the index and WASM, application/wasm MIME type, and HTTP 404 for assets.pack. Remove the disposable test resources.
    3. Run git diff --check and inspect the final git status.
  Verification: |-
    <!-- BEGIN VERIFICATION RESULTS -->
    ### 2026-12-23T05:01:28.802Z — VERIFY — ok

    By: CODER

    Note: Compose config and isolated Docker lifecycle passed, including the empty assets gate, offline WASM build, Nginx MIME type, and pack exclusion. Existing local and CI reserve defaults also passed.
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:01:28.516Z, excerpt_hash=sha256:211aca3dceeba33273d5be1e2f462d72486011a976f321d98adf0ad596ea2483

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230457-V753D3/blueprint/resolved-snapshot.json
    - old_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
    - current_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230457-V753D3

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task verify-show 202612230457-V753D3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: false
    - repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
    - risks: none

    ### 2026-12-23T05:02:00.254Z — VERIFY — ok

    By: CODER

    Note: verified-202612230457-V753D3
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:01:28.851Z, excerpt_hash=sha256:211aca3dceeba33273d5be1e2f462d72486011a976f321d98adf0ad596ea2483

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230457-V753D3/blueprint/resolved-snapshot.json
    - old_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
    - current_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230457-V753D3

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230457-V753D3 --result verified-202612230457-V753D3 --commit 89abbf9af510ee14aff2a35c9e32300b108ad8d3
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    ### 2026-12-23T05:02:10.924Z — VERIFY — ok

    By: CODER

    Note: verified-202612230457-V753D3
    Attempts: 0

    VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:02:00.306Z, excerpt_hash=sha256:211aca3dceeba33273d5be1e2f462d72486011a976f321d98adf0ad596ea2483

    Details:

    BlueprintSnapshotRef:
    - state: current
    - path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230457-V753D3/blueprint/resolved-snapshot.json
    - old_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
    - current_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
    - route_changed: no
    - safe_command: agentplane blueprint snapshot 202612230457-V753D3

    DecisionContextRef:
    - operator_action: run_exact_argv
    - can_execute_now: true
    - safe_command: agentplane task complete 202612230457-V753D3 --result verified-202612230457-V753D3 --commit 2a59a70067a8e763ad3a34b179c7127008d17f29
    - diagnostic_command: none
    - source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
    - freshness: route=computed_local remote=remote_skipped
    - repeat_allowed: true
    - repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
    - risks: none

    <!-- END VERIFICATION RESULTS -->
  Rollback Plan: "Revert the Compose configuration and builder Dockerfile. Stop the Compose project if deployed and preserve the user-supplied asset volume."
  Findings: |-
    Command: FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config. Result: pass. Evidence: Host rule, websecure, letsencrypt, external Dokploy network, read-only mount, and successful-build dependency resolved. Scope: production Compose configuration.

    Commands: docker compose -p openburseg-web-check-v753d3 -f docker-compose.web.yml -f - build web-build; docker compose -p openburseg-web-check-v753d3 -f docker-compose.web.yml -f - up -d --no-build. Result: pass. Evidence: the stdin override isolated the network; an empty volume kept the builder waiting and Nginx stopped; a non-empty fixture enabled the offline release build; HTTP checks returned 200 for the index and WASM, application/wasm for WASM, and 404 for assets.pack. Docker inspect confirmed mount access. Scope: complete local Docker lifecycle. Test resources were removed. Public DNS and certificate issuance were outside the local verification.

    Command: python3 tools/build_web.py --help with local and GitHub-hosted environments. Result: pass. Evidence: defaults are 20480 MiB locally and 2048 MiB on hosted CI; a negative override exits with status 2. Scope: disk reserve CLI.

    Command: git diff --check. Result: pass. Evidence: no whitespace errors. Scope: task diff.
extensions:
  implementation_commit:
    hash: "89abbf9af510ee14aff2a35c9e32300b108ad8d3"
    message: "✨ V753D3 code: add Docker Compose deployment for web"
id_source: "generated"
---
## Summary

Build and serve a data-free OpenBurseg WebAssembly distribution with Docker Compose.

## Scope

Add docker-compose.web.yml and its builder Dockerfile. Gate the offline application build on a non-empty assets.pack in a read-only named volume, then serve the generated distribution using Nginx and Traefik. Add a disk-reserve option to tools/build_web.py for the disposable Docker builder and preserve existing defaults for local and CI builds. Verification uses an isolated Docker stack and approved image and dependency downloads.

## Plan

1. Add the toolchain image and one-shot, volume-gated build service.
2. Publish the data-free distribution to a shared output volume and serve it through Nginx with Traefik routing.
3. Set a smaller reserve for the disposable Docker builder using a build_web.py option that preserves existing defaults.
4. Check Compose configuration and exercise the wait, successful build, and asset exclusion in Docker.

## Verify Steps

1. Run FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config and inspect the resolved router, network, and volume mounts.
2. Bring up an isolated stack with an empty asset volume. Check that the builder is waiting and Nginx is stopped. Add a non-empty fixture, then verify successful build, HTTP 200 for the index and WASM, application/wasm MIME type, and HTTP 404 for assets.pack. Remove the disposable test resources.
3. Run git diff --check and inspect the final git status.

## Verification

<!-- BEGIN VERIFICATION RESULTS -->
### 2026-12-23T05:01:28.802Z — VERIFY — ok

By: CODER

Note: Compose config and isolated Docker lifecycle passed, including the empty assets gate, offline WASM build, Nginx MIME type, and pack exclusion. Existing local and CI reserve defaults also passed.
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:01:28.516Z, excerpt_hash=sha256:211aca3dceeba33273d5be1e2f462d72486011a976f321d98adf0ad596ea2483

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230457-V753D3/blueprint/resolved-snapshot.json
- old_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
- current_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230457-V753D3

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task verify-show 202612230457-V753D3
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: false
- repeat_stop_condition: do not repeat task verify-show; complete the approved semantic work and verification before recomputing the route
- risks: none

### 2026-12-23T05:02:00.254Z — VERIFY — ok

By: CODER

Note: verified-202612230457-V753D3
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:01:28.851Z, excerpt_hash=sha256:211aca3dceeba33273d5be1e2f462d72486011a976f321d98adf0ad596ea2483

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230457-V753D3/blueprint/resolved-snapshot.json
- old_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
- current_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230457-V753D3

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230457-V753D3 --result verified-202612230457-V753D3 --commit 89abbf9af510ee14aff2a35c9e32300b108ad8d3
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

### 2026-12-23T05:02:10.924Z — VERIFY — ok

By: CODER

Note: verified-202612230457-V753D3
Attempts: 0

VerifyStepsRef: doc_version=3, doc_updated_at=2026-12-23T05:02:00.306Z, excerpt_hash=sha256:211aca3dceeba33273d5be1e2f462d72486011a976f321d98adf0ad596ea2483

Details:

BlueprintSnapshotRef:
- state: current
- path: /Users/odubinkin/Projects/dune2-genesis-port/openburseg/.agentplane/tasks/202612230457-V753D3/blueprint/resolved-snapshot.json
- old_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
- current_digest: 6ec8e8fae0cca69f97724e8eb27757ee6c0a16a39bfd9af50c6a9bed301d579f
- route_changed: no
- safe_command: agentplane blueprint snapshot 202612230457-V753D3

DecisionContextRef:
- operator_action: run_exact_argv
- can_execute_now: true
- safe_command: agentplane task complete 202612230457-V753D3 --result verified-202612230457-V753D3 --commit 2a59a70067a8e763ad3a34b179c7127008d17f29
- diagnostic_command: none
- source_of_truth: route=task_next_action diagnostic=task_next_action remote=not_checked
- freshness: route=computed_local remote=remote_skipped
- repeat_allowed: true
- repeat_stop_condition: after any non-zero exit or completed mutation, recompute task next-action before a second step
- risks: none

<!-- END VERIFICATION RESULTS -->

## Rollback Plan

Revert the Compose configuration and builder Dockerfile. Stop the Compose project if deployed and preserve the user-supplied asset volume.

## Findings

Command: FRONTEND_TRAEFIK_DOMAIN=openburseg.test docker compose -f docker-compose.web.yml config. Result: pass. Evidence: Host rule, websecure, letsencrypt, external Dokploy network, read-only mount, and successful-build dependency resolved. Scope: production Compose configuration.

Commands: docker compose -p openburseg-web-check-v753d3 -f docker-compose.web.yml -f - build web-build; docker compose -p openburseg-web-check-v753d3 -f docker-compose.web.yml -f - up -d --no-build. Result: pass. Evidence: the stdin override isolated the network; an empty volume kept the builder waiting and Nginx stopped; a non-empty fixture enabled the offline release build; HTTP checks returned 200 for the index and WASM, application/wasm for WASM, and 404 for assets.pack. Docker inspect confirmed mount access. Scope: complete local Docker lifecycle. Test resources were removed. Public DNS and certificate issuance were outside the local verification.

Command: python3 tools/build_web.py --help with local and GitHub-hosted environments. Result: pass. Evidence: defaults are 20480 MiB locally and 2048 MiB on hosted CI; a negative override exits with status 2. Scope: disk reserve CLI.

Command: git diff --check. Result: pass. Evidence: no whitespace errors. Scope: task diff.
