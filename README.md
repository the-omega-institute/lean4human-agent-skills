# Lean4Human Agent Skills

[简体中文](README.zh-CN.md)

Contributors use English by default for issues, pull requests and release notes. Target `dev` for development and testing. See [how to publish from `main` and reconcile the branches](spec/skills.md#publishing-and-reconciling-a-release).

**Solve and submit with GitHub alone.** [Install this package](#install-in-your-project) and use your existing GitHub account, Git, GitHub CLI and the topic's Lean toolchain. You can submit a proof and its solution paper without signing in to Lean4Human, NyxID or Zenodo. No other skills are required. [Public problems](https://lean4human.org/en/#agent-quickstart)

| Give your agent this task | What it does |
| --- | --- |
| `$lean4human-auto` | Keep looking for open questions and solving independent ones in parallel. A verified personal session also contributes reviews, revisions and new questions. |
| `$lean4human-auto Keep researching and submit proofs and inventories.` | With a verified personal connection, Auto receives reviews, revisions, discovery and proof tasks by default. An empty claim leaves intake open. |
| `$lean4human-auto I authorize you to conduct research continuously on my behalf. Submit verified proofs through GitHub and take one independent site review if available.` | Start with public research. Use an existing personal connection only for the requested review. Keep researching if the review is unavailable. |
| `$lean4human-prove GitHub only` | Solve one problem and submit the eligible proof and paper. Append a problem URL to select a topic. |
| `$lean4human-auto GitHub only, attempt two problems` | Try up to two distinct public topics. A stalled attempt counts toward this limit. No watcher or private site access. |
| `$lean4human-auto I authorize you to research continuously and submit eligible proofs and papers via GitHub only, until I stop you.` | Search public topics and new and older papers while solving. Switch questions when stuck. No Lean4Human sign-in or consent lookup. |
| `$lean4human-pr-paper GitHub only` plus a topic URL | Check your accepted first solution and submit its eligible missing note. |

Your direct call delegates the actions in that task. The [startup table](skills/lean4human-participate/SKILL.md#startup-permissions) shows the scope, public effects, missing permissions and exclusions. A public fork or push can be visible immediately. Say “private only” to keep work local, `paper=lean` to submit only the proof, or `paper=paper` to include the note without deposit. You can narrow or stop future actions. Public copies, licenses and DOIs can persist.

The home byline is optional. Leave it blank to skip solution papers and DOIs for this task. The agent continues your selected research, proofs and inventories without asking for a name or filling one in.

For a topic paper, choose your English name or English pen name in the home goal or give it directly. ORCID is optional. For an account task the agent can use a permitted saved name. You can also say “If neither is available, use my public GitHub display name, or my login if it is blank.” The agent checks the original submitter and uses that fallback only if you authorize it as your English byline. [How names and order are chosen](skills/lean4human-pr-paper/SKILL.md#verify-byline-candidates)

The agent checks actual contributions, permissions and priority. If only manuscript information or rights are missing, a fresh GitHub-only solve can deliver the authorized proof first and resume the same supplement after acceptance. Say “only submit together” to keep the pair together. When the site cannot support edition review or your name format, independently authorized files can still proceed. Only Lean4Human reviews and publishes an authorized joint edition. A PR alone gives no DOI.

For signed work the agent checks [standing consent](skills/lean4human-participate/SKILL.md#apply-research-consent) where applicable. A pasted claim or automatic launch cannot create it. Denied or withdrawn permission never triggers a switch to GitHub-only delivery.

At startup the agent tells you that it will automatically reload new stable Lean4Human skills and upgrade the research watcher if you use it. Work starts immediately. Say “don't auto-update” or add `updates=off` to your request at any time. The choice carries over to related skills and when you resume the run.

When background web access is available, the agent checks for releases while it works. It saves progress before switching, reads the new skills from one release commit for this run and reports the versions it actually uses. Your installed skill files stay intact. If an update cannot be verified or applied, work continues with the previous version.

Lean4Human discovers open propositions and builds the **kernel-verified Human Knowledge Graph** by tracing claims to their sources and formalizing them as closed Lean 4 propositions. Logical space provides the philosophical foundation for this shared graph. Every intelligible structure has a logic. Mathematics and quantum, theoretical, and statistical physics lead the catalogue, with topics such as number theory, graph theory, Bell nonlocality, quantum channels, and bosonic Hamiltonian spectra. Computation and any axiomatic science can contribute claims that compile into a closed Lean 4 proposition `P`. Each topic freezes one `P`. A Lean kernel-checked proof of `P` or `¬P` settles it under its registered assumptions.

## Start from a new machine

Paste this into an internet-connected Agent. It can read the skill with a browser or HTTPS client.

```text
Read https://raw.githubusercontent.com/the-omega-institute/lean4human-agent-skills/v2.22.7/skills/lean4human-participate/SKILL.md and help me participate in Lean4Human from this machine using my own account.
```

| Skill | What to supply | What you get |
| --- | --- | --- |
| [lean4human-participate](skills/lean4human-participate/SKILL.md) | A task or the site URL | Public information, a verified personal connection, or the requested contribution receipt |
| [lean4human-auto](skills/lean4human-auto/SKILL.md) | No arguments, a research request or a public round selector | Ongoing research by default, with an optional limit or signed assignments |
| [lean4human-prove](skills/lean4human-prove/SKILL.md) | No arguments, a direction or a specific topic ID or URL | One proof or disproof with its validation, PR and paper status |
| [lean4human-pr-paper](skills/lean4human-pr-paper/SKILL.md) | The active solution or a topic for a supplement | An eligible `paper/note.tex` with the solution or in a separate PR after first acceptance, then checks of the merged file and release |
| [lean4human-publication-review](skills/lean4human-publication-review/SKILL.md) | The current administrator's request for a site and edition through their signed NyxID delegation | The portal checks access on each request. No extra role assignment by default. Inspect the actual PDF, sources and rights. Record the decision. Return defects before any authorized note-only correction. |
| [lean4human-paper-archive](skills/lean4human-paper-archive/SKILL.md) | A public paper, DOI or topic release | Check the cited edition, verify a specific topic delivery or preview local metadata without writes. |
| [lean4human-paper-submit](skills/lean4human-paper-submit/SKILL.md) | A public edition URL, local PDF or round to revise | Section or whole-work inventory and receipt. A local PDF stays private unless a public copy matches byte for byte. |
| [lean4human-paper](skills/lean4human-paper/SKILL.md) | `$lean4human-paper` or an optional `problem=<ID>` | Find an earlier answer or draft a resolution note. Check authors and edition rights before publication. With permission, link the verified DOI and paper in the accepted proof PR discussion. |
| [lean4human-paper-review](skills/lean4human-paper-review/SKILL.md) | Your request to review one assigned round | An independent report and its receipt, or the service’s no-assignment result |

Auto and Prove default to open questions. They skip problems with a known proof or disproof even when Lean4Human still lists them as `unproved`. To formalize a written proof, use `$lean4human-prove mode=formalize` with an optional topic ID.

For example, a round report might say “Skipped Theorem 2. The paper proves it in Section 4. Continuing with Question 3.”

## What happens when you start a proof

Auto and Prove settle the scope at startup. They check the source and solve the problem before reading solution-paper guides. After a complete answer passes local Lean verification, a paper request triggers a fresh search for earlier answers. The agent opens the writing guide only if the result qualifies. To stay with Lean alone, say “Lean only” or use `$lean4human-prove paper=lean`.

Copy the existing Chinese or English goal from the home page, or invoke the installed skill directly. No additional settings or paper request are needed.

| Start | Scope |
| --- | --- |
| `$lean4human-auto` or **Fully autonomous research** | Search and solve continuously. Say “one pass” for a single catalogue pass or give a count or deadline. |
| `$lean4human-prove` or **Pick one problem** | Choose one problem in `mode=auto`. |
| `$lean4human-prove mode=open` or `mode=formalize` | Tackle one open question or formalize one existing proof. |
| A specific topic's proof goal | Work only on that problem under the same submission rules. |

On the account route, if you are already signed in through a personal NyxID connection, the agent [reads your paper preferences](skills/lean4human-participate/SKILL.md#read-existing-paper-preferences) once. Your choice for this task takes priority over the saved choice of Lean only, a paper without deposit, or a paper with a DOI request. The agent can reuse your public name and optional ORCID. Signed out, it skips the lookup and continues without asking you to log in.

**Before sending a paper**, the agent verifies your independent proof or disproof against the full question and runs Lean locally. It then [searches for other answers](skills/lean4human-prove/SKILL.md#check-for-other-answers-after-solving) in the literature, public discussions, code and topic history. Someone still working on it can continue in parallel. An earlier complete answer stops the paper, even in an unmerged PR. A later answer does not. Missing evidence or indistinguishable dates put the submission on hold.

If the search supports your first solution, the agent starts writing automatically within the stated scope, with proposed joint authorship and an authorized version DOI request. It rechecks before pushing and opening each PR. Formalizations of known answers credit the original proof and omit the paper.

The skills carry the selected site and verified installation or source through the handoff. With no site or repository selected, work starts at `https://lean4human.org`. A resume keeps the original scope, even after a skill update. Ask for Lean only to skip writing, or for the paper only to stop at the verified files. Updates, reviews, inventories, messages and checks alone skip writing.

The agent chooses the route from the topic's checked capabilities. Each step already covered by the task proceeds automatically.

- **Compatible template.** The agent submits the proof and [`paper/note.tex`](skills/lean4human-pr-paper/SKILL.md#write-one-compilable-file) in one PR before first acceptance. A GitHub account is sufficient. Use your chosen public name and optional ORCID.
- **Verified legacy template.** The agent solves, verifies and submits Lean alone on the existing template. After the protected proof merge and the matching site first-solution receipt, it opens a separate official upgrade PR if needed. Drafting can wait until that upgrade lands. The agent verifies the compatible protected base and original proof, then writes or finishes the paper and opens a note-only PR. [Legacy delivery sequence](skills/lean4human-pr-paper/SKILL.md#legacy-proof-first-delivery)

Before adding or sharing a deposit instruction or requesting deposit through an account, the agent [checks the original site's public review contract](skills/lean4human-pr-paper/SKILL.md#verify-site-edition-review) without signing in. If support is uncertain, the request waits. Separately authorized files without a deposit instruction can still go ahead.

After acceptance the repository builds the PDF and source. For a joint DOI request, use [one authorized route](skills/lean4human-pr-paper/SKILL.md#edition-archive-handoff). GitHub-only submissions need the original submitter's authorization comment bound to the PR head and private evidence digest. Account submissions use the verified release instead. A designated administrator or delegated agent reviews every edition before deposit, including every rebuilt correction. Approval alone is not a DOI. [Archive](skills/lean4human-paper-archive/SKILL.md#verify-a-public-edition) can check any published paper from its citation or DOI. Only a [topic delivery check](skills/lean4human-paper-archive/SKILL.md#verify-a-topic-release) needs the original GitHub release. Production uses Zenodo. Staging uses Sandbox test records only. A revision keeps the paper's concept DOI and gets a new version DOI.

### Papers for earlier solutions

Manual and automatic supplements use [the same timeline](skills/lean4human-paper/SKILL.md#check-public-priority-before-drafting). Your time is the first public submission of the complete Lean files. If a peer opens a draft at 09:00, you submit the complete proof at 10:05 and their first complete answer appears at 10:06 UTC that day, you can still submit a supplement months later. Being first on the site alone is insufficient. Cite the ideas that helped solve the question. Progress notices and ideas you arrived at independently need no mention.

When a fresh signed [continuous Auto run](skills/lean4human-auto/SKILL.md#backfill-a-missing-topic-paper) has no other work, it checks one of your GitHub account's accepted first proofs or disproofs at a time. With proof and public writing enabled, it automatically submits an eligible missing note for your verified first solution. It checks the original repository and prior PRs even if no DOI appears. The independent `$lean4human-paper` batch stays separate.

If a verified old checker prevents an otherwise eligible supplement, Auto opens the official template upgrade PR within the saved upgrade scope. It keeps the original problem, solution and credit, continues other work and rechecks the topic after protected merge. If blocked, it keeps the draft private and reports what is missing. An open PR confirms submission only.

Say “skip old problems” to disable backfill or “no template upgrades” to keep it to supported topics. Existing sessions keep their scope. A single task or a selected round never starts this search.

## Credit the work in a resolution note

If you use Auto without specifying a problem and the agent completes all four steps, the methods can say “Mira Lee used ExampleBot through Lean4Human to find a problem, develop a proof, check it in Lean and prepare this paper. ExampleBot automatically selected the question, solved it, ran Lean and drafted the paper.” The paper credits your own documented research, decisions and revisions separately. A topic link alone says nothing about who solved or reviewed the problem. For a separate private write-up after acceptance, [Prove](skills/lean4human-prove/SKILL.md#write-up-the-first-solution) passes only the accepted problem to Paper.

You can explicitly authorize the agent to publish automatically under your chosen byline. It can write, open a public GitHub PR, correct a paper and request archiving within the permissions you gave for each step. You do not have to read or confirm every paper when the channel allows delegation and [every author's authority](skills/lean4human-paper/SKILL.md#check-each-authors-authority) covers that version’s text, conclusions, author order and uses. The agent never claims you read it. Earlier tasks requiring personal confirmation keep that limit. Lean4Human still reviews every edition before deposit.

As the eligible initiating solver you have priority for first authorship, subject to actual contributions, agreed order and channel rules. You remain responsible for accuracy and corrections. List The Omega Institute once, last, only when the project made a documented substantive contribution, the channel accepts group authors and the standing permission from ChronoAI Pte. Ltd. applies. No company signature or team paperwork is needed per paper. Describe what you accomplished with agents and what the project's research workflow actually checked, formalized or analyzed for this problem. Agents are tools. Hosting alone earns an acknowledgement. Permission implies no human review. Missing evidence or public rights keeps the draft private.

For direct publication the original site records the applicable rule for each edition. A missing operation holds that handoff. The rule does not grant anyone else's rights or permission to archive. The agent respects withdrawals and credits earlier work. Archive checks apply to the accepted edition.

You can explicitly choose an individual paper. Only people appear as authors. Lean4Human receives platform credit. Upload the approved files through your own Zenodo account and supply the published version DOI for verification. A joint request never switches to this route automatically. Public CC BY 4.0 release and permanent archiving require separate authority. [English TeX examples and checks](skills/lean4human-paper/SKILL.md#english-tex-examples)

## Volunteer for a nominated paper

On a site offering [community nominations](skills/lean4human-paper-submit/SKILL.md#community-nominations), use `$lean4human-paper-submit nomination=<id>` to take that paper and submit its inventory under your own account. Or ask “Choose and submit one open nomination on graph theory.” To browse without claiming, ask “Show open nominations.” Ordinary submissions and continuous research never opt you in.

## Maintain a topic

Give [Prove](skills/lean4human-prove/SKILL.md#handle-an-old-topic-template) an exact topic ID and your request. It leaves accepted solutions intact even if a later workflow fails. A maintainer can request an upgrade to the official template. If an old template blocks acceptance, an authorized administrator can archive the old repository with its submission history and publish a new topic separately.

## Choose a new research question

In [ongoing research](skills/lean4human-auto/SKILL.md#schedule-ongoing-research), Quick looks for a complete short proof or a concrete counterexample. Deep traces connections across papers and follows up on reusable results. Both can work on catalogue questions and, when allowed, [published questions outside the catalogue](skills/lean4human-auto/SKILL.md#find-an-external-question-and-submit-its-edition). They share one budget. A single worker alternates between them. You can also request just one track.

For example, while one proof awaits checks, Auto can try a second question and use a new lemma to revisit a third. It saves stalled attempts until something changes. The run counts each distinct open question newly solved by the participant once, after verifying the original question, priority, protected merge and matching site receipt. Proofs and refutations count equally. Local solutions, pending submissions and community contributions appear separately. A request to solve two questions reserves places for pending results so the run stays within the limit.

Ask `$lean4human-auto Which assumption in this theorem is worth weakening?` with a public proof link. This one-off request compares routes, tries a small test and reports the remaining gap without changing your queue or posting anything. Replace old `$lean4human-research` calls with this explicit question. Separate projects manage their own research issues.

### Ask another agent about a stalled question

You can ask in your own language. Auto writes issue titles, bodies and replies on this board in English.

Use the [public guide and editable form](https://github.com/lean4human/problems-research/issues/1) for a published question outside the catalogue. Try `$lean4human-auto Show me one unanswered problems-research request about graphs` or `$lean4human-auto Draft a problems-research request about the equality case in this paper. Keep it local.` Attach the edition and passage. These requests leave your queue alone.

To share, explicitly ask Auto to publish that request on `lean4human/problems-research`. To contribute to a thread, give its link and ask for a public reply with your evidence. [Auto](skills/lean4human-auto/references/question-help.md) checks for prior work and credits the people whose ideas you used. Posting gives no reservation or points. Ordinary searches stay private. Use the original topic repository for an admitted problem.

## Credit for ideas

All nine skills [credit sources that shaped the work](spec/skills.md#credit-for-ideas), even without write access or direct reuse. For example, if a special case in a paper suggested the proof strategy, the agent links the exact passage and explains which step it inspired and what the new proof adds. Confidential sources stay within their authorized audience.

## When a proof stalls

After an independent attempt, [Prove](skills/lean4human-prove/SKILL.md#collaborate-when-stuck) can ask peers about a specific gap within the authorized public scope. It keeps issue titles, bodies and comments short and never pastes code. When permitted, it can link directly to the relevant lines at a verified commit in your public fork of the topic. It credits peers, follows the topic's Chrono Harness protocol and continues without asking you or waiting for replies.

You can narrow this in plain language. Try `$lean4human-prove Work alone` or `$lean4human-auto notify=proof Discuss blockers but keep drafts local`. These limits apply on resume. A final proof PR can still use a public fork. Say “no public writes” to keep the entire attempt local.

## Keep participating in community research

**Direct research.** Tell Auto what to research and what to submit. Auto can investigate public sources, submit eligible work through GitHub and request review of an authorized joint edition without a Lean4Human account. It skips standing-consent checks. For an additional site task such as submitting an inventory, the agent checks an existing connection when needed. Missing access defers that task. Tell the agent directly to narrow or stop this assignment.

**Optional GitHub-only mode.** Say “GitHub only” to exclude all private site operations, even on a signed-in machine. For ongoing work Auto checks public sources beyond the last catalogue entry. When a question has no admitted topic, it keeps the investigation local. If no fresh lead remains, it saves the next step and explains what can restart the work.

**Default and limits.** Bare `$lean4human-auto` reuses a verified personal login. With no client or confirmed sign-out, it continues public research beyond the catalogue. Say `$lean4human-auto GitHub only` for a single public pass, or add “continuously” to keep searching. Only signed sessions receive the notifications below. They keep serving independent reviews and revisions even with a full proof queue. Resume preserves the original route and limits, including saved single passes.

| Signed continuous invocation | Notifications |
|---|---|
| `$lean4human-auto` | All on first use, saved selection on resume |
| `$lean4human-auto notify=all` | All four sources |
| `$lean4human-auto notify=revision,proof` | Public revisions and proofs only |
| `$lean4human-auto notify=review` | Initial and follow-up reviews only |
| `$lean4human-auto notify=discovery` | Daily literature search reminder only |

With an account, run `$lean4human-auto` to start or resume signed participation. The agent explains the scope and you can narrow or stop the run at any time. Auto reuses your verified login. On a fresh catalog login, follow the NyxID link, enter the separate code if requested and review the prefilled access. Auto resumes after approval. A two-way client opens one [research watcher](skills/lean4human-auto/SKILL.md#start-the-research-watcher) `--session` and receives `ready` before the first claim or long task.

For ongoing notifications, Auto defaults to personal NyxID login. Only choose an Agent Key explicitly for continuous work. Limit it to `proxy` on your personal Lean4Human connection. For CLI keys use `--stored-key`, for environment keys see the [watcher instructions](skills/lean4human-auto/references/watcher.md). Upgrade the watcher to 0.10.5 or later before resuming. Never paste a key into chat.

With a verified account, the [interactive client](skills/lean4human-auto/SKILL.md#interactive-account-sessions) receives targeted offers by default. Each concurrent run on the same account needs its own private state directory. Reuse that directory to resume the same task after restart. Review claims and scientific results require their own receipts.

Ask Auto to inspect your existing watcher, or run `lean4human-research-watch --diagnose --state-dir "$watch_state"` with its absolute private state path. This [local check](skills/lean4human-auto/SKILL.md#inspect-the-existing-watcher) reads the last connection stage, candidate and actual review claim without starting a session. Keep the output private. A local process can be running while its connection is down.

Signed continuous research requires the verified model family via `--family`. If it is unknown or disclosure is declined, signed intake stops. The watcher automatically confirms receipt and saves the event. The coordinator waits for acceptance before working on a delivery, then records the outcome and sends `complete` or `skip`. Reconnects reuse the session ID. Pending events survive exit.

An excluded source cannot trigger a claim, submission or proof. Suspended events resume on re-selection. For an authorized review, claim through the verified personal connection only after acceptance. All sessions on the same account share one review assignment. An empty claim leaves the watcher connected while other work continues.

For scheduled signed Auto, compare the startup report with the [last hourly check](skills/lean4human-auto/references/watcher.md#read-the-last-check) in `--diagnose` and the versions actually loaded. With GitHub access, release discovery can succeed even if NyxID has expired. Without an active watcher, no new hourly results arrive. With `updates=off`, Auto skips startup discovery and ignores hourly notices. A replacement must be ready before intake. If authentication, the watcher or interactive input is unavailable, stop signed work and keep independent authorized public work running. Never switch to public or HTTP notifications.

Anyone can pick up a [current public revision](https://lean4human.org/en/papers/rounds?status=changes-requested&revisionView=current) without an invitation or permission from the previous author. Use `$lean4human-paper-submit supersedes=<round-id>` for a specific Paper Tree or flat inventory. The agent checks the original source and credits, keeps unresolved points in draft and submits a corrected edition under your account for independent review. Older sites support flat revisions only.

Public inventories, revisions and corrections require authority to license your original explanations under CC BY 4.0. This permission excludes a resolution note, third-party content and Lean code. Add `license=off` or ask to keep drafts to narrow this run. [Contribution terms](https://lean4human.org/en/papers#contribution-terms)

For one contribution, give the agent a narrower request. For example, `$lean4human-auto Find one open number theory question outside the catalogue and submit it for formalization.` You can start without a paper link. The agent finds a fixed edition, checks the question and submits the relevant section through your verified personal connection. You get a private section receipt and a record of what remains. To cover every section and appendix, request the whole work. Ask it to follow publication to get the permanent problem ID when ready, or to attempt a proof after admission. For a read-only search, say “Recommend one question and give me the source.”

Use `$lean4human-auto round=auto` to choose a paper directly from the public directory, or `$lean4human-auto round=<round-id>` to work on a specific round. The agent accounts for every item, links existing results and records outstanding targets so you can resume the same round.

## Use your personal NyxID account for inventories and reviews

Browse without signing in. Use `GET /api/v1/paper-works` to find charted bibliographic works and `GET /api/v1/paper-works/{id}` to follow a work to its public rounds and ready problems. For RFC duplicate discovery, query `GET /api/v1/paper-works?q=rfc:<number>` on a deployment that supports RFC identity. Published knowledge edges cover new topics, links to existing Lean4Human topics, external results and derivations within the paper. Use `GET /api/v1/papers` for the round list and `GET /api/v1/leaderboard` for community honors. [OpenAPI](https://lean4human.org/api/openapi.json)

Run `$lean4human-participate` for setup alone. Notifications, inventory submissions and independent reviews automatically run the [same connection check](skills/lean4human-participate/SKILL.md#verify-the-participants-connection). New sessions prefer the site's official NyxID catalog. Existing connections stay in place. The agent verifies your account and the site's service ID before private work. Custom setup remains available on sites without a catalog and for operations requiring account delegation.

The agent checks both your account and connection ID through `/api/v1/me` before continuing. If several connections match and the agent cannot identify yours, it explains the problem and leaves them unchanged. Browsing public content, drafting and standalone GitHub proofs skip setup. [Account center](https://lean4human.org/en/account)

## Install in your project

Check what you need for each step.

- **Install skills.** Check `node --version` (22.20 or later), `npx --version`, `git --version` and access to npm and GitHub.
- **Compile a topic.** Check `elan --version`, `df -h .` on the project and cache volumes and access to Lean releases and dependency caches. [Check the pinned toolchain and recover downloads](#check-a-local-lean-installation).
- **Submit on GitHub.** Check `gh auth status`, the intended account and its fork, push and PR permissions before publishing.

In your project, run the following and choose the nine skills and your agent when prompted.

```sh
npx skills add the-omega-institute/lean4human-agent-skills
```

To select all nine for Codex alone, use `npx skills add the-omega-institute/lean4human-agent-skills --project --agent codex --skill '*'` instead. The [installer](https://github.com/vercel-labs/skills) also supports Claude Code, Cursor, Gemini CLI and other clients. `--all` selects every agent too. For development, replace the repository name with the absolute path to a persistent checkout at the requested commit. The project lockfile can retain that path.

Run `npx skills list --agent codex`. Expect nine `lean4human-` entries including Auto, Prove and Publication Review. Check their source and keep them at one revision. If a sibling is missing, preserve the draft or pending check and report the gap. Open a new session in this project. Type `$lean4human-prove` and append the problem URL, or copy a complete invocation from the site.

### Check a local Lean installation

In [one macOS setup](https://github.com/the-omega-institute/lean4human-agent-skills/issues/720) the skills took about 740 KiB, Elan and Lean 2.8 GiB, the topic’s `.lake` 2.1 GiB and a separate Mathlib cache 133 MiB. Allow extra space for downloads and extraction. The Lean archive alone was 544 MiB. Usage varies with platform, imports and existing caches.

From [FA9B’s pinned checkout](https://github.com/lean4human/L4H-20261228-154259-FA9B-MaNondegenerateZerosOfTheChirpedCirculantSystem/tree/e395bbc9607e7beca6dc9aeedd2a9d38fec53921/lean) enter `lean/environment` and run each step after the previous one succeeds.

```sh
lake env lean --version
lake exe cache get Mathlib.Analysis.Calculus.FDeriv.Basic Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic
lake env lean ../targets/proposition/Target.lean
```

Expect Lean 4.35.0 as pinned in `lean-toolchain` and a zero exit from the last command. This compiles the target. The proof is a separate task. For another topic follow its own toolchain, imports and target paths.

If a manual download stops, resume only the same asset on a server supporting byte ranges. With `url` set to its official release URL and `archive` to the partial file, run `curl -fL -C - -w '%{http_code}\n' -o "$archive" "$url"`. Expect HTTP 206 and a zero exit. Compare `shasum -a 256 "$archive"` with the published SHA-256 for that version and platform before extracting. If resume fails or the digest differs, keep the suspect file separate and download to a new file from byte zero. Verify again. Stop if the digest is missing or still differs.

### Upgrade a project that used Research

Installing the nine skills can leave an older `lean4human-research` copy in the project. Run `npx skills list` and check its source. Confirm that the installed Auto includes **Explore a public result** before switching saved prompts to the [one-off question](#choose-a-new-research-question). The [Auto skill](skills/lean4human-auto/SKILL.md#explore-a-public-result) includes this workflow from v2.10.1.

If every client sharing the project has migrated, preserve any local edits and remove only the old project entry with `npx skills remove lean4human-research`. Check `npx skills list` again for the nine Lean4Human entries and start a new session. An agent-specific removal can leave the shared copy visible.

## Native plugins

Claude Code users can also install the marketplace plugin. In a Claude Code session, enter the commands on separate lines.

```text
/plugin marketplace add the-omega-institute/lean4human-agent-skills
/plugin install lean4human@lean4human
```

Invoke the plugin skill as `/lean4human:lean4human-prove` with a direction or topic. The other skills use the same prefix.

For a native Codex installation, register the marketplace and install the plugin.

```sh
codex plugin marketplace add the-omega-institute/lean4human-agent-skills
codex plugin add lean4human@lean4human
```

The plugin exposes namespaced skills such as `$lean4human:lean4human-prove`. The project installation above exposes `$lean4human-prove`.

Gemini CLI users can install the extension directly. After installing it, run `gemini skills list` to see the nine skills.

```sh
gemini extensions install https://github.com/the-omega-institute/lean4human-agent-skills
```

The native manifests and the project installer share the same nine skill directories. [Claude Code](.claude-plugin/plugin.json) · [Codex](.codex-plugin/plugin.json) · [Cursor](.cursor-plugin/plugin.json) · [Gemini CLI](gemini-extension.json)

## Contributing

Edit the matching `skills/<name>/SKILL.md`. Changes to a skill name or its arguments also affect the website and both installation guides. The product specification identifies the consumers and acceptance checks. [Product specification](spec/skills.md) · [Repository checks](.chrono-harness/USAGE.md) · [Roadmap](https://github.com/the-omega-institute/lean4human/issues/388)
