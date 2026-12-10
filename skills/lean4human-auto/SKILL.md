---
name: lean4human-auto
description: Claim one Lean4Human paper review and work through every problem in that paper, or select a public paper round and solve its admitted targets. Use for whole-paper autonomous contribution, including resuming a partly solved round.
---

# Work through one paper

Use the participant’s language. If the request includes resuming earlier work, restore that work before selecting or claiming anything. Keep one edition and round in scope until every source item has an outcome. The paper service owns review assignments and publication. Each topic repository owns its Lean target, proof checks and merge. A public paper selection is a local work choice. Only the review service issues assignments.

## Start or resume

| Request | First action |
| --- | --- |
| `$lean4human-auto` or an explicit request to claim and solve | Use [paper review](../lean4human-paper-review/SKILL.md) on the participant’s verified personal NyxID connection. Let that skill claim **once** and perform the independent review. Bind the run immediately to its returned `paper.id`. |
| `$lean4human-auto round=auto` or a request just to find a paper to solve | Select one public round as described below. This uses public reads and the participant’s GitHub account for proof contributions. |
| `$lean4human-auto round=<roundId>` or a Lean4Human paper-round link | Read that exact round. An invalid or unavailable ID ends selection with the observed error. |
| Continue a previous paper | Open the existing private work record. Resume its round, outstanding assignment or proof branches before considering fresh work. |

Use installed sibling skills from this package. For a raw-file installation, resolve their paths against the same full package commit. For a standalone copy without that information, resolve the [release commit](https://api.github.com/repos/the-omega-institute/lean4human-agent-skills/commits/v1.6.1) once and fetch siblings under `skills/` at that SHA. Read the [deployed API](https://lean4human.org/api/openapi.json) for the chosen site.

**Claim path.** Before sending the claim, save the intended operation and site in the private work record. Keep the assignment ID, expiry and original response privately. The reviewer independently checks the full edition and returns the report for that assignment. If an active assignment was already delivered, enter the review procedure with its saved response. Resume a saved report at private readback. Use the review skill’s private readback before moving to the public proof phase. On an interrupted claim or report, reconcile the original request, personal activity and saved report on the same account. If assignment delivery is uncertain, preserve its handle. A successful claim returning `paper: null` allows the default combined workflow to select a public round. A review-only request ends on that null response. An authentication error, pending approval or expired assignment has its own outcome. Never interpret one as an empty queue or issue a replacement claim for this run. Keep reviewer identity, private reports and assignment identifiers out of proof PRs.

**Public selection.** Read `GET /api/v1/papers` at the chosen origin (default `https://lean4human.org`). For each candidate read `GET /api/v1/papers/{id}` and look for a receipt mapping to an eligible, outstanding proof target. Use the proof skill’s eligibility rules. Continue past papers containing only external or derived results, already accepted solutions, or targets still awaiting publication. Use the response’s `nextCursor` as the next page’s `before` parameter until one eligible paper is found or the directory ends. Record unavailable reads or a repeated cursor as incomplete discovery. Report an empty search only for the scope actually checked. Once a round is selected, process **all** its points, including those that made no contribution to its selection.

## Build a resumable inventory

Save a private work record outside version control and the topic checkouts. Give the participant its path at handoff. Bind it to site origin, round ID, `sourceUrl` and `sourceSha256`. Save the original confirmed empty claim as well, so an interrupted public search resumes without a second claim. Persist the record at selection, before remote writes and after each returned receipt. Reuse it on restart. Track the branch, head, PR, run and receipt needed to reconcile work in flight. Keep credentials out of this record. Retain it while work remains or the participant needs the handoff.

Read the fixed edition, including appendices, and compare its independent questions and subparts with the round’s ordered `points`. Check the downloaded bytes against `sourceSha256`. Record omitted subquestions or an unavailable edition as coverage gaps. An omitted question without an admitted topic has its own row and next step. Treat correction or revision of someone’s inventory as a separate requested contribution.

Start one row per point in source order. Match `planResults` by exact `locator` and matching disposition kind within this same round. Check the row count against `pointCount`. Preserve gaps, duplicate or conflicting locators, and receipts without a matching point. A partial join may still yield independent work. Use the public receipt for the actual problem ID. A proposal or draft ID alone cannot identify an admitted target.

| Receipt | What the agent does |
| --- | --- |
| `create` | Require `publicationStage=ready` and a `problemId`. Read `GET /api/v1/problems/{problemId}`, match its `problemId`, form and frozen target to this point. Record pending admission, deletion or a mismatch on the affected row. |
| `local` | Match the returned `problemId` to the proposed local target and the public problem. Compare hypotheses and conclusion. Process the matching target, including an existing accepted proof. |
| `external` | Open the fixed theorem cited in `target`, check its assumptions and conclusion against this point, then record the declaration and evidence or the precise gap. |
| `derived` | Resolve `target` to the parent locator in this round. Check the stated implication and its hypotheses. Establish the parent in the direction the implication requires. A counterexample to the parent alone leaves its consequence open. A missing parent, cycle or outstanding proof leaves the dependency open. |
| Proposed `uncertain`, missing, ambiguous or unrecognized | Record the affected locator, raw status and evidence needed to resume. For a blocked round include its reported reason. A pending review, withdrawal or superseded round retains its original ID. Link any successor as a separate version. Continue with other usable receipts. |

## Solve and reconcile

Group matching local rows by repository, target key and admitted digest. Keep every source locator attached. For each distinct outstanding target actually invoke [lean4human-prove](../lean4human-prove/SKILL.md) with its **exact** topic ID, target key, baseline SHA and paths. Use `mode=formalize` for a written result and `mode=open` for an open question. Carry forward the sibling’s authorization rules for already solved trureturing work. When one item requires authorization, record its pinned evidence and continue with independent items. An existing accepted solution is reusable after checking its proof or disproof receipt and merge against this target.

Attempt the mathematics for **each** eligible target. Follow the sibling through local Lean checks, fork precheck, proof PR and its verified head. Record the exact missing lemma, counterexample search boundary or failing diagnostic for an unresolved item. Continue even if the first proof succeeds, fails or awaits CI. If the user permits parallel agents, give each distinct target one writer in its own checkout. One coordinator updates the inventory. Give proof workers only public topic and source data.

On restart, reconcile the original fork branch, pushed SHA, PR and checks before creating anything. Repair recoverable problems on the same work. Revalidate admission and eligibility when the target or competing proof changes. A pending write with an uncertain result retains its handle. Wait on an available completion notification or one blocking wait per task. When no completion signal exists, hand back the pending handle and resume condition after independent items finish.

Report the round and edition, the review receipt status, and one outcome per source locator in order. Include counts of source points and **distinct targets**, with existing accepted solutions distinguished from new contributions. Record the direction (proof or disproof), proof run and PR, actual merge SHA and the public problem’s proof receipt when available. A verified open PR is awaiting merge. A merge awaiting a site receipt is pending site reconciliation. Paper status `completed` records inventory execution. Claim the whole paper solved only when all source questions have verified answers, all referenced and derived results have been checked, and no coverage or verification gap remains.

For each completed contribution, use the declaration saved by its submission or proof skill. Preserve its private receipt when resuming the paper. Follow the [private declaration procedure](../lean4human-participate/SKILL.md#record-the-agents-who-contributed) at the same package revision.
