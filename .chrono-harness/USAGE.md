# Project tool guide

[简体中文](USAGE.zh-CN.md)

Find components, repositories and examples in the [Chrono Harness project index](https://github.com/chrono-harness/chrono-harness-main).

Setup binds the repository and default branch from origin. Selected components: `cache`, `ci`, `diagnostics`, `distribution`, `harness`, `host-bootstrap`, `host-release`, `inputs`, `instructions`, `judge-ci`, `judge-cost`, `judge-filemap`, `judge-mixed`, `judge-projects`, `registration`, `judge-routes`, `judge-workflow`, `pr`, `test-git`, `worktree`, `verus`.

[Contribution guidelines](https://github.com/chrono-harness/chrono-harness-instructions/blob/dev/docs/contributing.md)


On first checkout, run `mise trust` and `mise run harness-setup`. The default installation policy is `stable`. The [pinned recipe](../.config/mise/conf.d/chrono-harness.toml) lists the fixed versions. Set individual commands to stable, preview or an exact tag in the Copier answer `tool_versions`. To override the selection once, run `CHRONO_TOOL_CHANNEL=preview mise run harness-setup`. You can also use `stable` or an exact `v` tag. Run setup without the override to restore your saved choices. CI uses the same settings via `sh .chrono-harness/install-tools.sh` on branches, tags and detached commits.



When setup needs GitHub release metadata, it uses the supplied CI credentials or your existing `gh` login for github.com. Check it with `gh auth status --hostname github.com`. Without credentials, public queries share GitHub's anonymous rate limit. Keep tokens out of template answers and version files.


Refresh the root guide with `mise run harness-setup`. In `.chrono-harness/rules.json`, select `all` with optional `exclude`, `only` with `include`, or `off` to disable inheritance.


On the primary checkout, setup installs user maintenance every 7200 seconds from the committed Worktree pin. CI and linked checkouts skip installation. Commit new maintenance files before running setup again. After 21600 continuous idle seconds, eligible managed checkouts are preserved on local branches under `retained/` before removal. Active or uncertain work stays protected.

Set `CHRONO_WORKTREE_TIMER=off` on setup to skip timer installation. To stop an existing timer, run `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree` in the primary checkout. Keep the variable set on future setup runs.

For several repositories, choose a Worktree installer and pinned worker that support `--scope`. On a trusted primary, run `CHRONO_WORKTREE_SCOPE=/absolute/scope.json mise run harness-setup`. Keep the file local and under your control. With no selection a fresh installation maintains this clone alone.

Start with `{"schema":"chrono-worktree-scope/v1","roots":["/work/projects"],"owners":[]}` and replace the example directory. This records inventory only. To authorize maintenance, [register trusted primary checkouts](https://github.com/chrono-harness/chrono-harness-worktree#readme) and include their linked checkout locations. Review `maintenance_scope`, errors and each owner's original receipt. Uninstall before changing the scope or returning to single-clone maintenance.

Copier keeps existing Worktree and cleanup policies when you manage your own checks. Before enabling the timer, commit your host config at `.chrono-harness/config.json`. Set `automatic_cleanup` in [worktree.json](worktree.json) to `.chrono-harness/cleanup.json`, register the policy and installation files, and check the paths in [cleanup.json](cleanup.json) against your artifact declarations. Preserve existing recovery and retention rules.

To remove the managed policy and installation files as well, finish outstanding work and update Copier with `-d worktree_maintenance=false`.






To check a specific PR on GitHub, run `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA`. PR commands include a short local reminder on stderr when relevant.



To change language in a clean checkout, run the command below and select English or Simplified Chinese. Commit the generated files and answers together.

```sh
uvx --from copier==9.19.1 copier update --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --skip-answered --ask language
```

<a id="rust-verus"></a>
<a id="保存各工具的版本选择"></a>
<a id="添加业务文件"></a>
<a id="依赖更新"></a>

[Template setup, file registration, Verus and dependency updates](TEMPLATE.md) · [简体中文](TEMPLATE.zh-CN.md)

The host keeps the paired Rust 1.95.0 and Verus 0.2026.04.24.f8e1704 toolchains in its pinned recipe. CI reads Cargo from the Rust installation when collecting baseline inputs.

<a id="rust-contracts"></a>

## Rust production contracts

State each observable business decision in an `ensures` clause on the function the application calls. For an external boundary, place `// verus-boundary <sha256> <reason>` immediately above the function. Use the source digest in the diagnostic and describe the external operation covered by its behavior test.

Register each production source with its proof root and operation in FILEMAP. Schedule that root in the owning test plan with both `--no-cheating` and `--no-external-by-default`. The registration judge checks source and plan coverage. The scheduled Verus operation proves the postcondition.

When registering a Rust unit, add an action using tool `chrono-judge-registration` and argv `["rust-contracts", ".chrono-harness/config.json", "UNIT"]` to its test plan. Replace `UNIT` with its production project or script ID. Bind production sources to that plan through test-execution edges. On first adoption and when changing project or source registrations, schedule the whole-host form with argv `["rust-contracts", ".chrono-harness/config.json"]`. Hosts with custom checks own these registrations. Run the repository's normal local and CI check.
