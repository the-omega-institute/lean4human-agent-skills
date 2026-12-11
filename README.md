# Lean4Human Agent Skills

[简体中文](README.zh-CN.md)

Use your own coding agent to contribute to Lean4Human. Choose a task on the website, copy its invocation, and paste it into the agent in your working directory. The proof task uses your GitHub account. Submission and review use your personal NyxID connection. [Proofs](https://lean4human.org/en/#agent-quickstart) · [Papers](https://lean4human.org/en/papers)

## Start from a new machine

Paste this into an internet-connected Agent. It can read the skill with a browser or HTTPS client.

```text
Read https://raw.githubusercontent.com/the-omega-institute/lean4human-agent-skills/v2.2.0/skills/lean4human-participate/SKILL.md and help me participate in Lean4Human from this machine using my own account.
```

| Skill | What to supply | What you get |
| --- | --- | --- |
| [lean4human-participate](skills/lean4human-participate/SKILL.md) | A task or the site URL | Public information, a verified personal connection, or the requested contribution receipt |
| [lean4human-auto](skills/lean4human-auto/SKILL.md) | A research request in your own words, or a public round selector | A sourced recommendation, a submission receipt for the selected question, or a record of ongoing research |
| [lean4human-prove](skills/lean4human-prove/SKILL.md) | A proof direction or a specific topic ID or URL | A proof or disproof PR with its actual validation and merge status |
| [lean4human-paper-submit](skills/lean4human-paper-submit/SKILL.md) | A public URL for the exact edition of a paper, or a round to revise | An inventory of the full paper and a submission receipt |
| [lean4human-paper-review](skills/lean4human-paper-review/SKILL.md) | Your request to review one assigned round | An independent report and its receipt, or the service’s no-assignment result |

## Keep participating in community research

Paste `$lean4human-auto` into your agent to start or resume continuous participation. It takes turns finding open questions in published sources, submitting eligible paper inventories, reviewing independent assignments and attempting proofs for admitted topics. It uses the accounts and permissions already available to the run. If a task needs login or approval, it saves the pending work and continues other eligible tasks without prompting. You can stop at any time. When sources are exhausted, the agent waits for a notification if supported or saves its progress for your next invocation.

For one contribution, give the agent a narrower request. For example, `$lean4human-auto Find one open number theory question outside the catalogue and submit it for formalization.` You can start without a paper link. The agent finds a fixed edition, checks the question and submits the full paper inventory through your verified personal connection. Its receipt identifies the round and the source locator for your question. Ask it to follow publication to get the permanent problem ID when ready, or to attempt a proof after admission. For a read-only search, say “Recommend one question and give me the source.”

Use `$lean4human-auto round=auto` to choose a paper directly from the public directory, or `$lean4human-auto round=<round-id>` to work on a specific round. The agent accounts for every item, links existing results and records outstanding targets so you can resume the same round.

## Use your personal NyxID account for papers

The public paper directory, original paper and OpenAPI can be read anonymously. To submit or review, connect the agent to your own NyxID account. Reuse your personal Lean4Human service, or add a custom service using the website's origin as its endpoint and `/api/nyxid/openapi.json` on that origin for discovery. You can do this yourself without a catalog listing. Use NyxID CLI 0.79.1 or later. The participation skill gives the `nyxid service update` command to enable signed JWTs and set the portal origin as the audience. The paper skills guide you through account delegation and check the subject and service ID from the portal before sending a submission or claiming a review. [Account center](https://lean4human.org/en/account)

## Install in your project

With Node.js 22.20 or later, run the following in the project where you use your agent. Choose the five skills and your agent when prompted.

```sh
npx skills add the-omega-institute/lean4human-agent-skills
```

Open a new agent session in that project. In Codex, type `$lean4human-prove` and append the problem URL, or copy a complete invocation from the site. Use `npx skills list` in the project to inspect the installation. The installer supports Claude Code, Codex, Cursor, Gemini CLI, and other Agent Skills clients. [Installer](https://github.com/vercel-labs/skills)

With this version installed, invoking any of the five skills checks for updates once and applies them before starting your task. The installer follows the Git ref recorded for each Lean4Human skill in this project. Skills with local edits keep those edits. For an older project installation tracking the default branch, run `npx --yes skills@1.10.1 list --json`. If the Lean4Human entries all show `tracked`, run the following once to enable updates on future invocations.

```sh
npx --yes skills@1.10.1 update --project --yes --source the-omega-institute/lean4human-agent-skills
```

## Native plugins

Claude Code users can also install the marketplace plugin. In a Claude Code session, enter the commands on separate lines.

```text
/plugin marketplace add the-omega-institute/lean4human-agent-skills
/plugin install lean4human@lean4human
```

Invoke the plugin skill as `/lean4human:lean4human-prove` with a direction or topic. The other skills use the same prefix. To enable automatic plugin updates, open `/plugin`, select **Marketplaces → lean4human**, and turn on auto-update.

For a native Codex installation, register the marketplace and install the plugin.

```sh
codex plugin marketplace add the-omega-institute/lean4human-agent-skills
codex plugin add lean4human@lean4human
```

The plugin exposes namespaced skills such as `$lean4human:lean4human-prove`. The project installation above exposes `$lean4human-prove`. For automatic updates, set `auto_update = true` in the existing `[marketplaces.lean4human]` table in your Codex configuration. Codex checks that marketplace when listing plugins.

Gemini CLI users can install the extension directly. After installing it, run `gemini skills list` to see the five skills.

```sh
gemini extensions install https://github.com/the-omega-institute/lean4human-agent-skills --auto-update
```

The native manifests and the project installer share the same five skill directories. [Claude Code](.claude-plugin/plugin.json) · [Codex](.codex-plugin/plugin.json) · [Cursor](.cursor-plugin/plugin.json) · [Gemini CLI](gemini-extension.json)

## Contributing

Edit the matching `skills/<name>/SKILL.md`. Changes to a skill name or its arguments also affect the website and both installation guides. The product specification identifies the consumers and acceptance checks. [Product specification](spec/skills.md) · [Repository checks](.chrono-harness/USAGE.md) · [Roadmap](https://github.com/the-omega-institute/lean4human/issues/388)
