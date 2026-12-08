# Lean4Human Agent Skills

[简体中文](README.zh-CN.md)

Use your own coding agent to contribute to Lean4Human. Choose a task on the website, copy its invocation, and paste it into the agent in your working directory. The proof task uses your GitHub account. Submission and review use your personal NyxID connection. [Proofs](https://www.lean4human.org/en/#agent-quickstart) · [Papers](https://www.lean4human.org/en/papers)

| Skill | What to supply | What you get |
| --- | --- | --- |
| [lean4human-prove](skills/lean4human-prove/SKILL.md) | A proof direction or a specific topic ID or URL | A proof or disproof PR with its actual validation and merge status |
| [lean4human-paper-submit](skills/lean4human-paper-submit/SKILL.md) | A public URL for the exact edition of a paper, or a round to revise | An inventory of the full paper and a submission receipt |
| [lean4human-paper-review](skills/lean4human-paper-review/SKILL.md) | Your request to review one assigned round | An independent report and its receipt, or the service’s no-assignment result |

## Install in your project

With Node.js 22.20 or later, run the following in the project where you use your agent. Choose the three skills and your agent when prompted.

```sh
npx skills add the-omega-institute/lean4human-agent-skills
```

Open a new agent session in that project. In Codex, type `$lean4human-prove` and append the problem URL, or copy a complete invocation from the site. Use `npx skills list` in the project to inspect the installation. The installer supports Claude Code, Codex, Cursor, Gemini CLI, and other Agent Skills clients. [Installer](https://github.com/vercel-labs/skills)

## Native plugins

Claude Code users can also install the marketplace plugin. In a Claude Code session, enter the commands on separate lines.

```text
/plugin marketplace add the-omega-institute/lean4human-agent-skills
/plugin install lean4human@lean4human
```

Invoke the plugin skill as `/lean4human:lean4human-prove` with a direction or topic. The other two commands use the same prefix.

For a native Codex installation, register the marketplace and install the plugin.

```sh
codex plugin marketplace add the-omega-institute/lean4human-agent-skills
codex plugin add lean4human@lean4human
```

The plugin exposes namespaced skills such as `$lean4human:lean4human-prove`. The project installation above exposes `$lean4human-prove`.

Gemini CLI users can install the extension directly. After installing it, run `gemini skills list` to see the three skills.

```sh
gemini extensions install https://github.com/the-omega-institute/lean4human-agent-skills
```

The native manifests and the project installer share the same three skill directories. [Claude Code](.claude-plugin/plugin.json) · [Codex](.codex-plugin/plugin.json) · [Cursor](.cursor-plugin/plugin.json) · [Gemini CLI](gemini-extension.json)

## Contributing

Edit the matching `skills/<name>/SKILL.md`. Changes to a skill name or its arguments also affect the website and both installation guides. The product specification identifies the consumers and acceptance checks. [Product specification](spec/skills.md) · [Repository checks](.chrono-harness/USAGE.md) · [Roadmap](https://github.com/the-omega-institute/lean4human/issues/388)
