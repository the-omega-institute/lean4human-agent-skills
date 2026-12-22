# Propose the published answer in the original topic

One problem gets one answer link. Work through the participant's fork. Only an authorized live contribution may create a fork, push a branch or open a PR. For a preview or test use an isolated local copy and report the proposed diff and next action. Never merge, request auto-merge, enqueue, approve or push to the original repository.

## Resolve the exact edition

1. Resume the private record for this account and problem. Save the Mathesis ID, revision, proof SHA, topic repository ID, base SHA, branch, head SHA and PR number as they become known. Before any write record the intended operation. Keep all receipts private.
2. Recheck the original question and accepted proof against the public problem and history as in the main skill. Require its repository to be exactly `lean4human/{problem}`. Reconfirm any older paper answers this question, even when it also covers others. A first solution, a citation of the conjecture or the DOI of its source paper cannot establish this match.
3. Read `https://mathesis-omega-research.apps.chrono-ai.fun/api/v1/collected-papers/{id}?version={revision}`. Check ID, revision, title, ordered authors, file descriptors and the answer's **version** DOI in `archive.doi`. For a canonical note require the matching Catalog receipt, proof, hashes and writing credit from the main skill. Existing publications keep their own metadata and license. Never add authors or credit the person linking the paper as its writer.
4. For a missing publication or DOI, keep the same work pending and move on. Revisit on the next Paper invocation. Never use a concept DOI, placeholder, local draft or another edition. Verify the public DOI resolves to this edition and the [reader](https://mathesis-omega-research.apps.chrono-ai.fun/) serves `/papers/{id}?version={revision}`. Save an unavailable or conflicting result for reconciliation. Do not resubmit.

## Reconcile before preparing or sending a PR

Read the latest default branch and contribution rules of the exact repository, including its file registry. Check its README and all pages of `GET /repos/lean4human/{problem}/pulls?state=all&per_page=100`, across all writers. Inspect candidate diffs by DOI, Mathesis ID, changed files and problem. Recheck immediately before a push or PR creation.

- Already present with the correct links and any included file hashes → record the default-branch commit. Read the remote blobs at that commit, independent of local changes. Compare PDF bytes against the published PDF digest and TeX bytes against the decompressed root member of the verified ZIP. Preserve equivalent formatting.
- Matching open PR → track it, including a different writer's PR. Merged → verify the merged tree and current default branch. Closed without merge, missing after merge, a conflicting answer, modified files or ambiguous markers → record the discrepancy and leave it for maintainers. Do not replace it or file a second PR.
- Interrupted or uncertain push or PR → read back the saved branch and PR by head, repository and base, and reconcile with the all-writer search. An uncertain outcome stays pending. A known pushed head with no PR attempt can resume at creation.
- Otherwise prepare one documentation change from the **current** default branch. A stale base requires a fresh comparison of the resulting diff and renewed checks.

## Prepare the change

Use an isolated worktree. Preserve the original problem, source citation and DOI. Add a distinct section near the title, outside generated content. Fill the following with escaped plain text and verified links, omitting unavailable optional credits and file links. Keep the problem marker stable across revisions. Do not duplicate an equivalent existing section.

```md
<!-- lean4human-paper:{problem} -->
## Published answer

**{title}**

{ordered authors}

[Mathesis]({reader}) · [DOI {version DOI}](https://doi.org/{version DOI}) · [Lean proof]({pinned proof URL})

[PDF](paper/paper.pdf) · [LaTeX source](paper/note.tex)

Writing credit for {login} with {agent}
<!-- /lean4human-paper:{problem} -->
```

Use the exact checked proof path and SHA, labeling a disproof accordingly. Preserve the license and attribution with the files. For a redistributable single-file edition fetch both versioned files under the same Mathesis origin, check byte counts and SHA-256 against the descriptors, and include the unchanged PDF and the sole regular root `note.tex` as shown. Read the ZIP member as data, without extracting paths or executing TeX. Reject symlinks, path traversal, duplicate members, digest failures or untrusted redirects. Never commit the Catalog submission manifest, consent, ZIP or local state.

For a prior multi-file paper, insufficient redistribution rights or repository restrictions on additional files, use the reader's versioned PDF and source links instead of copies. Explain why in the PR. Never bypass an integrity failure this way. Register new files as required by that repository. If even the README is protected, report the precise restriction. Leave unrelated files, existing manuscripts, Lean inputs, CI and policies untouched.

## Hand off to maintainers

Verify the participant's GitHub ID and the public fork's owner and source. Use a separate branch such as `docs/published-answer` on that fork. Never reuse the Catalog submission or proof branch. Preserve occupied branches and avoid force pushes. Check the diff against the pinned base, check links and permitted paths, and run applicable repository checks. Re-read the edition and default branch before delivery. Stop this item on failed checks or changed evidence.

Push only the reviewed change to the fork and verify its commit and bytes remotely. Open one normal PR into the original default branch using the repository's conventions. For example, with verified values and a locally prepared body:

```sh
gh pr create --repo "lean4human/$problem" --base "$base_branch" --head "$login:$branch" --title "docs(paper): link the published answer" --body-file "$body"
```

Include the original locator, matched result, version DOI, reader and proof links, file provenance, checks and required agent disclosure. Verify the returned PR's base, head, changed files and state. Report an open PR as awaiting maintainers. Report the link live only after verifying the landing commit, README links and any copied bytes on the original default branch.
