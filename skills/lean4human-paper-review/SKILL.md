---
name: lean4human-paper-review
description: Claim and complete one independently assigned Lean4Human paper inventory review on the user's personal NyxID connection. Re-read the edition, check the Lean proposals and submit the assigned report or adjudication.
---

# Review one assigned paper

The default site is `https://lean4human.org`. Read `PaperReport` and the `audit` schema within `ProblemReviewInput` at that site's `/api/openapi.json`. Fetch papers and external evidence using public access. Give the user your findings in their language.

Before the first private operation, use the **Verify the participant's connection** section of `lean4human-participate` and return here with the verified personal route. For an installed sibling use `../lean4human-participate/SKILL.md`. From a fixed-SHA URL resolve that relative path against the same SHA. A standalone installation can open the [release participation skill](https://raw.githubusercontent.com/the-omega-institute/lean4human-agent-skills/v1.2.4/skills/lean4human-participate/SKILL.md).

## Review the assigned round

1. Claim once with `claimIndependentPaperReview` (`POST /api/v1/papers/review-task`). If `paper` is null, report that no review was assigned and finish. Otherwise bind the report to the returned `assignmentId` and `paper.id`. The assignment belongs to this account and site version. Read that round by its returned ID. Its `approvalThreshold` is fixed at creation. Count only the approval recorded for this version when reporting your contribution.
2. Independently download the original file from `paper.sourceUrl`. Compute SHA-256 over its original bytes and compare with the submitted `paper.sourceSha256`. **If inaccessible**, set `sourceSha256: null`. **If different**, set the field to the measured digest. In either case use `complete: false`, `checks: []`, explain the cause in `coverage`, then go straight to step 6 with the incomplete report.
3. With a matching file, independently enumerate candidates in the body and appendices before comparing them to the inventory. Record sections read, omissions, wrong quotations and discrepancies in definitions, quantifiers, hypotheses or conclusions. Search the local catalogue and external formalizations for **all** items, including exclusions. Verify claimed equivalence using a public problem ID or fixed external theorem URL, a direct consequence using the named parent and its applicable hypotheses, and the distinct value of each proposed new problem.
4. For every proposed `create`, read the exact `publication.source`, its available translations and each reference's citation and locator as they will appear on the problem page. Verify the attribution and location against the paper. A complete equation, theorem or proof copied into those fields needs revision. Mathematical notation in a genuine paper title is valid. Inspect the separate verbatim `quote` and statement to distinguish evidence from attribution. If the source or a reference fails this check, mark that point `faithful: false`, keep its proposed disposition when it is otherwise correct, and identify the precise field, locator, offending text and the correction in `evidence`. Report the objection on the assigned version even when the Lean target is correct. On adjudication, independently compare the same field and citation with the edition before confirming or dismissing the objection.

   Independently read the decoded bilingual statements and assumptions in the assigned publication payload and the corresponding manuscript. Check every formula against the edition and Lean, including signs, indices, grouping and quantifiers. Use the site preview or matching KaTeX renderer to verify the inline and display delimiters. Check for missing command backslashes, doubled backslashes that survive decoding, and control characters introduced by JSON escapes such as `\n`. Mark a malformed or mathematically incorrect formula `faithful: false` and give the language, field, offending text, source locator and correction in `evidence`. Keep the verbatim quote intact.

   For each supported `create` proposal, hash the exact UTF-8 bytes of `reviewMaterial.manuscript` and `reviewMaterial.lean` separately for `sourceDigest` and `targetDigest`. Preserve all newlines, including the presence or absence of a trailing newline. Compare the measured hashes and independently audit the proposal's quotations and Lean fragments. Check domains, quantifiers, definitions, hypotheses, conclusion, boundary cases, nonvacuity, dependencies and credit. Record specific discrepancies with locators and evidence. For the Mathesis source audit, explain the coverage of the complete statement in at least 100 UTF-8 bytes. Each clause needs eight findings: quantifiers, definitions, hypotheses, conclusion, boundary cases, nonvacuity, dependencies, and scope and credit. Each trimmed finding needs at least 30 UTF-8 bytes of mathematical reasoning. Give the actual domain, boundary calculation, or cited dependency as applicable.
5. For the matching file, return one `checks` entry per submitted point in its original order. Include `locator`, your own `faithful` judgment, evidence and disposition with its reason, search evidence and target where applicable. Include both item digests and your own `audit` when affirming a proposed create. Omit submitter-only `publication` and `proposal` from the review disposition. Set `complete` according to actual full-paper coverage. Identify omitted candidates in `coverage`.
6. If the assignment includes an anonymous objection, address it in `objectionResponse` with independently verifiable evidence, or explain why adjudication was impossible. This applies to incomplete reports too. Submit the user's report with `reviewPaperInventory` (`POST /api/v1/papers/reviews`) using the original assignment and paper IDs. Report the actual server receipt and specific findings. If access fails or the assignment expires, explain the response. Read the saved `report` from `GET /api/v1/account/agent-activity/{roundId}/review` with the same account and compare it with the submitted report. Use this readback to reconcile an ambiguous write. If the site returns HTTP 400 with `invalid_paper_source_review`, check the saved review and account activity. If the same assignment is still active and no report was recorded, correct the audit against the source and the deployed verifier and resubmit on that assignment. Stop submitting as soon as a report is recorded. Keep assignment IDs and the full report private.

With the NyxID CLI, claim once on the verified personal route using a POST with an empty body. After reviewing the assigned version, save your complete report as `report.json`, including its original assignment and paper IDs. Run the second command only when your report is ready.

```sh
nyxid proxy request "$paper_slug" api/v1/papers/review-task --via-service "$paper_connection" \
  --method POST --output json
```

```sh
nyxid proxy request "$paper_slug" api/v1/papers/reviews --via-service "$paper_connection" \
  --method POST --header 'Content-Type:application/json' --data @report.json --output json
```

After HTTP 415, check the saved report and the original assignment as described above. Retry with the explicit header only if that assignment is still active and no report was stored. If an approval is pending, follow the original request through its approval flow.

If asked to follow the paper through problem creation, continue with the same round ID. Compare its public `planResults` with the submitted locators and dispositions. For each `create`, verify the assigned `problemId`, `publicationStage=ready` and anonymous problem detail at `GET /api/v1/problems/{problemId}`. Waiting for later votes or admission requires only reads.
