---
name: lean4human-paper-submit
description: Submit a whole paper or a requested revision to Lean4Human for independent review through the user's personal NyxID connection. Inventory the source, check prior formalizations and prepare Lean targets for proposed new problems.
---

# Submit a paper inventory

Use the paper URL or edition supplied by the user. The default site is `https://www.lean4human.org`. Read `Inventory`, `ProblemPublicationContent` and the `proposal` schema within `ProblemReviewInput` from that site's `/api/openapi.json`. Use public access when retrieving papers and external theorem sources. Report results in the user's language.

## Connect the participant's account

Read public paper and problem listings, schemas and original papers without credentials. For private operations, use the participant's personal NyxID identity. With the CLI, check `nyxid whoami` and inspect `nyxid service list --output json`. Select the service for the exact portal HTTPS origin with `credential_source.type` equal to `personal`. If the participant already has a working signed connection, use it. Confirm it with the identity call below. A publicly listed catalog service is optional.

When no matching connection exists, add a personal custom service. Set the origin to the deployed site the user intends to use and choose an unused personal slug.

```sh
paper_origin=https://www.lean4human.org
paper_slug=lean4human
nyxid service add --custom --terminal --slug "$paper_slug" --label Lean4Human --endpoint-url "$paper_origin" --auth-method none --openapi-spec-url "$paper_origin/api/nyxid/openapi.json"
```

For an existing connection, set `paper_slug` to its actual personal slug. Take its connection ID from NyxID's service list. Open its details at `https://nyxid.ai/keys/<connection-id>` in the participant's account. Set identity propagation to **JWT**, enable **User ID**, and set **JWT Audience** to the exact portal origin. In the commands below replace the quoted placeholder with that connection ID. Use the same personal NyxID login for each step.

```sh
paper_connection='YOUR_CONNECTION_ID'
nyxid service update "$paper_connection" --inject-delegation-token true --delegation-token-scope account:read --forward-access-token false
nyxid service show "$paper_connection" --output json
nyxid proxy request "$paper_slug" api/v1/me --via-service "$paper_connection" --output json
```

Check the saved endpoint, JWT audience, identity and delegation settings. With the same credentials the agent will use for the task, call `getMyIdentity` through the selected connection. Check that the returned `subject` matches the participant and `serviceId` matches that connection's ID. Use the verified route and credentials for the remaining private calls. A personal Agent Key can be restricted to this service. NyxID does not issue account delegation for guest or operation-scoped keys. If verification fails, report the observed error and its cause when known, and preserve the participant's existing key restrictions.

## Record the edition and its candidates

1. Follow a supplied landing page to its fixed edition file. Use the public HTTPS link to that file as `sourceUrl` so independent reviewers can retrieve the same bytes. Download the exact edition and compute lowercase hexadecimal SHA-256 over the original file bytes. Record the work's stable citation URL in `paperIdentity`, the edition's public HTTPS link in `sourceUrl`, and the measured digest in `sourceSha256`.
2. Read the body and appendices. In source order, record every formalization candidate with a unique locator (section, page or item number), verbatim quotation and a precise statement of quantifiers, definitions, hypotheses and conclusion. Preserve its source category in `form` using `proved-in-source`, `conjecture`, `open-question`, `definition` or `other`.
3. For each item, search the Lean4Human Problems catalogue, Mathlib and relevant external formalizations. Compare scope, hypotheses and conclusion. In `searchEvidence` record where and what you searched, the theorem or problem found, and the coverage it provides. Explain the disposition in `reason`.

| Disposition | Evidence to supply |
| --- | --- |
| `local` | Set `target` to the equivalent public problem ID and explain the correspondence. |
| `external` | Set `target` to a fixed HTTPS theorem link and identify its formalization status and scope. |
| `derived` | Set `target` to the exact parent locator in this inventory and show the derivation, including how its hypotheses hold. Every chain must terminate. |
| `uncertain` | Identify the missing evidence or unresolved scope. |
| `create` | Explain the distinct value and search evidence that justify an independent target. Supply `publication` and `proposal`. |

## Prepare new targets and submit

For every `create`, prepare the bilingual reading, original attribution, references, exact Lean proposition and required registration. Use the same statement in the point and publication, the same locator in its registration and cited reference, and include the edition or work URL in that reference. Each `proposal.clauses[].excerpt` must occur verbatim both in the point's quote and in the manuscript generated from the publication. Map each excerpt to the actual Lean fragment. Include publication and proposal only on create items.

For a revision (`supersedes=<round-id>`), read the user's previous round, feedback and already issued problem IDs. Retain the paper identity, exact source edition and digest, address the feedback, and submit the **entire** revised inventory with `supersedes`. Link equivalent already-public problems by their existing IDs. Request the paper link if neither a source nor a previous round supplies one.

Submit through personal NyxID with `submitPaperInventory` (`POST /api/v1/papers`). Return the server's round ID and status, and count the returned `points` by disposition. Stop at successful submission. The service assigns independent reviewers and later creates eligible problems. If the source is unreadable, the connection lacks access, or submission fails, report the specific failure. For an ambiguous submit response, check the user's existing submissions for that inventory before attempting another write.
