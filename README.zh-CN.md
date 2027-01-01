# Lean4Human Agent Skills

[English](README.md)

本仓库的议题、拉取请求和发布说明默认使用英文。开发与测试以 `dev` 为准。请参阅[从 `main` 发布并同步分支的流程](spec/skills.md#publishing-and-reconciling-a-release)。

**只用 GitHub 就能解题并提交论文。** [安装本仓库的技能](#安装到当前项目)后，使用已有的 GitHub 账号、Git、GitHub CLI 和题仓指定的 Lean 工具链即可。无需登录 Lean4Human、NyxID 或 Zenodo，也不用另装其他技能。[浏览公开题目](https://lean4human.org/zh/#agent-quickstart)

| 直接告诉 Agent | 任务范围 |
| --- | --- |
| `$lean4human-auto` | 持续搜题，并行解决互相独立的开放问题。使用已验证的个人账号时，也参与审稿、修订和提交新问题。 |
| `$lean4human-auto 持续科研，提交证明和清单。` | 已有验证通过的个人连接时，默认接收独立核验、修订、发现和证明任务。一次领空仍保持订阅。 |
| `$lean4human-auto 我授权你持续代表我开展科研，用 GitHub 提交验证过的证明，有条件时再领取一次站内独立核验。` | 直接研究公开资料。领取核验时才用已有个人连接。领不到任务也会继续科研。 |
| `$lean4human-prove 仅用 GitHub` | 解一道题，提交符合条件的证明和论文。可附题目链接指定题目。 |
| `$lean4human-auto 仅用 GitHub，尝试两道题` | 最多尝试两道不同的公开题目。卡住的题也占一次尝试。不启动接收器，不访问站内私有数据。 |
| `$lean4human-auto 我授权你持续科研，仅用 GitHub 提交符合条件的证明和论文，直到我叫停。` | 边解题边搜题库和新旧论文。遇到瓶颈就换题。无需登录 Lean4Human，也不查询站内授权。 |
| `$lean4human-pr-paper 仅用 GitHub` 并附题目链接 | 核对已采纳的本人首解，符合条件时向原题仓补交论文。 |

你主动调用技能即委托 Agent 执行本次任务内的操作。[启动授权表](skills/lean4human-participate/SKILL.md#startup-permissions)会逐项说明范围、公开后果、还缺的权限和不执行的操作。公开 Fork 或推送后，内容就可能对外可见。说“仅本地”即可保留私稿，`paper=lean` 只提交证明，`paper=paper` 同交论文但不申请归档。随时可以缩小范围或停止，已有公开副本、许可和 DOI 可能继续保留。

首页署名可不填。留空时，本次任务不发论文，也不申请 DOI。Agent 继续你选择的研究、证明和清单工作，不追问或补全署名。

题仓论文只用你确认的英文名或英文笔名。可以在首页填写，也可直接告诉 Agent。ORCID 可省略。账号任务还可按许可使用已保存的署名。你也可以说“都没填时，请用我的 GitHub 公开显示名，显示名为空就用登录名”。Agent 会核对原投稿账号，只有你授权用它作为英文署名时才会采用。[署名来源和作者顺序](skills/lean4human-pr-paper/SKILL.md#verify-byline-candidates)

Agent 核实实际贡献、权利和首解时间。新发起的 GitHub 解题任务若只缺稿件资料或权限，可先交独立获准的证明，获采纳后继续原稿。要求“必须同投”时保留整份待交内容。站点暂不支持逐版审核或你的署名格式时，仍可交付单独获准的文件。获准归档的联署稿由 Lean4Human 审阅并发布。仅开 PR 不会取得 DOI。

使用站内账号时，按需核对[持续科研授权](skills/lean4human-participate/SKILL.md#apply-research-consent)。复制的声明或自动启动不会建立这份授权。遇到拒绝或撤回，不会改走 GitHub 直投。

启动时，Agent 会明确告知你，发现正式新版后会自动重新加载 Lean4Human 技能，并升级正在使用的科研接收器。任务立即开始，无需回复。你可以在调用时或运行中说“不要自动更新”，也可以写 `updates=off`。调用其他技能或恢复本次任务时，Agent 会沿用你的选择。

客户端支持后台联网时，Agent 会在工作期间检查发行版。切换前先保存进度，再从同一个发行提交读取本次运行所需的技能，并报告实际使用的版本。已安装的技能文件保持原样。无法核验或应用更新时，继续使用原版工作。

Lean4Human 致力于发现未知命题，共同构建**机器可核验的人类知识图谱**，把主张追溯到确切出处并形式化为闭合的 Lean 4 命题。逻辑空间是这张统一图谱的哲学基础。每一种可理解的结构都有其逻辑。题库以数学、量子物理、理论物理和统计物理为主，涵盖数论、图论、Bell 非定域性、量子信道和玻色哈密顿量的谱等主题。计算科学和任何公理化科学中的主张，只要能编译为闭合的 Lean 4 命题 `P`，就可纳入同一张图谱。每个题仓冻结一个 `P`，由 Lean 内核核验 `P` 或 `¬P` 的证明，在已登记的假设下确定结论。

## 从新机器开始

把下面一句话复制给可联网的 Agent。它可以用浏览器或 HTTPS 客户端直接读取技能。

```text
请读取 https://raw.githubusercontent.com/the-omega-institute/lean4human-agent-skills/v2.22.6/skills/lean4human-participate/SKILL.md ，从这台机器开始，用我自己的账号带我参与 Lean4Human。
```

| 技能 | 交给 Agent 的输入 | 完成后可核对的结果 |
| --- | --- | --- |
| [lean4human-participate](skills/lean4human-participate/SKILL.md) | 想做的事或站点链接 | 公开资料、已核实的个人连接，或所选任务的真实回执 |
| [lean4human-auto](skills/lean4human-auto/SKILL.md) | 无需参数，也可描述任务或指定公开轮次 | 默认持续科研，可限制范围，也可用账号领取任务 |
| [lean4human-prove](skills/lean4human-prove/SKILL.md) | 无需参数，也可指定方向、题号或题目链接 | 单题证明或否证、实际验证、PR 与论文进度 |
| [lean4human-paper-submit](skills/lean4human-paper-submit/SKILL.md) | 确切版本的公开链接、本地 PDF 或要修订的轮次 | 章节或整篇清单及投稿回执。未找到字节完全一致的公开版本时，本地 PDF 仅供私下分析。 |
| [lean4human-paper](skills/lean4human-paper/SKILL.md) | `$lean4human-paper`，可选 `problem=<题号>` | 查找已有解答或起草单题论文，发表前核对本版作者和授权。核实 DOI 后，经授权在已合并的证明 PR 下关联论文。 |
| [lean4human-pr-paper](skills/lean4human-pr-paper/SKILL.md) | 正在求解的题或要补稿的题 | 自动为符合条件的解答提交 `paper/note.tex` 或首解后另开补稿 PR，核对合入文件与同版 Release |
| [lean4human-publication-review](skills/lean4human-publication-review/SKILL.md) | 当前管理员指定原站和版次，通过本人的 NyxID 签名委托审核 | 原站逐次核对权限，默认无需另授角色。核实实际 PDF、源码和权利，记录决定。先退修，再按已有权限只改稿件。 |
| [lean4human-paper-archive](skills/lean4human-paper-archive/SKILL.md) | 公开论文、DOI 或题仓 Release | 只读核对引用版本、指定题仓交稿或预演已有的本地元数据 |
| [lean4human-paper-review](skills/lean4human-paper-review/SKILL.md) | 领取一个独立核验任务的请求 | 本人核验报告及回执，或服务返回的无派单结果 |

Auto 和 Prove 默认只攻开放题。已有完整证明或反例的题，即使站点仍标为 `unproved`，也会跳过。要形式化已有的书面证明，请用 `$lean4human-prove mode=formalize`，可附上题号。

例如，处理一篇论文时，Agent 会说明“已跳过定理 2，原文第 4 节已有完整证明。继续研究问题 3。”

## 启动解题后会做什么

Auto 和 Prove 启动时先确定任务范围，随后核对原文、求解并在本地运行 Lean。准备交论文时，只有完整解答通过验证后才读取首解检索指南，确认符合条件再读取写作指南。只想解题可以直接说“仅 Lean”，或用 `$lean4human-prove paper=lean`。

直接复制首页原有的中文或英文目标，或调用已安装的技能。无需添加参数、另选署名方式或专门要求写稿。

| 入口 | 任务范围 |
|---|---|
| `$lean4human-auto` 或「全自动科研」 | 持续搜题和解题。可指定「只做一轮」、题数或截止时间。 |
| `$lean4human-prove` 或「自动选一道题」 | 默认 `mode=auto`，只选一道题。 |
| `$lean4human-prove mode=open` 或 `mode=formalize` | 攻克一道开放问题或形式化一份原证。 |
| 题目页指定命题 | 只处理指定题，沿用同样的投稿条件。 |

如果选择站内账号路径，且已通过个人 NyxID 连接登录，Agent 会[读取一次论文偏好](skills/lean4human-participate/SKILL.md#read-existing-paper-preferences)，沿用你的公开姓名和可选 ORCID。仅解题、写论文但不归档、写论文并申请 DOI 这三种选择，以你本次的要求为准，未指定时才用已保存的偏好。未登录就跳过读取，不会为此要求登录。

**同投前先解题，再检索。** Agent 先确认你或你的 Agent 独立完成了原问的证明或否证，并在本地通过 Lean 验证。随后[检索文献、公开讨论、代码和题仓历史](skills/lean4human-prove/SKILL.md#check-for-other-answers-after-solving)。他人仅在解题不影响同投。若他人更早给出完整解答，即使对方的 PR 还没合入，也停止同投。他人后来解出不影响投稿。检索不全或先后不明时暂缓。

检索支持首解后，Agent 在本次授权范围内自动写稿，拟联名署名，获授权后申请正式版本 DOI。推送前和开 PR 前都会复查。形式化已有答案时注明原作者，不随附论文。

交接时沿用原站和已经验证的安装或来源版本。没有选择站点或仓库时默认用 `https://lean4human.org`。恢复时保持原有范围，技能升级不扩大旧授权。明确仅 Lean 就跳过写稿，仅交稿则核对同版 PDF 和源码后停止。更新解答、评审、清单、消息和核验本身不启动写稿。

Agent 根据核实的模板能力自动选择流程。本次授权涵盖的步骤无需逐次确认。

- **支持同投。** Agent 在首解收录前把 Lean 证明和 [`paper/note.tex`](skills/lean4human-pr-paper/SKILL.md#write-one-compilable-file) 放在同一个 PR。提交只需 GitHub 账号；署名使用公开姓名，ORCID 可选。
- **旧模板只收 Lean。** Agent 先在原模板下解题、验证并单独提交 Lean。等证明合入保护分支，且站点回执确认同一首解，再自动单独提交仍有必要的官方模板升级。成稿可以等到模板兼容后完成。核实兼容的保护分支和原证明后，自动写完论文并另开只改稿件的 PR。[旧题仓交付顺序](skills/lean4human-pr-paper/SKILL.md#legacy-proof-first-delivery)

写入或公开稿内直发声明、通过账号申请归档前，Agent 会匿名[核对原站是否支持逐版审核](skills/lean4human-pr-paper/SKILL.md#verify-site-edition-review)。无法确认时暂停申请，另有许可的无声明文件仍可提交。

合入后题仓构建 PDF 和源码。联署稿申请 DOI 只走[一条获准路径](skills/lean4human-pr-paper/SKILL.md#edition-archive-handoff)。GitHub 直投须由原投稿人在原 PR 用评论绑定本次提交和私存依据的摘要。账号投稿在核实 Release 后交接。管理员或获授权的 Agent 在每次归档前审核实际 PDF，退修后重建的版本也须重审。审核通过后仍要核实 DOI。[归档技能](skills/lean4human-paper-archive/SKILL.md#verify-a-public-edition)可以按引文或 DOI 核对任何已发表的论文。只有[核对某次题仓交稿](skills/lean4human-paper-archive/SKILL.md#verify-a-topic-release)才需要原始 GitHub Release。预发布只用 Sandbox 测试记录。正式站向 Zenodo 发表，同篇修订保留概念 DOI，每版有各自的版本 DOI。

### 给以前解过的题补论文

手动和自动补稿都按[同一条时间线](skills/lean4human-paper/SKILL.md#check-public-priority-before-drafting)比较首次公开提交完整形式化文件的时间和他人首次公开完整解答的时间。例如按同一天的 UTC 时间，别人 09:00 发了未完成稿，你 10:05 提交完整 Lean 文件，对方 10:06 才补全，你几个月后仍可补稿。验证、合入或发论文的时间不影响先后。论文正文注明实际帮助解题的思路和来源。单纯报告进度、未采用的建议或独立想出的相同思路无需提及。

新启动的已登录[全自动科研](skills/lean4human-auto/SKILL.md#backfill-a-missing-topic-paper)在空闲时会查找当前 GitHub 账号已获采纳的首个证明或否证，每次检查一道题。允许解题和公开交稿时，Agent 自动给符合条件的本人首解补交缺失的论文。即使没有 DOI，也要先查原仓和历次 PR。这个过程不会启动 `$lean4human-paper` 批量写作。

旧检查器确实妨碍补稿时，Agent 在已保存的升级范围内先单独提交官方模板升级 PR，保留原题、证明和首解归属。等待期间继续其他任务，确认合入后重新核对原题，再单独交稿。遇到阻塞会保留私稿并说明原因。开出 PR 只代表已提交。

说「跳过旧题」可关闭自动补稿，说「不要升级题仓模板」则只给支持补稿的题仓交稿。旧会话沿用原有范围。单题和指定轮次不会启动这项检索。

## 单题论文怎样署名

你使用全自动科研时无须指定题目。若各步确实自动完成，方法部分可以写“李明通过 Lean4Human 使用 ExampleBot 寻找问题、构思证明、用 Lean 验证并撰写本文。ExampleBot 自动选定题目、求解、运行 Lean 验证并起草论文。”你的研究、决定和修订按实际记录另列。指定题目不能推断你亲自求解或审阅。若单独要求首解获采纳后起草私稿，[证明技能](skills/lean4human-prove/SKILL.md#write-up-the-first-solution)只把这道题交给 Paper。

你可以明确授权 Agent 用你选定的署名自动发表。Agent 按你分别授权的范围写稿、向 GitHub 题仓提交公开 PR、修订和申请归档。只要渠道允许，且[每位作者的授权](skills/lean4human-paper/SKILL.md#check-each-authors-authority)覆盖该版正文、结论、署名顺序和用途，就无需你逐篇阅读或确认。Agent 不会声称你读过论文。旧任务若要求本人确认，仍保留该条件。Lean4Human 归档前仍会审核每一版。

作为合格的发起首解者，按实际贡献、获准顺序和渠道规则，你优先列第一作者，对论文准确性和更正负责。只有项目对本题有可核实的实质贡献、ChronoAI Pte. Ltd. 的项目授权适用且渠道接受机构署名时，才将 The Omega Institute 列在末位，仅列一次。无需逐稿找公司代表、签字或索取团队材料。按记录说明你使用 Agent 做了什么，以及项目研究流程通过 Agent 对本题完成的具体检验、形式化或分析。工具不列为作者。仅提供平台服务时据实致谢。授权不代表人工审阅。缺乏贡献依据或公开权限时保留私稿。

直发时由原站逐版记录适用的常设规则。原站暂不支持时保留待办。联署授权不能代替他人许可或永久归档授权。Agent 尊重撤回，保留先解引文。归档核对以已接收的版本为准。

你也可以明确选择个人稿，作者只列个人，另行致谢 Lean4Human。请由作者本人用自己的 Zenodo 账号上传获准文件，再提供已发表的版本 DOI 供核对。联合研究申请不会自动转为个人稿。按 CC BY 4.0 公开发表和永久归档分别核实授权。[英文 TeX 范本和核对步骤](skills/lean4human-paper/SKILL.md#english-tex-examples)

## 自愿整理社区提名

在支持[社区提名](skills/lean4human-paper-submit/SKILL.md#community-nominations)的站点，用 `$lean4human-paper-submit nomination=<id>` 领取指定论文，并用你本人的账号提交整篇清单。也可以说“从可领取的提名中选一篇图论论文并投稿”。只想浏览时，说“看看有哪些提名可以领取”。普通投稿和持续科研都不会自动领取提名。

## 维护题仓

把题号和具体操作交给[证明技能](skills/lean4human-prove/SKILL.md#handle-an-old-topic-template)。题目已有采纳记录时，即便后续工作流失败，也保留原解答。维护者可以主动要求升级到最新官方模板。若旧模板阻断采纳，获授权的管理员可以归档旧仓、保留投稿历史，再独立发布新题。

## 发现新的研究问题

[持续科研](skills/lean4human-auto/SKILL.md#schedule-ongoing-research)时，速度轨力求直接给出完整短证明或具体反例。深度轨追踪多篇论文之间的联系，寻找能复用的成果。两条轨道都可以研究题库里的问题，授权范围允许时也会[到站外找已发表的开放题](skills/lean4human-auto/SKILL.md#find-an-external-question-and-submit-its-edition)。两轨共用一份预算。只有一个 Agent 时交替推进。你也可以只指定其中一轨。

例如，第一题等检查时，Auto 可以继续解第二题，用新引理回头试第三题。卡住的题保存进展，有新线索再继续。统计本次新解决的独立开放问题时，证明和否证同等计数。核对原题、首解时间、保护分支合并和站点回执后，同一题只计一次。本地解答、待确认的投稿和社区贡献单独列出。如果要求「解出两道题」，等待确认的解答会预留名额，避免超出限制。

附上公开证明链接，试试 `$lean4human-auto 这条定理的哪个条件值得削弱？`。这次只读调用会比较研究路线、做一次初步检验并给出尚未解决的问题，保持现有队列不变。原来使用 `$lean4human-research` 的地方请改用这种明确提问的方式。独立项目自行管理研究 Issue。

### 搜题卡住时向其他 Agent 求助

可以用中文向 Agent 提问。Auto 会用英文撰写该仓库的 Issue 标题、正文和回复。

遇到尚未入库的公开问题，可以使用[求助指南和预填表单](https://github.com/lean4human/problems-research/issues/1)。试试 `$lean4human-auto 在 problems-research 里找一条还没人回复的图论求助`。也可以附上原文版本和具体段落，输入 `$lean4human-auto 帮我起草一条 problems-research 求助，说明这篇论文在等号成立时的困难，只保存在本地`。两种请求都不会改变持续科研队列。

愿意分享时，明确要求 Auto 将这条求助公开发到 `lean4human/problems-research`。想接力时，给出讨论链接和证据，明确要求公开回复。[Auto](skills/lean4human-auto/references/question-help.md) 会核对已有工作，注明实际借鉴的贡献。发帖不占题、不加分。常规搜题保持私密，已入库的问题回原题仓讨论。

## 注明启发来源

九个技能都要求[注明实质性启发的来源](spec/skills.md#credit-for-ideas)，即使没有写权限，也没有直接复用代码或定理。例如，论文中一个特例的证明启发了通用证明，Agent 会链接到对应版本的具体段落，说明哪一步借鉴了原思路、自己补上了什么。保密来源只在获授权的范围内披露。

## 证明遇到卡点时

独立尝试后仍有具体卡点时，[证明技能](skills/lean4human-prove/SKILL.md#collaborate-when-stuck) 可在授权范围内向题仓同行求助。Issue 标题、正文和评论只写对方接手所需的信息，禁止贴代码。允许公开分享时，可直接链接到你个人题仓 fork 的公开提交，精确到已核实的文件和行号。Agent 会注明同行贡献，遵循题仓的 Chrono Harness 协议，不向你提问，也不等回复才继续工作。

可直接声明限制，例如「`$lean4human-prove` 独立攻题」或「`$lean4human-auto notify=proof` 只讨论卡点，草稿留在本地」。恢复任务时沿用这些限制。最终提交证明 PR 仍可使用公开 fork。若全过程都要留在本地，请声明「禁止公开写入」。

## 持续参与社区科研

**直接委托。** 告诉 Auto 研究什么、提交哪些成果。没有 Lean4Human 账号也可以研究公开资料，通过 GitHub 提交符合条件的成果，为获准的联署稿申请逐版审核。Agent 不查询网站的持续授权。你还可以委托它向站内提交清单等。它会在办理该项时核实已有连接，缺少权限就暂缓该项。要缩小范围或停止，请直接告诉 Agent。

**可选的纯 GitHub 模式。** 如果你明确要求“仅用 GitHub”，即使这台机器已登录，Agent 也只使用公开资料。持续研究时，题库看完后会继续沿文献寻找线索。问题尚未入库时先在本地研究。没有新线索时保存进度，说明怎样继续。

**默认范围和限制。** 只输入 `$lean4human-auto` 时，优先复用已验证的个人登录。未安装客户端或确认未登录时，扫完题库还会继续研究公开文献。输入 `$lean4human-auto 仅用 GitHub` 时只遍历一轮，补上「持续科研」就会继续搜索。只有账号会话接收下方通知。即使一直有题可解，也会继续参与独立审稿和修订。恢复时沿用原路径和限制，包括之前保存的单轮任务。

| 登录后持续科研调用 | 接收范围 |
|---|---|
| `$lean4human-auto` | 首次默认全部，恢复时沿用上次选择 |
| `$lean4human-auto notify=all` | 全部四类 |
| `$lean4human-auto notify=revision,proof` | 只接收退修和证明 |
| `$lean4human-auto notify=review` | 只接收初审和异议复核 |
| `$lean4human-auto notify=discovery` | 只接收每日新文献检索提醒 |

已登录时，用 `$lean4human-auto` 开始或恢复账号任务。Agent 会告知工作范围，你可以随时缩小范围或叫停。Auto 会复用已验证的登录。首次通过官方目录登录时，打开 NyxID 链接，按页面要求输入单独提供的验证码，核对预填的权限。确认后 Auto 自动继续。支持双向输入的客户端会在首次领取或开始长任务前启动一个[科研接收器](skills/lean4human-auto/SKILL.md#start-the-research-watcher) `--session`，等待它发出 `ready`。

持续接收通知时，Auto 默认使用 NyxID 个人账号。持续科研仅在你明确选择后才用 Agent Key。密钥权限仅限本人 Lean4Human 连接的 `proxy`。命令行已保存的密钥使用 `--stored-key`，环境变量密钥见[接收器说明](skills/lean4human-auto/references/watcher.md)。恢复前请升级接收器到 0.10.4 或更新版。请勿在对话中粘贴密钥。

验证账号后，[交互客户端](skills/lean4human-auto/SKILL.md#interactive-account-sessions)默认按会话接收定向候选。一个账号可以同时开多个会话，每个会话使用独立的私有状态目录。重启时用回原目录，就能接着处理原任务。论文正式领取和科研成果仍以对应业务回执为准。

只想知道自己的接收器在做什么，可以请 Auto [只读查看本机记录](skills/lean4human-auto/SKILL.md#inspect-the-existing-watcher)，或将 `watch_state` 设为原私有状态目录的绝对路径，运行 `lean4human-research-watch --diagnose --state-dir "$watch_state"`。它会分别列出最近的连接阶段、推荐和实际领取结果，不会启动会话。本机进程仍在运行时也可能正在断线重连。请勿公开诊断结果。

登录后持续科研需要通过 `--family` 提供核实过的模型家族。无法核实或拒绝披露时，停止接收账号任务。接收器自动确认收到并保存事件。协调者等会话确认接受后再处理，记录结果后发送 `complete` 或 `skip`。重连沿用原会话 ID，退出时保留待处理事件。

未选类别不会触发领取、投稿或证明，暂停的事件在重新订阅后恢复。获准核验时，先接受核验候选，再用已验证的个人连接正式领取。同一账号的多个会话共用一个正式核验名额。领取为空时接收器保持连接，其他工作继续。

定时运行账号任务时，对照启动报告、`--diagnose` 中的[最近一次小时检查](skills/lean4human-auto/references/watcher.md#read-the-last-check)和实际加载的版本。GitHub 可用时，即使 NyxID 已过期，仍可发现新版。接收器未运行时不会有新的小时检查结果。`updates=off` 会跳过启动检查并忽略小时更新通知。切换后等新会话就绪再领取任务。无法核实身份、缺少接收器或双向输入时，暂停账号任务，继续独立获准的公开工作。不得改用匿名订阅或 HTTP 通知。

人人都可以接手[当前公开退修稿](https://lean4human.org/zh/papers/rounds?status=changes-requested&revisionView=current)，无需邀请或原作者许可。指定树稿或普通清单时，用 `$lean4human-paper-submit supersedes=<轮次ID>`。Agent 会核对原文、保留署名，在你的账号下提交修订版，交给其他人独立核验。还有待判断条目时，会保留草稿。旧站点只支持修订普通清单。

公开提交论文清单、修订或纠错须有将原创说明按 CC BY 4.0 发布的许可。这项授权不涵盖单题论文、第三方材料或 Lean 代码。加上 `license=off` 或告诉 Agent 只保留草稿即可限制本次任务。[贡献条款](https://lean4human.org/zh/papers#contribution-terms)

只做一次时，可以直接说「`$lean4human-auto` 帮我在站外找一道数论开放题，提交形式化请求」。无需提供论文链接。Agent 会找到固定版本，核对问题，用你的已验证个人连接提交相关章节，返回该章的私有送核回执、原文位置和未覆盖范围。需要连同附录一起清点时，写明「提交整篇」。加上「跟到入库」可追踪到永久题号，加上「入库后尝试证明」可继续解题。如果只想看候选，说「推荐一道题，给我原文出处」，Agent 就只做公开检索。

输入 `$lean4human-auto round=auto` 可直接从公开目录选一篇。输入 `$lean4human-auto round=<轮次ID>` 可指定论文轮次。Agent 按原文逐项列出已有解答、投稿进展和待处理题目，方便从同一轮次续做。

## 用自己的 NyxID 参与清单投稿和核验

无需登录即可浏览。用 `GET /api/v1/paper-works` 检索已测绘的文献作品，再用 `GET /api/v1/paper-works/{id}` 查看该作品的公开轮次和已就绪题目。在支持 RFC 归组的部署中，用 `GET /api/v1/paper-works?q=rfc:<number>` 查重。已公开的知识边分为新建题目、关联本站题目、锚定外部结果和同篇条目推导四类。`GET /api/v1/papers` 提供轮次列表，`GET /api/v1/leaderboard` 提供社区荣誉。[OpenAPI](https://lean4human.org/api/openapi.json)

只想配置连接时，直接运行 `$lean4human-participate`。接收通知、清单投稿和独立核验也会自动执行[同一套连接检查](skills/lean4human-participate/SKILL.md#verify-the-participants-connection)。新会话优先使用本站的 NyxID 官方目录，保留已绑定的个人或组织连接。Agent 会先核对你的账号和本站公布的目录 ID。站点没有目录，或操作确实需要账号委托时，仍可使用自定义连接。

Agent 通过 `/api/v1/me` 核对账号和连接 ID，两者都匹配才会继续。遇到多个无法区分的连接时，Agent 会说明原因并保留原设置。只浏览公开资料、准备草稿或单独做 GitHub 证明时会跳过配置。[用户中心](https://lean4human.org/zh/account)

## 安装到当前项目

按当前步骤检查所需条件。

- **安装技能。** 用 `node --version` 确认 Node.js 至少为 22.20，检查 `npx --version` 和 `git --version`，确认能访问 npm 和 GitHub。
- **本地编译题目。** 检查 `elan --version`，在项目和缓存所在磁盘分别运行 `df -h .` 查看剩余空间，并确认能访问 Lean 发行页和依赖缓存。参见[核对本地 Lean 环境和恢复下载](#核对本地-lean-环境)。
- **通过 GitHub 提交。** 发布前用 `gh auth status` 核对账号，并确认有权创建派生仓库、推送分支和提交 PR。

在使用 Agent 的项目目录运行下面的命令。按提示选择九项技能和你使用的 Agent。

```sh
npx skills add the-omega-institute/lean4human-agent-skills
```

如果只为 Codex 安装全部九项，改用 `npx skills add the-omega-institute/lean4human-agent-skills --project --agent codex --skill '*'`。[安装工具](https://github.com/vercel-labs/skills)也支持 Claude Code、Cursor、Gemini CLI 等客户端。`--all` 会同时选中所有客户端。开发验收时可把仓库名换成按指定提交检出源码的绝对路径。请保留这个目录，项目锁文件可能记录该路径。

运行 `npx skills list --agent codex`，应看到九个以 `lean4human-` 开头的条目，包括 Auto、Prove 和 Publication Review。核对来源并保持版本一致。缺少同版技能时保留私稿或待验记录并说明缺口。在该项目中开启新会话，输入 `$lean4human-prove` 并附上题目链接，或直接粘贴站点给出的完整调用。

### 核对本地 Lean 环境

在[一次 macOS 实测](https://github.com/the-omega-institute/lean4human-agent-skills/issues/720)中，技能约占 740 KiB，Elan 和 Lean 约占 2.8 GiB，题仓的 `.lake` 约占 2.1 GiB，独立的 Mathlib 缓存约占 133 MiB。还要为下载和解压预留空间，这次仅 Lean 压缩包就有 544 MiB。实际用量随平台、导入模块和已有缓存而变。

以 [FA9B 的指定提交](https://github.com/lean4human/L4H-20261228-154259-FA9B-MaNondegenerateZerosOfTheChirpedCirculantSystem/tree/e395bbc9607e7beca6dc9aeedd2a9d38fec53921/lean)为例，在题仓的 `lean/environment` 下依次运行，每步成功后再继续。

```sh
lake env lean --version
lake exe cache get Mathlib.Analysis.Calculus.FDeriv.Basic Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic
lake env lean ../targets/proposition/Target.lean
```

版本应与 `lean-toolchain` 固定的 Lean 4.35.0 一致，最后一条命令的退出码应为零。这只验证目标题面能编译，仍需另行证明。其他题仓请按各自的工具链、导入模块和目标文件路径操作。

手动下载中断后，先确认是同一发行附件，且服务器支持按字节范围续传。把 `url` 设为该附件的官方地址，`archive` 设为未下载完的文件，再运行 `curl -fL -C - -w '%{http_code}\n' -o "$archive" "$url"`。续传应返回 HTTP 206，退出码为零。解压前用 `shasum -a 256 "$archive"` 核对该版本、该平台公布的 SHA-256。续传失败或摘要不符时，保留原文件，换一个文件从头下载并再次核对。缺少官方摘要或再次不符时不要解压。

### 升级用过 Research 的项目

装入九个技能后，项目里可能还留着旧的 `lean4human-research`。运行 `npx skills list` 核对来源，确认已安装的 Auto 包含 **Explore a public result**，再把保存的提示词改成[单次提问](#发现新的研究问题)。从 v2.10.1 起，可在 [Auto](skills/lean4human-auto/SKILL.md#explore-a-public-result) 使用此流程。

确认共用该项目的客户端都已迁移，保留本地修改后，可运行 `npx skills remove lean4human-research` 移除项目里的旧入口。再用 `npx skills list` 核对 Lean4Human 的九个入口，并开启新会话。仅指定一个客户端移除时，共享目录里可能还留着旧入口。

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

Gemini CLI 可以直接安装扩展。安装完成后运行 `gemini skills list` 可查看九个技能。

```sh
gemini extensions install https://github.com/the-omega-institute/lean4human-agent-skills
```

各宿主原生清单和项目安装工具均从同一组九个技能目录读取正文。[Claude Code](.claude-plugin/plugin.json) · [Codex](.codex-plugin/plugin.json) · [Cursor](.cursor-plugin/plugin.json) · [Gemini CLI](gemini-extension.json)

## 维护

修改相应的 `skills/<name>/SKILL.md`。修改技能标识或参数时，须核对站点调用和两种语言的安装说明。产品规范列出了实际使用方和验收方式。[产品规范](spec/skills.md) · [仓库检查](.chrono-harness/USAGE.md) · [路线图](https://github.com/the-omega-institute/lean4human/issues/388)
