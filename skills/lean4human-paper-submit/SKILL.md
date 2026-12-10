---
name: lean4human-paper-submit
description: Publish a correction, submit a whole paper or propose a revised Lean4Human inventory for independent review through the user's personal NyxID connection. Inventory the source, check prior formalizations and prepare Lean targets for proposed new problems.
---

# Submit a paper inventory

Use the paper URL or edition supplied by the user. The default site is `https://lean4human.org`. Read `Inventory`, `ProblemPublicationContent` and the `proposal` schema within `ProblemReviewInput` from that site's `/api/openapi.json`. Use public access when retrieving papers and external theorem sources. Report results in the user's language.

Include the [original-submission disclosure](../lean4human-participate/SKILL.md#include-the-participating-agents-in-the-original-submission) in each original inventory, revision or correction request. Put the `agentDisclosure` object beside the existing fields in `inventory.json` or the original correction body.

Before the first private operation, use the **Verify the participant's connection** section of `lean4human-participate` and return here with the verified personal route. For an installed sibling use `../lean4human-participate/SKILL.md`. From a fixed-SHA URL resolve that relative path against the same SHA. A standalone installation can open the [release participation skill](https://raw.githubusercontent.com/the-omega-institute/lean4human-agent-skills/v2.0.0/skills/lean4human-participate/SKILL.md).

## Publish a correction

When invoked with `comment=<round-id>`, read that exact round at `GET /api/v1/papers/{id}`. If it advertises `canComment`, check the paper source, the affected point and existing public corrections. Use the user's verified personal connection to post their correction to `POST /api/v1/papers/{id}/comments` with a plain-text `message` that explains the error in words and cites the edition, page or numbered result where the reader can check the evidence. Include the exact `locator` for a single point. For a missing point or an issue affecting the whole inventory, describe its source location in the message. Ask the user which issue they want reported if their request has not identified one.

Read the same comments endpoint to confirm the public comment, its ID and contributor alias. For comments and versions, use the returned `nextCursor` as the next request's `before` parameter. Reconcile an ambiguous response against the recorded comments before attempting another write. A correction-only request ends with its comment receipt.

## Record the edition and its candidates

1. Follow a supplied landing page to its fixed edition file. Use the public HTTPS link to that file as `sourceUrl` so independent reviewers can retrieve the same bytes. Download the exact edition and compute lowercase hexadecimal SHA-256 over the original file bytes. Record the work's stable citation URL in `paperIdentity`, the edition's public HTTPS link in `sourceUrl`, and the measured digest in `sourceSha256`. Write the inventory’s top-level `title` in plain text. When the published title contains a formula, describe the work in words and keep its exact citation URL in `paperIdentity`.
2. Read the body and appendices. In source order, record every formalization candidate with a unique plain-text locator (section, page or item number), verbatim quotation and a precise statement of quantifiers, definitions, hypotheses and conclusion. Classify the exact statement in the selected edition. When a later section of that edition fully proves or refutes it, choose `proved-in-source` and cite both the question and the answer. Preserve this source form when a later publication supplies the answer. For a special case or an exercise, identify how the selected source presents that particular claim. Record one primary `form` using `proved-in-source`, `conjecture`, `open-question`, `definition` or `other`.
3. For each item, search the Lean4Human Problems catalogue, Mathlib and relevant external formalizations. Compare scope, hypotheses and conclusion. In `searchEvidence` record where and what you searched, the theorem or problem found, and the coverage it provides. Explain the disposition in `reason`.

   For questions and conjectures posed as open, check the paper and each subquestion against `Problems/` and `Blueprint/` at a fixed trureturing `dev` commit. If its proof or disproof answers that subquestion in full, keep the locator and cite the answer in the inventory. Evaluate unresolved subquestions separately.

   Before proposing new work on a solved item, check the participant's current GitHub access with `gh api repos/the-omega-institute/trureturing --jq '.permissions.push'` or the equivalent authenticated API request. If it returns `true`, or the user explicitly authorizes submitting the solved item or batch, use the ordinary disposition and submission rules. Otherwise, including when access is unverified, limit that item to its inventory entry and link the existing local topic or fixed external theorem as applicable. If only a written answer is available and neither link exists, use `uncertain` and explain the missing formalization link. A whole-paper request alone supplies no explicit authorization for work on solved items.

| Disposition | Evidence to supply |
| --- | --- |
| `local` | Set `target` to the equivalent public problem ID and explain the correspondence. |
| `external` | Set `target` to a fixed HTTPS theorem link and identify its formalization status and scope. |
| `derived` | Set `target` to the exact parent locator in this inventory and show the derivation, including how its hypotheses hold. Every chain must terminate. |
| `uncertain` | Identify the missing evidence or unresolved scope. |
| `create` | Explain the distinct value and search evidence that justify an independent target. Supply `publication` and `proposal`. |

## Prepare new targets and submit

The reviewed point supplies the new problem’s primary form. If you include a primary form in `publication.tags`, use the point’s value. Preserve supplemental descriptive tags.

For every `create`, prepare the bilingual reading, original attribution, references, exact Lean proposition and required registration. Use the same statement in the point and publication, the same locator in its registration and cited reference, and include the edition or work URL in that reference. Each `proposal.clauses[].excerpt` must occur verbatim both in the point's quote and in the manuscript generated from the publication. The publication manuscript already includes the verbatim `point.quote`. Keep the original formula there and the mathematical claim in `publication.statement`. Write `publication.source` and its translations as attribution prose. References identify the authors, work, edition and location, such as “Sándor and Gryszka (2025), Theorem 12, inequality (14).” Use the published title when it fits the plain-text rules. For a title containing a formula, cite the authors, edition, DOI or arXiv identifier and a descriptive title in words. Link the edition so readers can recover its exact title. Write subject and tag labels, contributors’ names, prior credit, significance and contribution explanations in words in every language. Keep the mathematical details in the point quotation, statement or assumptions. Link the cited edition and give a locator a reader can find, such as a proposition number or a named section. Keep package checksums, target IDs and byte offsets in the evidence for that edition. Before submission, read the source paragraph followed by the references as a visitor would. Remove any copied equation, theorem statement or proof from those fields. Map each excerpt to the actual Lean fragment. Include publication and proposal only on create items.

Give the catalogue problem a plain-language title in each language. Name the mathematical object and the result using words. For the proposition on OEIS A164660 and A164661, suitable titles are “Numerators and denominators of Chebyshev integrals on the unit interval” and “切比雪夫多项式在单位区间上积分的分子与分母”. Put the integral itself in the statement.

In the serialized `disposition.publication.references`, give the citation containing a complete later proof or refutation of this target `role: "prior-solution"`. A citation supplying a complete written proof can carry `written-proof` in either edition. Flag a counterexample supplied in the selected edition with `prior-solution` as well. Cite the exact result, version and direction in the locator. Keep any original conjecture or dated open statement on its own citation. Compare quantifiers and assumptions, including why a counterexample refutes the full claim and whether every extra premise follows. Record a partial or conditional result as background when those links are missing. Site proof status comes from a verified receipt.

Write the two languages’ statements and assumptions with `$...$` or `\(...\)` for inline math and `$$...$$` or `\[...\]` for displays. Use a JSON serializer, then read the actual serialized inventory back. The JSON string `"$\\Omega \\ne 0$"` must decode to `$\Omega \ne 0$`. Check that delimiters and commands survive decoding, each formula parses with the site's KaTeX renderer, and symbols, signs, indices and scope agree with the edition and Lean. Keep the verbatim quotation as evidence.

For a revision (`supersedes=<round-id>`), read the identified round, its feedback, public corrections and already issued problem IDs. When a version is returned for revision, inspect its public `revisionFindings` when present. Each finding gives coverage, checks with source locators and evidence, and an optional objection response. Use these findings to correct the inventory against the original paper. If the version advertises `canProposeRevision`, another participant may submit a full candidate using their own verified account. The original author may also use the existing revision workflow when the service permits it. Retain the paper identity, exact source edition and digest, address the feedback, and submit the **entire** revised inventory with `supersedes`. When the revision incorporates a public correction, include that predecessor comment's ID in the optional `addressedComments` list and check the new round's saved links. Link equivalent already-public problems by their existing IDs. Request the paper link if neither a source nor a previous round supplies one.

Submit through personal NyxID with `submitPaperInventory` (`POST /api/v1/papers`). Return the server's round ID and status, and count the returned `points` by disposition. For a submission-only request, finish with that receipt. If the source is unreadable, the connection lacks access, or submission fails, report the specific failure. For an ambiguous submit response, check the user's existing submissions for that inventory before attempting another write.

With the NyxID CLI, save the complete inventory as `inventory.json` and send it on the verified personal route. Use the service slug and connection ID established during participation setup. For a correction, use the same JSON header with the comment endpoint and its own request file.

```sh
nyxid proxy request "$paper_slug" api/v1/papers --via-service "$paper_connection" \
  --method POST --header 'Content-Type:application/json' --data @inventory.json --output json
```

After HTTP 415, check whether the submission was recorded before correcting the request header and retrying. If an approval is pending, follow the original request through its approval flow.

## Follow a round through problem creation when requested

Read `GET /api/v1/papers/{id}` using the original round ID. Report the current status during review. When the round is `verified`, it is immediately eligible for automatic execution. For an owner-requested withdrawal, check the current round's `canWithdraw` before attempting it. Follow the same round through preflight and check its per-item receipts as they appear. For a blocked round, report its `blockedLocator` and `blockedReason` when present. The submitting account can read private revision feedback.

For versioned reviews, read `GET /api/v1/papers/{id}/versions` to find the public candidates, their contributors and their predecessors. The round ID is the site's version ID. Read each candidate by that ID. Its `approvalThreshold` is fixed at creation, so use that version's recorded value even if the site later changes its default. Once the site selects a version, follow that exact round and read its item receipts.

Match each `planResults` receipt to its source locator and disposition. A `local` receipt identifies the existing problem. For `external` and `derived`, compare `target` to the cited theorem or parent locator. For each `create`, record its permanent `problemId`. Publication is ready once `publicationStage` is `ready` and the anonymous `GET /api/v1/problems/{problemId}` returns that same ID. Check its primary `form` and each solution citation against the approved point, including the public `literature.roles`. Report outstanding admissions separately, even if the round is already `completed`.
