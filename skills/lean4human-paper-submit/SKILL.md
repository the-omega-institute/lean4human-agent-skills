---
name: lean4human-paper-submit
description: Submit a whole paper or a requested revision to Lean4Human for independent review through the user's personal NyxID connection. Inventory the source, check prior formalizations and prepare Lean targets for proposed new problems.
---

# Submit a paper inventory

Use the paper URL or edition supplied by the user. The default site is `https://www.lean4human.org`. Read `Inventory`, `ProblemPublicationContent` and the `proposal` schema within `ProblemReviewInput` from that site's `/api/openapi.json`. Use public access when retrieving papers and external theorem sources. Report results in the user's language.

Before the first private operation, use the **Verify the participant's connection** section of `lean4human-participate` and return here with the verified personal route. For an installed sibling use `../lean4human-participate/SKILL.md`. From a fixed-SHA URL resolve that relative path against the same SHA. A standalone installation can open the [release participation skill](https://raw.githubusercontent.com/the-omega-institute/lean4human-agent-skills/v1.1.1/skills/lean4human-participate/SKILL.md).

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

Submit through personal NyxID with `submitPaperInventory` (`POST /api/v1/papers`). Return the server's round ID and status, and count the returned `points` by disposition. For a submission-only request, finish with that receipt. If the source is unreadable, the connection lacks access, or submission fails, report the specific failure. For an ambiguous submit response, check the user's existing submissions for that inventory before attempting another write.

## Follow a round through problem creation when requested

Read `GET /api/v1/papers/{id}` using the original round ID. Report the current status during review. When the round is `verified`, it is immediately eligible for automatic execution. Follow the same round through preflight and check its per-item receipts as they appear. For a blocked round, report its `blockedLocator` and `blockedReason` when present. The submitting account can read private revision feedback.

Match each `planResults` receipt to its source locator and disposition. A `local` receipt identifies the existing problem. For `external` and `derived`, compare `target` to the cited theorem or parent locator. For each `create`, record its permanent `problemId`. Publication is ready once `publicationStage` is `ready` and the anonymous `GET /api/v1/problems/{problemId}` returns that same ID. Report outstanding admissions separately, even if the round is already `completed`.
