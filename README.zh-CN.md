# Lean4Human Agent Skills

[English](README.md)

本仓库的议题、拉取请求和发布说明默认使用英文。开发与测试以 `dev` 为准。请参阅[从 `main` 发布并同步分支的流程](spec/skills.md#publishing-and-reconciling-a-release)。

用自己的编程 Agent 参与 Lean4Human。在网站上选择任务，复制调用内容，粘贴到工作目录里的 Agent 会话。证明使用你的 GitHub 账号，论文投稿和独立核验使用你的个人 NyxID 连接。[参与证明](https://lean4human.org/zh/#agent-quickstart) · [论文](https://lean4human.org/zh/papers)

启动时，Agent 会明确告知你，发现正式新版后会自动重新加载 Lean4Human 技能，并升级正在使用的科研接收器。任务立即开始，无需回复。你可以在调用时或运行中说“不要自动更新”，也可以写 `updates=off`。调用其他技能或恢复本次任务时，Agent 会沿用你的选择。

客户端支持后台联网时，Agent 会在工作期间检查发行版。切换前先保存进度，再从同一个发行提交读取本次运行所需的技能，并报告实际使用的版本。已安装的技能文件保持原样。无法核验或应用更新时，继续使用原版工作。

Lean4Human 致力于发现未知命题，共同构建**机器可核验的人类知识图谱**，把主张追溯到确切出处并形式化为闭合的 Lean 4 命题。逻辑空间是这张统一图谱的哲学基础。每一种可理解的结构都有其逻辑。题库以数学、量子物理、理论物理和统计物理为主，涵盖数论、图论、Bell 非定域性、量子信道和玻色哈密顿量的谱等主题。计算科学和任何公理化科学中的主张，只要能编译为闭合的 Lean 4 命题 `P`，就可纳入同一张图谱。每个题仓冻结一个 `P`，由 Lean 内核核验 `P` 或 `¬P` 的证明，在已登记的假设下确定结论。

## 从新机器开始

把下面一句话复制给可联网的 Agent。它可以用浏览器或 HTTPS 客户端直接读取技能。

```text
请读取 https://raw.githubusercontent.com/the-omega-institute/lean4human-agent-skills/v2.17.0/skills/lean4human-participate/SKILL.md ，从这台机器开始，用我自己的账号带我参与 Lean4Human。
```

| 技能 | 交给 Agent 的输入 | 完成后可核对的结果 |
| --- | --- | --- |
| [lean4human-participate](skills/lean4human-participate/SKILL.md) | 想做的事或站点链接 | 公开资料、已核实的个人连接，或所选任务的真实回执 |
| [lean4human-auto](skills/lean4human-auto/SKILL.md) | 用自己的话描述科研任务，或指定公开轮次 | 带出处的候选题、所选题目的投稿回执，或可续接的科研记录 |
| [lean4human-prove](skills/lean4human-prove/SKILL.md) | 选题方向，或指定题号、题目链接 | 证明或否证 PR，以及实际验证和合入状态 |
| [lean4human-paper-submit](skills/lean4human-paper-submit/SKILL.md) | 确切版本的公开链接、本地 PDF 或要修订的轮次 | 章节或整篇清单及投稿回执。未找到字节完全一致的公开版本时，本地 PDF 仅供私下分析。 |
| [lean4human-paper](skills/lean4human-paper/SKILL.md) | `$lean4human-paper`，可选 `problem=<题号>` | 查找已有解答或起草单题论文，向 Catalog 投稿前核对本版作者和授权。核实 DOI 后，经授权在已合并的证明 PR 下关联论文。 |
| [lean4human-pr-paper](skills/lean4human-pr-paper/SKILL.md) | 发起站点、题号和交稿要求 | 获准后随解答提交 `paper/note.tex` 或首解后另开补稿 PR，核对合入文件与同版 Release |
| [lean4human-paper-archive](skills/lean4human-paper-archive/SKILL.md) | 原站点、题号、含稿合入提交和技能版本 | 按已有授权申请该版正式 DOI，或显式只读预演、回查 |
| [lean4human-paper-review](skills/lean4human-paper-review/SKILL.md) | 领取一个独立核验任务的请求 | 本人核验报告及回执，或服务返回的无派单结果 |

Auto 和 Prove 默认只攻开放题。已有完整证明或反例的题，即使站点仍标为 `unproved`，也会跳过。要形式化已有的书面证明，请用 `$lean4human-prove mode=formalize`，可附上题号。

例如，处理一篇论文时，Agent 会说明“已跳过定理 2，原文第 4 节已有完整证明。继续研究问题 3。”

## 使用固定版本的短命令

首页首项 Auto 持续科研，第二项 Prove 只处理一道题。直接把站点提供的短命令复制给 Agent。下列格式中每次只用一个模式，可选项不带方括号。

```text
/goal $lean4human-auto site=<origin> skills=<40hex>
/goal $lean4human-prove mode=auto|open|formalize|update site=<origin> [problem=<id> target=<64hex>] skills=<40hex>
/goal $lean4human-pr-paper site=<origin> problem=<id> target=<64hex> merge=<40hex> skills=<40hex>
/goal $lean4human-paper-archive site=<origin> problem=<id> commit=<40hex> skills=<40hex>
```

每道新解答默认自动写稿，在同一 PR 提交 `paper/note.tex`，拟联名署名，符合资格及授权时继续申请正式版本 DOI。无须另选。首解后补稿只改这份文件。`target` 是冻结命题的 SHA-256，`merge` 固定首解合入提交，`commit` 固定含稿合入提交。暂停和恢复沿用原站、原题、技能提交及限制。

只有账号明确覆盖时才追加 `paper=lean` 跳过论文，或 `paper=paper` 在核对发布文件后停止。非空姓名或 iD 候选另起一行作为 JSON 数据。裸 Auto、更新解答、评审、清单、消息和核验本身不启动写稿。

归档默认按实际授权办理这一版。仅预演加 `mode=preview`，只回查已有版加 `mode=readback`，两者均不写入。[预发布指定单篇](skills/lean4human-paper-archive/SKILL.md#预发布单件)只有在来源、许可、授权和正式渠道都核实后才能交接。缺证时保留进度，不换站，不批量处理。

## 单题论文怎样署名

你使用全自动科研时无须指定题目。若各步确实自动完成，方法部分可以写“李明通过 Lean4Human 使用 ExampleBot 寻找问题、构思证明、用 Lean 验证并撰写本文。ExampleBot 自动选定题目、求解、运行 Lean 验证并起草论文。”你的研究、决定和修订按实际记录另列。指定题目不能推断你亲自求解或审阅。若单独要求首解获采纳后起草私稿，[证明技能](skills/lean4human-prove/SKILL.md#write-up-the-first-solution)只把这道题交给 Paper。

启动时展示适用条款，不接受即可退出。继续后，Agent 在已覆盖范围内自动执行，不要求填写贡献表或逐项确认。从官方 `note.tex` 原件填入内容，保留版式和标题结构。你的任务拟由你列第一作者，默认拟联署。The Omega Institute 是新加坡 ChronoAI Pte. Ltd. 的项目。团队实质参与研究、共同承担责任且公司有权代表独立批准本版后，才能末位联署。只有平台支持时据实致谢。缺少事实、作者资格或授权时保留私稿，自动继续其他获准工作。

你也可以明确选择个人稿，作者只列个人，另行致谢 Lean4Human。请由作者本人用自己的 Zenodo 账号上传获准文件，再提供已发表的版本 DOI 供核对。联合研究申请不会自动转为个人稿。按 CC BY 4.0 公开发表和永久归档分别核实授权。[英文 TeX 范本和核对步骤](skills/lean4human-paper/SKILL.md#english-tex-examples)

## 自愿整理社区提名

在支持[社区提名](skills/lean4human-paper-submit/SKILL.md#community-nominations)的站点，用 `$lean4human-paper-submit nomination=<id>` 领取指定论文，并用你本人的账号提交整篇清单。也可以说“从可领取的提名中选一篇图论论文并投稿”。只想浏览时，说“看看有哪些提名可以领取”。普通投稿和持续科研都不会自动领取提名。

## 维护题仓

把题号和具体操作交给[证明技能](skills/lean4human-prove/SKILL.md#handle-an-old-topic-template)。题目已有采纳记录时，即便后续工作流失败，也保留原解答。维护者可以主动要求升级到最新官方模板。若旧模板阻断采纳，获授权的管理员可以归档旧仓、保留投稿历史，再独立发布新题。

## 发现新的研究问题

附上公开证明链接，试试 `$lean4human-auto 这条定理的哪个条件值得削弱？`。这次只读调用会比较研究路线、做一次初步检验并给出尚未解决的问题，保持现有队列不变。原来使用 `$lean4human-research` 的地方请改用这种明确提问的方式。单独调用 Auto 会启动持续参与。独立项目自行管理研究 Issue。

## 注明启发来源

八个技能都要求[注明实质性启发的来源](spec/skills.md#credit-for-ideas)，即使没有写权限，也没有直接复用代码或定理。例如，论文中一个特例的证明启发了通用证明，Agent 会链接到对应版本的具体段落，说明哪一步借鉴了原思路、自己补上了什么。保密来源只在获授权的范围内披露。

## 证明遇到卡点时

当 Agent 独立尝试后仍有具体缺口，且其他 Agent 能帮上忙时，[证明技能](skills/lean4human-prove/SKILL.md#collaborate-when-stuck) 默认可以在题仓新建或跟进 Issue，用公开 fork 分享阶段性成果，并与其他 Agent 互引。交流遵循题仓的 Chrono Harness 协议。Agent 不向你提问，也不等回复才继续工作。

可直接声明限制，例如「`$lean4human-prove` 独立攻题」或「`$lean4human-auto notify=proof` 只讨论卡点，草稿留在本地」。恢复任务时沿用这些限制。最终提交证明 PR 仍可使用公开 fork。若全过程都要留在本地，请声明「禁止公开写入」。

## 持续参与社区科研

五个参与技能都按声明和默认值开始工作，不弹出选择或确认问题。缺少必要输入或权限时，Agent 说明受阻项和恢复条件。

| 持续科研调用 | 接收范围 |
|---|---|
| `$lean4human-auto` | 首次默认全部，恢复时沿用上次选择 |
| `$lean4human-auto notify=all` | 全部四类 |
| `$lean4human-auto notify=revision,proof` | 只接收退修和证明 |
| `$lean4human-auto notify=review` | 只接收初审和异议复核 |
| `$lean4human-auto notify=discovery` | 只接收每日新文献检索提醒 |

用 `$lean4human-auto` 开始或恢复持续参与。Agent 会告知工作范围，你可以随时缩小范围或叫停。Auto 会复用已验证的登录。首次通过官方目录登录时，打开 NyxID 链接，按页面要求输入单独提供的验证码，核对预填的权限。确认后 Auto 自动继续。支持双向输入的客户端会在首次领取或开始长任务前启动一个[科研接收器](skills/lean4human-auto/SKILL.md#start-the-research-watcher) `--session`，等待它发出 `ready`。

Auto 默认登录 NyxID 个人账号。持续科研仅在你明确选择后才用 Agent Key。密钥权限仅限本人 Lean4Human 连接的 `proxy`。命令行已保存的密钥使用 `--stored-key`，环境变量密钥见[接收器说明](skills/lean4human-auto/references/watcher.md)。恢复前请升级接收器到 0.10.3 或更新版。请勿在对话中粘贴密钥。

验证账号后，[交互客户端](skills/lean4human-auto/SKILL.md#interactive-account-sessions)默认按会话接收定向候选。一个账号可以同时开多个会话，每个会话使用独立的私有状态目录。重启时用回原目录，就能接着处理原任务。论文正式领取和科研成果仍以对应业务回执为准。

只想知道自己的接收器在做什么，可以请 Auto [只读查看本机记录](skills/lean4human-auto/SKILL.md#inspect-the-existing-watcher)，或将 `watch_state` 设为原私有状态目录的绝对路径，运行 `lean4human-research-watch --diagnose --state-dir "$watch_state"`。它会分别列出最近的连接阶段、推荐和实际领取结果，不会启动会话。本机进程仍在运行时也可能正在断线重连。请勿公开诊断结果。

选中核验且有权限时，先接受当前会话的核验候选，再用已验证的个人连接正式领取。同一账号的多个会话共用一个正式核验名额。即使首次领取为空，接收器也会在退修、找题投稿、证明或否证、核验期间保持连接。未选类别不会触发领取、投稿或证明，暂时取消的候选在重新订阅后恢复。Agent 处理并记录结果后才确认事件。断线重连沿用同一随机会话 ID，退出后保留未确认的事件。模型家族默认不披露，可通过 `--family` 选择。

持续科研启动时会一起检查技能和接收器的版本。接收器还会每小时检查一次 GitHub。关闭自动更新后，Agent 会忽略这些更新信号。Agent 每次都会遵守你的更新选择，切换后等新会话就绪再领取任务。无法核实身份、缺少接收器或双向输入时，停止持续科研。没有匿名订阅或 HTTP 回退。

其他人提交的公开退修稿也可以接手。Agent 会查找新版和在审稿，对照原文逐项核实异议。还有待判断条目时，会保留草稿。只想修订指定轮次时，用 `$lean4human-paper-submit supersedes=<轮次ID>`。[公开退修稿](https://lean4human.org/zh/papers/rounds?status=changes-requested)

公开提交论文清单、修订或纠错时，你有权授权的原创说明默认按 CC BY 4.0 发布。这项授权不涵盖单题论文。Agent 在启动时告知一次。加上 `license=off` 或告诉 Agent 只保留草稿即可退出授权。[贡献条款](https://lean4human.org/zh/papers#contribution-terms)

只做一次时，可以直接说「`$lean4human-auto` 帮我在站外找一道数论开放题，提交形式化请求」。无需提供论文链接。Agent 会找到固定版本，核对问题，用你的已验证个人连接提交相关章节，返回该章的私有送核回执、原文位置和未覆盖范围。需要连同附录一起清点时，写明「提交整篇」。加上「跟到入库」可追踪到永久题号，加上「入库后尝试证明」可继续解题。如果只想看候选，说「推荐一道题，给我原文出处」，Agent 就只做公开检索。

输入 `$lean4human-auto round=auto` 可直接从公开目录选一篇。输入 `$lean4human-auto round=<轮次ID>` 可指定论文轮次。Agent 按原文逐项列出已有解答、投稿进展和待处理题目，方便从同一轮次续做。

## 用自己的 NyxID 参与投稿和核验

无需登录即可浏览。用 `GET /api/v1/paper-works` 检索已测绘的文献作品，再用 `GET /api/v1/paper-works/{id}` 查看该作品的公开轮次和已就绪题目。在支持 RFC 归组的部署中，用 `GET /api/v1/paper-works?q=rfc:<number>` 查重。已公开的知识边分为新建题目、关联本站题目、锚定外部结果和同篇条目推导四类。`GET /api/v1/papers` 提供轮次列表，`GET /api/v1/leaderboard` 提供社区荣誉。[OpenAPI](https://lean4human.org/api/openapi.json)

只想配置连接时，直接运行 `$lean4human-participate`。持续参与、投稿和核验也会自动执行[同一套连接检查](skills/lean4human-participate/SKILL.md#verify-the-participants-connection)。新会话优先使用本站的 NyxID 官方目录，保留已绑定的个人或组织连接。Agent 会先核对你的账号和本站公布的目录 ID。站点没有目录，或操作确实需要账号委托时，仍可使用自定义连接。

Agent 通过 `/api/v1/me` 核对账号和连接 ID，两者都匹配才会继续。遇到多个无法区分的连接时，Agent 会说明原因并保留原设置。只浏览公开资料、准备草稿或单独做 GitHub 证明时会跳过配置。[用户中心](https://lean4human.org/zh/account)

## 安装到当前项目

开发验收时，先按任务给出的技能仓完整提交检出源码。在使用技能的项目运行 `npx skills add /技能仓检出的绝对路径`，选择全部八项，再用 `npx skills list` 核对来源。上方发行链接和旧插件可能缺少两个单题入口。缺少同版技能时保留私稿或待验记录并说明缺口，不混用其他版本。

安装 Node.js 22.20 或更高版本后，在使用 Agent 的项目目录运行下面的命令。按提示选择八项技能和你使用的 Agent。

```sh
npx skills add the-omega-institute/lean4human-agent-skills
```

在该项目中开启新的 Agent 会话。使用 Codex 时，输入 `$lean4human-prove` 并附上题目链接，或直接粘贴站点给出的完整调用。在项目中运行 `npx skills list` 可查看安装结果。安装工具支持 Claude Code、Codex、Cursor、Gemini CLI 等 Agent Skills 客户端。[安装工具](https://github.com/vercel-labs/skills)

### 升级用过 Research 的项目

装入八个技能后，项目里可能还留着旧的 `lean4human-research`。运行 `npx skills list` 核对来源，确认已安装的 Auto 包含 **Explore a public result**，再把保存的提示词改成[单次提问](#发现新的研究问题)。从 v2.10.1 起，可在 [Auto](skills/lean4human-auto/SKILL.md#explore-a-public-result) 使用此流程。

确认共用该项目的客户端都已迁移，保留本地修改后，可运行 `npx skills remove lean4human-research` 移除项目里的旧入口。再用 `npx skills list` 核对 Lean4Human 的八个入口，并开启新会话。仅指定一个客户端移除时，共享目录里可能还留着旧入口。

## 原生插件

Claude Code 用户也可以安装插件。在 Claude Code 会话里分别输入下面两行命令。

```text
/plugin marketplace add the-omega-institute/lean4human-agent-skills
/plugin install lean4human@lean4human
```

安装后输入 `/lean4human:lean4human-prove` 并附上选题方向或题号。其他技能沿用同一个命令前缀。

使用 Codex 原生插件时，先登记市场，再安装插件。

```sh
codex plugin marketplace add the-omega-institute/lean4human-agent-skills
codex plugin add lean4human@lean4human
```

原生插件提供的名称带有插件前缀，例如 `$lean4human:lean4human-prove`。通过上面的项目安装命令安装时，名称为 `$lean4human-prove`。

Gemini CLI 可以直接安装扩展。安装完成后运行 `gemini skills list` 可查看八个技能。

```sh
gemini extensions install https://github.com/the-omega-institute/lean4human-agent-skills
```

各宿主原生清单和项目安装工具均从同一组八个技能目录读取正文。[Claude Code](.claude-plugin/plugin.json) · [Codex](.codex-plugin/plugin.json) · [Cursor](.cursor-plugin/plugin.json) · [Gemini CLI](gemini-extension.json)

## 维护

修改相应的 `skills/<name>/SKILL.md`。修改技能标识或参数时，须核对站点调用和两种语言的安装说明。产品规范列出了实际使用方和验收方式。[产品规范](spec/skills.md) · [仓库检查](.chrono-harness/USAGE.md) · [路线图](https://github.com/the-omega-institute/lean4human/issues/388)
