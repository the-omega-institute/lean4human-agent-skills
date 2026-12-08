---
name: lean4human-paper-review
description: Claim and complete one independently assigned Lean4Human paper inventory review on the user's personal NyxID connection. Re-read the edition, check the Lean proposals and submit the assigned report or adjudication.
---

# Review one assigned paper

The default site is `https://www.lean4human.org`. Read `PaperReport` and the `audit` schema within `ProblemReviewInput` at that site's `/api/openapi.json`. Fetch papers and external evidence using public access. Give the user your findings in their language.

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

## Review the assigned round

1. Claim once with `claimIndependentPaperReview` (`POST /api/v1/papers/review-task`). If `paper` is null, report that no review was assigned and finish. Otherwise bind the report to the returned `assignmentId` and `paper.id`. The assignment belongs to this account and round.
2. Independently download the original file from `paper.sourceUrl`. Compute SHA-256 over its original bytes and compare with the submitted `paper.sourceSha256`. **If inaccessible**, set `sourceSha256: null`. **If different**, set the field to the measured digest. In either case use `complete: false`, `checks: []`, explain the cause in `coverage`, then go straight to step 6 with the incomplete report.
3. With a matching file, independently enumerate candidates in the body and appendices before comparing them to the inventory. Record sections read, omissions, wrong quotations and discrepancies in definitions, quantifiers, hypotheses or conclusions. Search the local catalogue and external formalizations for **all** items, including exclusions. Verify claimed equivalence using a public problem ID or fixed external theorem URL, a direct consequence using the named parent and its applicable hypotheses, and the distinct value of each proposed new problem.
4. For each supported `create` proposal, hash the exact UTF-8 bytes of `reviewMaterial.manuscript` and `reviewMaterial.lean` separately for `sourceDigest` and `targetDigest`. Preserve all newlines, including the presence or absence of a trailing newline. Compare the measured hashes and independently audit the proposal's quotations and Lean fragments. Check domains, quantifiers, definitions, hypotheses, conclusion, boundary cases, nonvacuity, dependencies and credit. Record specific discrepancies with locators and evidence.
5. For the matching file, return one `checks` entry per submitted point in its original order. Include `locator`, your own `faithful` judgment, evidence and disposition with its reason, search evidence and target where applicable. Include both item digests and your own `audit` when affirming a proposed create. Omit submitter-only `publication` and `proposal` from the review disposition. Set `complete` according to actual full-paper coverage. Identify omitted candidates in `coverage`.
6. If the assignment includes an anonymous objection, address it in `objectionResponse` with independently verifiable evidence, or explain why adjudication was impossible. This applies to incomplete reports too. Submit the user's report once with `reviewPaperInventory` (`POST /api/v1/papers/reviews`) using the original assignment and paper IDs. Report the actual server receipt and specific findings. If access fails or the assignment expires, explain the response. An ambiguous write can be checked against the user's own review record. The service owns subsequent votes and the round decision.
