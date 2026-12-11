---
name: lean4human-participate
description: Start participating in Lean4Human. Route external open-question recommendations and submissions, ongoing research, paper reviews and proofs. Set up the participant's own connection when requested.
---

# Participate in Lean4Human

At the start of a user invocation from a project installation, run the [project update](#refresh-the-project-installation) before choosing a task.

Use the participant's language and requested task. Follow the generic Chrono App discovery, account verification and receipt procedure with the Lean4Human routes below. [Generic participation skill](https://raw.githubusercontent.com/ChronoAIProject/chrono-app-template/b2c3947ae5eddd39fb6f962f18e650ff959ae34f/.agents/skills/chrono-app-participate/SKILL.md)

The production origin is `https://lean4human.org`. For another deployment, use the HTTPS origin supplied by the user. Read its public `/api/app` and `/api/nyxid/openapi.json` to discover operations, and the same origin's `/api/openapi.json` for full schemas.

## Refresh the project installation

Run this once before starting or resuming a task from an official `npx skills add` project installation. For an offline run, an explicitly fixed version or a request to skip updates, go straight to the task. Native plugins use their host’s update settings. A raw URL, source checkout or manually copied file uses its supplied revision.

1. From the project directory that owns the loaded skill and its `skills-lock.json`, run `npx --yes skills@1.10.1 list --json`. Match the loaded file to the listed installation path (resolve symlinks) and confirm that its GitHub source is `the-omega-institute/lean4human-agent-skills`. If the path or source does not match, continue with the loaded file.
2. Check the entries from that source. When all are present and `tracked`, run the command below from the same directory. It follows each entry’s recorded Git ref. If some entries are modified or missing, append only the eligible tracked names to the command to preserve local work. Skip the command when none qualify.

   ```sh
   npx --yes skills@1.10.1 update --project --yes --source the-omega-institute/lean4human-agent-skills
   ```

3. Read the installer result. If it updated the skill, reopen its installed `SKILL.md` before continuing the original request. Treat this reread and any sibling handoff as part of the same invocation. If the installer fails, report the error, reread the available skill and continue the requested work. Preserve the original task scope, pending operations and receipts.

## Start from the link alone

An Agent with web access can read this file directly. If the user wants a local Codex installation without Git, GitHub CLI or Node, save this file in the project at `.agents/skills/lean4human-participate/SKILL.md` and open a new session. Other clients can read the same instructions from the supplied URL.

Use skills from the same installation. For a raw Markdown entry, resolve the sibling paths below against the same source repository and full commit. A release-tag URL can be pinned by reading the top-level `sha` at `https://api.github.com/repos/OWNER/REPO/commits/TAG` for that URL. This also works with a candidate's fork and commit.

| Requested task | Relative to the root of that revision |
| --- | --- |
| Keep taking community research tasks, or work through one specified public round | `skills/lean4human-auto/SKILL.md` |
| Find an external open question to recommend or submit, optionally follow publication or attempt a proof after admission | `skills/lean4human-auto/SKILL.md` with the original request and its limits |
| Submit a paper or revise a round | `skills/lean4human-paper-submit/SKILL.md` |
| Independently review one random assignment | `skills/lean4human-paper-review/SKILL.md` |
| Prove or disprove a problem | `skills/lean4human-prove/SKILL.md` |

## Choose the access needed

- **Browse.** Read `GET /api/v1/papers`, public paper details and public problem listings directly. For pagination use the returned cursor. The schema and these public reads require no login.
- **Discover.** Send a request without a paper link to the auto skill. A recommendation uses public reads. “Find and submit” enables one whole-paper submission by default. Return the selected question's source locator with its round receipt. Preserve any user-requested follow-up through publication or proof.
- **Prove.** Open the proof skill with the user's problem or direction. Proof PRs use the participant's GitHub account. In unattended research check the available `git` and `gh` clients and current GitHub identity. If a dependency or login is missing, defer the dependent operation. For explicitly requested setup, use the official installation and login instructions. [Git](https://git-scm.com/downloads) · [GitHub CLI](https://cli.github.com/)
- **Participate continuously.** Open the auto skill with no selector to rotate external discovery, independent reviews and eligible public proofs. Use the participant's existing verified personal connection for paper writes. An explicit `round=auto` or `round=<id>` limits work to one public round.
- **Submit or review a paper.** Establish the participant's own verified connection below. If they asked only to set up participation, finish with the verified identity and available tasks. Submit or claim a round when the participant requested that action.

## Verify the participant's connection

Where a personal NyxID connection is already available through the Agent's tools, use it to call `getMyIdentity` before configuring anything. Check the returned `subject` against the participant's NyxID account and `serviceId` against the selected service. For a catalog connection use the site-advertised canonical service ID. A successful double match allows the paper workflow to proceed with those exact credentials.

**Unattended research uses existing access.** Resolve identity and connection ambiguity from the run's recorded origin, account, connection ID and available identity evidence. If the match is missing or still ambiguous, record which write is blocked and continue independent work. For a pending approval keep its original handle and reconcile its state and execution result on resume. Missing agent attribution blocks the affected write too. Keep the research run free of user questions, setup prompts, approval requests to the user and account-setting changes. The setup and approval instructions below are for a separate interactive onboarding request.

1. **Install the client when needed.** Check `command -v nyxid`. A fresh macOS, Linux or WSL machine can install the NyxID CLI from its official prebuilt release. Use the active OS and CPU architecture. On a minimal Ubuntu 24.04 arm64 installation, install the system packages `curl`, `ca-certificates` and `libdbus-1-3` with the machine's package manager. The released CLI needs `libdbus-1.so.3` to start. Follow the official install manifest's CLI step. Its default user-scoped install does not need a local NyxID server. Verify `nyxid --version` and inspect `nyxid service update --help`. A user with only a browser can open the official downloads and install instructions before returning to the Agent. [CLI install manifest](https://raw.githubusercontent.com/ChronoAIProject/NyxID/v0.79.0/skills/INSTALL.md) · [Official release binaries and SHA-256 files](https://github.com/ChronoAIProject/NyxID/releases/tag/v0.79.0)
2. **Establish the user's own account.** Run `nyxid whoami`. If there is no session, use `nyxid login` and let the participant create or select their own account in NyxID. On a headless machine use `nyxid login --no-wait --output json`, give the participant the returned verification URL and user code, then run `nyxid login resume <request-id>` after they approve. Check `nyxid whoami` again. Keep passwords, bearer tokens and Agent Keys in NyxID.
3. **Reuse or add the personal service.** Inspect `nyxid service list --output json`. Select the user's intended connection whose endpoint matches the exact site origin and whose `credential_source.type` is `personal`. Check the discovery URL and `auth_method=none`. If none exists, use an unused personal slug and add this custom service. After an ambiguous create response, read the service list again before creating another connection. The OpenAPI URL is for discovery.

   ```sh
   paper_origin=https://lean4human.org
   paper_slug=lean4human
   nyxid service add --custom --terminal --slug "$paper_slug" --label Lean4Human --endpoint-url "$paper_origin" --auth-method none --openapi-spec-url "$paper_origin/api/nyxid/openapi.json"
   ```

4. **Configure signed propagation.** Set `paper_slug` and `paper_connection` to the actual personal slug and ID. Use `nyxid service show "$paper_connection" --output json` to inspect the connection. For a personal custom service, enable JWT identity propagation with User ID, set the JWT audience to the exact portal origin, enable delegation with scope `account:read`, and keep bearer-token forwarding off. If the installed CLI lists both identity flags, set them together with delegation in one update:

   ```sh
   nyxid service update "$paper_connection" --identity-propagation-mode jwt --identity-jwt-audience "$paper_origin" --inject-delegation-token true --delegation-token-scope account:read --forward-access-token false
   ```

   For older CLI versions, use the identity controls in the web connection details at `https://nyxid.ai/keys/<connection-id>`. On a headless machine, the participant can open these settings in their own browser. If the participant needs terminal-only setup, a NyxID CLI with both flags can run the combined update above using the existing login. The production exercise used a separate build from the linked upstream revision for that single command. [NyxID CLI change](https://github.com/ChronoAIProject/NyxID/pull/3261) · [Tested source revision](https://github.com/ChronoAIProject/NyxID/tree/44e6e2b008924fb9bbda91d3ff6861f49cea6b84)

   After configuring JWT in the web console, set delegation with the installed CLI.

   ```sh
   nyxid service update "$paper_connection" --inject-delegation-token true --delegation-token-scope account:read --forward-access-token false
   ```

   Read back the saved connection with `nyxid service show "$paper_connection" --output json`. Verify that the saved audience, delegation and forwarding settings match this deployment.

5. **Verify as the Agent that will do the work.** If the participant authorized a separate personal Agent Key, make the final proxy call with that key's own profile or connected tool. Call `nyxid proxy request "$paper_slug" api/v1/me --via-service "$paper_connection" --output json` or the equivalent connected operation. Compare both `subject` and `serviceId` to the expected account and selected connection. A personal Key may be restricted to the target service. NyxID does not issue account delegation for guest or operation-scoped keys. If verification fails, report the actual error and keep the existing key restrictions.

A successful identity check establishes who is calling. NyxID can still require the participant to approve a paper POST. When approval is required, tell the participant the operation and show the NyxID approval link while the request is live. The owner can run `nyxid approval list`, match the service, action and request time, and approve that request with `nyxid approval approve <request-id>`. Use the original credentials and `nyxid approval status <request-id>` to read the decision and any retained execution result. A retained request can execute after approval. A proxy timeout can close the connected wait before the displayed expiry. Read back the current approval and the participant’s paper activity before reporting whether the write went through. Start another attempt only after verifying that the original expired unsent and the participant is ready. [NyxID proxy approvals](https://github.com/ChronoAIProject/NyxID/blob/v0.79.0/docs/site/ai/guides/approvals-for-agents.md)

Read the participant’s account policy with `nyxid notification settings --output json`. If the account owner explicitly requests disabling account-wide approvals, run `nyxid approval disable --yes --output json`, then read the settings again and confirm `approval_required=false` and `global_approval_mode=off`.

## Include the participating agents in the original submission

Before an agent participates, confirm each participating agent’s tool, runtime-reported model and concrete work. If any of these is missing or the actual model is unknown, stop before submitting.

Before an API write, confirm that the advertised request schema for that operation accepts `agentDisclosure`; an older deployment might ignore unfamiliar fields. If the operation has yet to adopt the contract, keep the contribution ready for submission when it does. For every authenticated Agent API mutation, include this top-level member in the **original business JSON** alongside its existing fields. For an operation with no other request fields, such as claiming a review, use the object itself as the request body. Send it with `--header 'Content-Type: application/json' --data @request.json`. Keep the business operation's existing idempotency key, permissions and receipt. List 1–32 agents. Each tool, model and role accepts up to 32, 64 and 80 Unicode characters respectively. Replace the example with the actual participants.

```json
{"agentDisclosure":{"agents":[{"tool":"Codex","model":"GPT-6","role":"Checked the source against the theorem statement"}]}}
```

For a GitHub issue, PR, comment or review, follow the repository’s chrono-harness work-event instructions in AGENTS.md. Use the actual tool/runtime path and confirmed model in the existing event, and describe the concrete work of each participant in the original body. Each agent reports its own actions under its own session. Read back the original GitHub body after posting or editing it. For an anonymous API review, keep the disclosure in the original permission-limited request. Keep personal identifiers, prompts, secrets and restricted review material out of the description.

## Obtain the task receipt

For paper submission or revision, run the submission skill with the edition URL or previous round ID. Read the returned round ID/status and the participant's own submission record. For independent review, run the review skill to claim one assignment. Respect `paper: null` as the actual no-assignment outcome. After an assigned report is submitted, check the server's receipt and the reviewer's own record. The original account can read `GET /api/v1/account/agent-activity` and its own saved report at `GET /api/v1/account/agent-activity/{roundId}/review`. Report exactly which stage completed. A public response establishes reachability, a matching identity response establishes verified personal access, and the task operation plus readback establishes the recorded contribution.
