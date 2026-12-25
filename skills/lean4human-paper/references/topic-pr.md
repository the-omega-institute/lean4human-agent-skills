# Link the published answer to the accepted proof

This optional discussion link is separate from the original site's publication and topic writeback. Never post a comment as a publication step. In a preview, test or read-only run, inspect public data and return the proposed message locally. Never post, fork or push in those runs.

## Resolve the exact edition

1. Resume the private record for this account and problem. Preserve the original task, any historical ID and revision, version DOI, repository ID, accepted proof PR number, checked SHA, merge SHA and any previous link or uncertain action.
2. Recheck the question, original locator and accepted solution as in the main skill. Require the exact repository `lean4human/{problem}`. Read `GET /repos/lean4human/{problem}/pulls/{number}` using `acceptedSolution.pullRequestNumber`. Check base repository, merged state, merge commit and the verified proof against the public history. Use the accepted PR even when the writer is someone else. Never select an open, alternate or source-admission PR by title.
3. For a direct publication require [the matching edition and topic result](../../lean4human-paper-archive/SKILL.md#逐篇核对结果). Use the verified topic link, public version DOI and original files. For a personal publication verify the author's own edition. Skip the historical steps below for both. Missing or uncertain results remain pending without resubmission.

### Historical records only

1. Read `https://mathesis-omega-research.apps.chrono-ai.fun/api/v1/collected-papers/{id}?version={revision}`. Check ID, revision, title, ordered authors, file descriptors and the answer's **version** DOI in `archive.doi`. For a canonical note require the matching Catalog receipt, proof, hashes and writing credit from [historical readback](../../lean4human-paper-archive/SKILL.md#历史回查). Existing publications keep their own metadata and license. Never add authors or credit the person linking the paper as its writer.
2. For a missing publication or DOI, keep the same work pending and move on. Revisit on the next Paper invocation. Never use a concept DOI, placeholder, local draft or another edition. Verify the public DOI resolves to this edition and the [reader](https://mathesis-omega-research.apps.chrono-ai.fun/) serves `/papers/{id}?version={revision}`. Save an unavailable or conflicting result for reconciliation. Do not resubmit.
3. Link the paper's existing GitHub repository when available. Look up the exact Mathesis ID in [the public Catalog mapping](https://raw.githubusercontent.com/the-omega-institute/mathesis-catalog/main/repositories.json). Read `paper.json` at a fixed commit in `mathesis-papers/{mapped name}`. Match `work.work`, `work.current_version`, `work.doi` and both `files.{pdf,source}.sha256` against that edition. Verify the linked bytes. The repository name can contain a **concept** identifier. Never derive a DOI from it. If the mapping is pending, use the verified Mathesis and DOI links without waiting. Never link a mismatched repository, create a new one or upload files to the problem repository.

## Reconcile the original topic

Check the default README, PR body and all pages of `GET /repos/lean4human/{problem}/issues/{number}/comments?per_page=100` across all authors. Follow pagination links. Distinguish the question's original citation from the published answer. Verify actual links against the edition, even if the marker is absent. Check previous documentation PRs, including saved operations from an earlier Skill version.

- A matching link already present → return its URL and location. Preserve the original author and wording. Never take writing credit or post again to add an optional link.
- Matching open documentation PR → follow it without another write. For a merged one verify the current default branch. A withdrawn, rejected or conflicting link, a failed lookup or a locked thread leaves the association pending with its reason. Do not circumvent a refusal with a different channel.
- Reconcile an uncertain write from its saved handle and all matching remote records. An empty search alone cannot establish failure. Do not repeat the write while uncertain.
- Otherwise prepare **one** short reply on the accepted proof PR. Document links require no change to the proof or default branch. A required `Lean4Human proof-only merge` check does not authorize a documentation PR. Never open a new PR, change repository settings, merge or enable auto-merge here.

## Post only a permitted public reply

Use the user's explicit authority to comment on this repository and the current participant account. Permission to publish a manuscript alone does not authorize a public reply. With no authority, retain a local preview and the verified links. Keep the completed publication intact. No operator token is needed.

Use the original thread's language. State how the answer resolves the cited question in one sentence. Give the title, exact byline, verified original topic or publication link, version DOI and any verified GitHub edition. Keep historical readers only for their original publications. Preserve any published writing credit separately. Use plain escaped text and verified URLs. Omit mentions, private data and signing material. Follow repository disclosure rules.

```md
**Published answer**

{title} — {ordered authors}

{mathematical result}

[Verified edition]({edition link}) · [DOI {version DOI}](https://doi.org/{version DOI}) · [GitHub]({verified repository at commit})

<!-- lean4human-paper:{problem} -->
```

Immediately before sending, recheck the account, accepted PR, exact edition and duplicate search. Save the account ID, exact body, problem, PR and edition before the write. If no comment ID returns, reconcile the original body and author against every page of the same thread before deciding whether it landed. Post the prepared body once using `gh api --method POST "repos/lean4human/$problem/issues/$number/comments" -F "body=@$body_file"`. Save the returned comment ID and URL. Read the comment back by ID and verify its author, parent issue URL, content and links. On recovery use that same ID when available. Report a verified PR comment as a link in the proof discussion, never as an update to the repository homepage.
