# Contributor skills

A visitor can open the participation skill on a fresh machine or start one of the three contribution workflows from Lean4Human. The portal displays the invocation and copies its exact text. Each invocation identifies a skill and supplies the user's selected context. The four host manifests and the project installer load the same entry points under `skills/<name>/SKILL.md`. [Portal](https://github.com/the-omega-institute/lean4human) · [Package requirements](https://github.com/the-omega-institute/lean4human-agent-skills/issues/3)

| Consumer | Invocation inputs | Authority for task decisions and results |
| --- | --- | --- |
| First-time participant | A public skill URL and the requested task | Public discovery and original sources, NyxID account and portal identity response, and the requested operation’s receipt |
| Proof contributor | `lean4human-prove` with automatic selection, formalization or open-question direction, optionally an exact topic ID or URL | Topic registry and pinned target, topic repository rules, current GitHub checks and merge state |
| Paper author | `lean4human-paper-submit` with an edition URL, a round to revise, or a round and correction to publish | Original source bytes, deployed OpenAPI, personal NyxID submission and receipt |
| Independent reviewer | `lean4human-paper-review` with a request to claim one assignment | Service-assigned round, independently measured source and report, personal NyxID review receipt |

The site owns the localized controls, user context and clipboard feedback. This repository owns onboarding and the three task procedures. The topic repositories and the paper service accept and verify contributions. The skills run in the participant's agent with its existing account and tools. The production OpenAPI supplies the request schemas. [OpenAPI](https://lean4human.org/api/openapi.json)

## Acceptance

- A fresh project installation discovers exactly the four documented IDs. Each installed entry opens the corresponding skill body. A native plugin installation reads the same files.
- The English and Chinese installation guides publish a one-line URL prompt. An agent can fetch onboarding, submission and review at the same fixed commit without a repository checkout or a package manager. The published release resolves to the validated commit.
- Both language versions of the portal let a visitor select a proof direction, submit a paper or request an assigned review and copy the visible invocation. A revision carries its round ID.
- On a supplied topic the proof skill checks eligibility, protects the admitted target, and distinguishes local, fork, PR and merge results. Updates require the first credited author or repository write access.
- Authors and reviewers can set up or reuse a personal custom NyxID service and verify the site-reported subject and service ID against their own account and selected connection before a private operation. Public source retrieval and API discovery work anonymously.
- A reader can publish a correction to an identified public round, read its contributor alias, and propose a complete revision of another author’s eligible inventory. The site's round ID identifies an immutable candidate, whose approval threshold is fixed at creation. Related versions and the selected inventory's receipts are readable through the same deployment.
- Submission inventories the exact paper edition and yields the server's receipt for the round. Review uses an independently assigned round, reports discrepancies including unavailable or mismatched source bytes, and attributes the report to its reviewer.
- On a `findings-v1` assignment, review resolves each supplied finding ID with independent evidence. A reviewer who excludes a reported omission and detects a different false assumption can dismiss the first claim and submit the second as a new finding. When the edition is unavailable or mismatched, the reviewer returns the material problem and an insufficient-evidence response for each pending ID. A round with the original protocol accepts its original objection response. The reviewer's private receipt identifies what was submitted.
- Paper proposals keep verbatim mathematical evidence in the point quotation and place attribution and locators in the public source and references. Independent reviewers check the proposed public fields and report a copied theorem or equation as a point-level objection. Genuine notation in a bibliographic title remains acceptable.
- Authors and reviewers identify the primary source form of the exact statement in the selected edition. A ready create receipt resolves to a problem carrying that reviewed form.
- Authors and independent reviewers check that formulas in the decoded bilingual publication render in KaTeX and express the same mathematics as the cited edition and Lean. The review identifies the exact field and text when either check fails.
- When a participant explicitly requests follow-up through publication, the paper workflows reconcile each source locator with its round receipt and each new ID with its ready, publicly readable problem.

The package and portal have separate release histories. Land the skill source before publishing a site call to a new ID. Coordinate changes to these public names and inputs through both repositories. The package CI checks tracked file registration. Verify installation with an actual client on the candidate and record the result with the release change. [File registration](../.chrono-harness/FILEMAP.json) · [Cross-repository roadmap](https://github.com/the-omega-institute/lean4human/issues/388)
