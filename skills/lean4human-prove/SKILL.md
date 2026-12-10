---
name: lean4human-prove
description: Find an eligible Lean4Human topic on GitHub, formalize a written result, prove or disprove an open question, or update a specified accepted solution. Submit the Lean proof PR and follow its verification.
---

# Contribute a Lean solution

Read the requested mode and optional exact-case problem ID, GitHub repository URL or Lean4Human problem link. A specified topic limits the search to that topic. Preserve any supplied target key, baseline SHA and file paths and check them against the topic before editing. Report in the user's language.

| Invocation | Selection |
| --- | --- |
| `mode=auto` (default) | Compare registered written proofs and open questions. Choose a tractable target given the source argument, possible counterexamples and available Lean libraries. |
| `mode=formalize` | Choose a `written-result` and locate its existing written proof in the cited source. |
| `mode=open` | Choose an `open-question`. Locate the original question or conjecture and attempt a proof or its exact negation. |
| `mode=update` | Work on the accepted solution for the specified topic. Verify update eligibility before preparing changes. |

Check the [original-submission disclosure](../lean4human-participate/SKILL.md#include-the-participating-agents-in-the-original-submission) before participating. A standalone install can read the [fixed release participation skill](https://raw.githubusercontent.com/the-omega-institute/lean4human-agent-skills/v2.0.0/skills/lean4human-participate/SKILL.md#include-the-participating-agents-in-the-original-submission).

## Establish eligibility on GitHub

Check `gh auth status` and `git --version`. A supplied ID maps directly to `lean4human/<L4H-…>`. For discovery, use `gh search code TERM path:lean --filename targets.json --owner lean4human --limit 10 --json repository,path` with `ready`, `written-result` or `open-question` for the requested mode. Keep exact `lean/targets.json` matches in non-fork, unarchived `lean4human/L4H-` repositories. If indexing misses new topics, inspect a small batch from `gh repo list lean4human --source --limit 10`.

1. Determine the default branch and pin its head SHA. At that SHA read `lean/targets.json`, verify its repository and branch, and locate the single `ready` target and its kind. Use the key under `targets` as the target ID. Read the registered manuscript at `source.path` in `source.revision` and follow its citation to the original statement, assumptions and attribution.

   For a question or conjecture posed as open in the source, pin the current [trureturing dev commit](https://api.github.com/repos/the-omega-institute/trureturing/commits/dev). Look up the paper and question in `Problems/` and `Blueprint/` at that revision. Follow a matching record to its proof or disproof and compare the hypotheses and conclusion for the exact subquestion. If the result covers only a special case, assess the remaining question separately.

   For a fully answered target, check the participant's current GitHub access with `gh api repos/the-omega-institute/trureturing --jq '.permissions.push'` or the equivalent authenticated API request. A successful response of `true` permits work on the solved target and submission under the usual topic rules. If write access is absent or unverified, proceed only when the user explicitly authorizes submitting the trureturing solution. Apply any authorization already given for this target or batch. A mode, ID or URL alone does not grant it. Without authorization, move on during discovery. For a requested topic, cite the pinned answer and ask whether to submit it.
2. Read the admission release `paper-elaboration-<sha>`. Match the target's entry in its `elaboration.json` against `target_digest`. Read `lean/targets/<id>/Target.lean` at that admission commit and compare it with the working target.
3. For a first solution, check the history of the exact solution path on the pinned default branch. Substitute the actual slug, SHA and target key into `gh api 'repos/OWNER/REPO/commits?sha=SHA&path=lean/proofs/ID/Solution.lean&per_page=1'`. Skip a target with any history here. After a successful empty response, list **all** open PRs against that branch with `gh api --paginate 'repos/OWNER/REPO/pulls?state=open&base=BRANCH&per_page=100'`. For each PR touching the solution file, inspect the head's proof checks and their original outcome. Skip a candidate with an already verified proof or disproof. If a read fails, is rate-limited or leaves eligibility unresolved, report the missing evidence and leave that candidate alone.
4. For an explicit update, verify the first accepted solution's protected-branch merge, verified proof receipt and original PR author. Compare the authenticated GitHub account ID to that author, or verify its current write, maintain or admin access to this topic. Continue only with confirmed eligibility. Open the existing solution at the current default branch and consider overlapping open proof PRs. An accepted update keeps the original first-solution credit.

Report the selected topic ID, title, repository, direction (P or ¬P) and plan. Explain the reason if the requested topic is ineligible.

## Write and verify the proof

1. Use `gh repo fork OWNER/REPO --clone` or the user's existing fork. Check that `origin` is the user's fork and `upstream` is the topic. Fetch upstream and create `feat/lean-proof` from its current default branch. Recheck the admitted target, solution history and competing PRs before starting. Read the topic's README, CONTRIBUTING.md and linked proof submission guide.
2. Use the trureturing revision checked during selection, or pin the full commit returned by `gh api repos/the-omega-institute/trureturing/commits/dev --jq .sha` for a written result. At that revision read and use `skills/codex-formalize/SKILL.md` to formalize the source argument. For an open question, first apply `skills/formal-thinking-and-answer/SKILL.md` to check the premises and search for an argument, known theorem or counterexample. If the proof imports trureturing Lean modules, follow the topic guide and start the solution with `-- trureturing-ref: <SHA>` using that complete revision. [Upstream reasoning and formalization skills](https://github.com/the-omega-institute/trureturing)
3. In the topic's pinned `elan` and `lake` environment, prove the exact required declaration for P or ¬P with all hypotheses. Edit `lean/proofs/<id>/Solution.lean` and only the helpers allowed by the topic. Preserve the target, manuscript, registry, toolchain and workflows. Use no `sorry`, placeholders or new axioms. Run the required local Lean and NanoDa checks and inspect `git status` and `git diff`. If the argument fails, report the remaining mathematical or verification gap.
4. Follow the contribution guide for commit and PR titles, e.g. `feat(proof): prove the target` or `feat(proof): disprove the target`. If the topic uses fork prechecks, enable Actions on the fork before pushing. Push to the fork and wait for **Fork proof precheck** in **Paper target contribution** for the exact pushed SHA. After it passes, open the PR against the upstream default branch. For a prematurely opened PR, close it after precheck success and reopen it or open a new PR from the same branch.
   Follow the topic’s chrono-harness work-event instructions in AGENTS.md for each GitHub issue, PR, review and comment. Record the actual runtime tool and confirmed model in the existing event and explain who prepared the proof, checked the target or performed other work in the original body. Use this workflow in existing topic repositories even when their copied form points to a separate activity page. Read back the original PR body after creating or editing it. Keep its license declaration, proof receipt and evidence links.
5. Follow the topic's proof CI, including **Mathesis paper proof** where used. Inspect original proof results, repair failures and verify the new head. Report local checks, fork precheck, PR proof CI, PR URL and actual merge state. First-solution credit and topic maintainership require the first verified solution to land on the protected default branch.
