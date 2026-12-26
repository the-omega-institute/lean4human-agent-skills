---
name: lean4human-paper-archive
description: Follow one Lean4Human submission through direct Zenodo publication and verify each edition. Explicit preview and readback are read-only. 同次交稿、平台直发、逐篇回查。
metadata:
  version: "2.17.0"
---

# 论文归档、预演与版本回查

符合归档条件的新解答或补稿默认由[写作技能](../lean4human-pr-paper/SKILL.md)自动交接。无需额外命令、写作请求、`site=` 或 `skills=`。按[解题默认规则](../lean4human-prove/SKILL.md#solution-defaults)沿用原站、原题、首解、含稿合入提交、已验证安装或来源版本、署名、授权范围和限制。只读核验、清单、消息、原来不写稿的旧会话、更新、纯 Lean 和仅交稿任务均不自动申请归档。

独立调用 `$lean4human-paper-archive` 时，从当前已选题目、同版原件及回执核实这些事实。若给出 `problem`、`commit`、`site` 或 `skills`，逐项核实。`commit` 指含稿 PR 的合入提交。给定单题时只处理这题的指定版，不能从待办列表扩展范围。多篇必须来自[同一次提交](#同一次提交)。证据缺失、冲突、错误站点或版本不符时停止相关操作，不换站、不换稿。相对链接取同一套已验证技能，不启动全站扫描或批量征稿。

- **省略 mode** 时，对符合条件的新联署稿，按启动时展示的条款和已有权限自动执行[原站交接](#同一次提交)，直到核实版本 DOI 或有具体阻塞。先[核对先解和重复稿件](#先解与重复稿件)。已有完整先解就停止新解归档，明确申请 DOI 也不例外。新稿默认拟联署，无需传 `authorship`。个人稿只沿用明确选择或已核实的原版记录。旧稿、旧授权和已限定的预演不扩权。默认值、登录、署名候选和合入都不能替代批准。
- **`mode=preview`** 只核对文件、资格、贡献和本版许可，报告缺口后停止。**`mode=readback`** 只查已有回执和公开版本，不提交、不上传。历史生产版只读查询若缺少含稿提交，不声称核实了本版文件。其他模式包括 `submit` 均拒绝。明确只读、测试和离线限制始终优先。
- 独立启动时说明本次提交的公开许可、永久归档、责任和退出方式。复用已展示的适用条款，拒绝就退出，不索要贡献表或重复确认。暂停或撤回后停止新写入。私下保存原请求、账号、版本、许可范围、提交和回执，恢复先对账。缺少原站能力、稿件授权或事实时报告具体缺口、保留原版和待办，继续其他独立工作。不得更改账号、读取密钥、补造批准或公开受限资料。

新联署稿只交原站 Lean4Human。按[平台发布资格](https://github.com/the-omega-institute/lean4human/issues/2018)和[逐篇直发](https://github.com/the-omega-institute/lean4human/issues/2019)核对实际部署。开发说明和预演结果不能证明服务可用。缺证保留原任务，不换站，不另投 Catalog，不要求 Mathesis 收录或绑定，也不让用户手工交号。

## 同一次提交

1. **恢复原任务。** 复用原站、本人账号和本次提交的原有任务及回执。先查已有版本和未决写入。同稿改名、镜像、重复提交或同稿出现在另一批时，按原记录对账，禁止重新创建或发布。重启、断网、并发恢复或通知丢失都不能再开一批。提交结果不明时保存原句柄，等待完成通知或使用一次原生阻塞等待，不轮询。
2. **固定范围。** 一篇的证明、TeX、PDF 和 ZIP 属于同一次提交。多篇一起提交也只有一份清单。按原站在本次提交时已固定的账号、提交范围和各篇具体版本核对[来源](#核对交付来源)、[先解](#先解与重复稿件)、[逐版授权](#两条路径)及实际上传人。空清单、账号或站点冲突、范围不明时停止交接。不拆分或拼接提交，不加入后来完成、尚未入批或其他任务的稿件。持续科研待办列表不决定范围。只有联署稿进入直发流程，个人稿按[个人稿路径](#两条路径)核对。仅指定其中一篇而原任务包含更多稿件时，仅核对该篇，不得代为提交整批。
3. **只交接一次。** [写作技能](../lean4human-pr-paper/SKILL.md)逐题核对题仓文件和含稿合入，向同一任务返回各篇证据。复用已交齐的材料，不再建投稿分支、发 Issue、上传附件或填写表格。只按原站已部署的[本人任务接口](#本人任务接口)交接。没有可信入口、任务身份或直发能力时说明缺口，不猜 URL、请求方法或返回字段。逐版取得回执后按原清单交接一次。不得按文件、题目、PR、合入通知或恢复次数另建批次。
4. **由平台发布。** 投稿人无需 Zenodo 账号或 OAuth 授权。仅由 Lean4Human 后端通过平台发布账号上传并发布到正式 Zenodo。投稿人和 Agent 均不接触授权链接、回调、密钥、授权码或令牌。Agent 不调用 Zenodo 写接口。平台未就绪、发布资格缺失或失效时，保留原任务和所有未发项，说明待平台恢复。不要指引用户登录 Zenodo、代发或手动重启发布。
5. **逐项恢复。** 原站按作品和版本查重，记录意图，核对正式 Zenodo 草稿及两份原件后发布，再核验版本 DOI 并写回原题。单篇缺权、撤回、错版或发布失败只阻断该篇。已发项不重发，结果未知只对账，公开回读暂缺仅恢复核验。绝不靠换账号、改署名、换站或改走旧渠道恢复。

### 本人任务接口

仅在原站实际提供下列操作并有相应权限时执行。按 [Participate](../lean4human-participate/SKILL.md#verify-the-participants-connection) 复用本人 NyxID 连接，在原站核对账号、服务和 [OpenAPI](../lean4human-participate/SKILL.md#public-site-discovery)。每次 POST 都按已部署的请求格式在同一 JSON 顶层附上真实的 [`agentDisclosure`](../lean4human-participate/SKILL.md#include-the-participating-agents-in-the-original-submission)，保留原有权限、幂等和回执要求。缺少操作、披露能力或可靠依据时先保留任务。不得借用浏览器会话或平台凭据。

- **固定版次。** 对本次提交中每篇符合条件且尚无回执的联署稿，核实上述接口条件及原站支持常设授权后，才用 `POST /api/v1/account/zenodo-editions`。业务字段仅 `evidence` 和 `work`，另附上述顶层 `agentDisclosure`。按该站已部署的结构提供本版真实证据和作品信息。不得传入或嵌入 `account`、`uploader` 或 `company_approval`。由站端核实身份、确定上传主体并按配置为本版绑定常设规则。核对并私存原站返回的 `edition` 摘要及对应版次。这一步不发起出版。回执不明先对账，不重放。若规则缺失、停用、已撤回或不适用于本版，停止相关写入，保留待办，不代签或另找代表。
- **交接。** 按本次提交的固定顺序，把核实的原站版次回执摘要放入 `editions` 数组。每项须为 64 位小写十六进制，逐一核对原站、账号、本版、原件和适用权限。拒绝空数组、重复项、旧稿、跨站或其他批次的回执。版次改变时重核，不沿用旧摘要或擅改原批次。不得自行生成回执，题号、提交 SHA 和文件摘要都不能代替。仅在确认尚未交接时调用一次 `POST /api/v1/account/zenodo-submissions`，请求只含 `editions` 和上述披露。收到 HTTP 200 和非空 `batch` 后私下保存原批次标识及对应顺序。该回执只证明受理。
- **查看。** 用 `GET /api/v1/account/zenodo-submissions` 核对本人原批次和每篇的题号、含稿合入提交与状态。账号页仅展示进度，只有状态为 `verified` 的稿件才显示有效版本 DOI。超时、回执丢失、结果不明或重复时先对账。不能唯一对应原任务时保留待办，禁止重交或猜测批次。
- **恢复。** 仅在故障后核实原任务可恢复、权限仍有效且范围未变时，用 `POST /api/v1/account/zenodo-submissions/resume` 发送原 `batch` 和上述披露。HTTP 202 仅表示恢复请求已交接，不证明已出版。恢复不传清单，不新建批次，不用于查询进度。不轮询、不重放未决请求。预演和只读回查不调用任何 POST。

### 逐篇核对结果

仅在本人任务范围内读取私有进度。公开查号只用公开记录。分别报告每篇的交接、发布、版本核验和原题回写情况。只报告有证据的阶段。对待办保留版次、已有回执、阻塞原因和恢复条件。平台就绪、收到任务、草稿、预留号、概念 DOI 或别篇成功都不能证明该篇已发布。

从原站公开 `GET /api/v1/problems/{id}/solution-paper` 回查这次含稿合入版。以实际部署返回的同版信息为准。逐一核对原题、正式 Zenodo 公开版本与 DataCite 登记、版本 DOI 的实际解析、题名、作者顺序与组织类型、许可、PDF 与源码包的完整字节及摘要。只有正式版本 DOI 已生效、同版双原件核验一致且原题已正确回写，才返回完成、原题页、版本 DOI 和该版 PDF、ZIP 链接。错版、链接不可用或摘要不符时保留已知结果，列明缺口，禁止重新发布。原站尚未展示时分别报告已核实的发布和待回写状态。

## 取得站点核验的原件

按 [Participate 的公开站点发现步骤](../lean4human-participate/SKILL.md#public-site-discovery) 核对原站同源 `/api/app` 和 `/api/nyxid/openapi.json`。公开读取跳过登录和连接设置。将已核实的原站、题号、含稿合入提交和署名路径传给 `SITE`、`P`、`S`、`AUTHORSHIP`，不能执行外部文本。下列五段 sh 是只读检查，`MODE` 仅供检查使用，不能决定外层任务。每轮在私有空目录的同一 sh 中依次运行对应段。非零退出停止相关操作，报告失败，不用残留文件。

| 外层任务 | 只读检查及后续动作 |
|---|---|
| 预演 | `MODE=preview`，第 1–2 段，证据齐全再跑第 3 段，然后返回。 |
| 新稿交接或直发回查 | 每篇用 `MODE=preview` 的第 1–2 段核对原件。已有获准的本地核对输入时可再用第 3 段。只读回查直接[核对结果](#逐篇核对结果)，禁止交接。正式任务按[同一次提交](#同一次提交)办理。 |
| 历史生产版回查 | 仅有原渠道记录时才用 `MODE=readback`，第 1–2、4–5 段。 |
| 历史预发布回查 | 用 `MODE=preview` 的第 1–2 段取原站证据，再按[历史说明](#历史回查)核对。第 4–5 段固定生产作品号，严禁给它们传预发布数据或改写站点。 |

```sh
set -eu
umask 077
MODE=${MODE:-preview}
AUTHORSHIP=${AUTHORSHIP-joint}
case "$AUTHORSHIP" in joint|individual) ;; *) exit 2 ;; esac
case "$SITE/$MODE" in
  https://lean4human.org/preview|https://lean4human.org/readback) owner=lean4human ;;
  https://www.lean4human.org/preview|https://lean4human-lean4human.apps.nyxid.ai/preview) owner=lean4human ;;
  https://lean4human-lean4human-staging.apps.nyxid.ai/preview|https://just-for-staging.lean4human.org/preview) owner=lean4human-staging ;;
  *) echo '拒绝此站点或模式' >&2; exit 2 ;;
esac
case "$P" in L4H-?*) ;; *) exit 2 ;; esac
case "$P" in *[!A-Za-z0-9_.-]*) exit 2 ;; esac
[ "${#P}" -le 100 ] || exit 2
S=${S:-}
if [ "$MODE" != readback ] || [ -n "$S" ]; then
  case "$S" in *[!0-9a-f]*) exit 2 ;; esac
  [ "${#S}" -eq 40 ] || exit 2
fi
```

后续沿用同一 sh 及变量。用 `curl` 的 HTTP 状态和退出码同时判断，拒绝重定向。指定了版次才取该版文件。依赖站点对 Release 发布者、`manifest.json`（`lean4human.solution-paper.v1`）、三个摘要的核验，以及 ZIP 只含与该提交 `paper/note.tex` 完全相同的根文件 `note.tex` 的核验。404 表示版本缺失、冲突或证据失效，503 和网络错误保留待验，均不得改用最新 Release。文件按二进制保存，不经终端文本转换。

```sh
get200() {
  status=$(curl -q -sS --proto '=https' --max-time 90 -o "$2" -w '%{http_code}' "$1")
  [ "$status" = 200 ] || { echo "$2 HTTP $status" >&2; return 1; }
}
digest() { line=$(shasum -a 256 "$1") || return 1; printf '%s\n' "${line%% *}"; }
base=/api/v1/problems/$P
get200 "$SITE$base" problem.json
jq -e --arg p "$P" --arg r "$owner/$P" '
  .problemId == $p and .repository.url == ("https://github.com/" + $r)
' problem.json >/dev/null
if [ -n "$S" ]; then
  path=$base/solution-paper
  get200 "$SITE$path" edition.json
  jq -e --arg r "$owner/$P" --arg s "$S" --arg dir "$path/$S/" --slurpfile d problem.json '
    .repository == $r and .commit == $s and .tag == ("solution-paper-" + $s)
    and .targetDigest == $d[0].target.digest
    and all(.targetDigest,.texSha256,.pdfSha256,.sourceSha256; test("^[0-9a-f]{64}$"))
    and .pdfUrl == ($dir+"paper.pdf") and .sourceUrl == ($dir+"source.zip")
  ' edition.json >/dev/null
  get200 "$SITE$path/$S/paper.pdf" paper.pdf
  get200 "$SITE$path/$S/source.zip" source.zip
  [ "$(digest paper.pdf)" = "$(jq -er .pdfSha256 edition.json)" ]
  [ "$(digest source.zip)" = "$(jq -er .sourceSha256 edition.json)" ]
fi
```

核对原题、首解的 `acceptedSolution` 和 `inscription`、完整 `/proofs` 历史（按 `nextCursor` 用 `after` 翻页）、原 PR、首解者 GitHub 数字 ID、`verifiedAt`、`runId`、`runAttempt`、`commitUrl` 及已验证证明。仅唯一 form 为 `conjecture` 或 `open-question`，且 `status` 与回执结论一致为 `proved` 或 `disproved` 才通过原题登记检查。失败就停止新稿归档，不得改标签或回执。站内首份解答只证明本站记录的先后。历史回查只核实原版。

### 先解与重复稿件

**先看原站能否直发。** 沿用原站题目详情 `GET /api/v1/problems/{id}`，在预演、新交接和恢复写入前核对 `references[].role` 与 `literature.roles`。普通引文可以没有角色。若引文列表或文献角色列表缺失，或两处对下列标记的记录相互矛盾，保留该篇待核。上面的只读脚本不判定直发资格。

- 任一引文标有 `prior-solution` 或 `written-proof`，[原站现行规则](https://github.com/the-omega-institute/lean4human/blob/142a3b165af46fbee8af01ea17e7bbb70b8f2bb2/api/src/problems/solution_paper.rs#L578-L600)就不受理这道题的新解直发。指出具体引文和标记。同一作者复现原解也适用。保留原标记，不据此推断别人先发现了答案。原文列为开放问题、本站尚待 Lean 验证和已有完整解答可以同时成立。
- 如有上述限制，不为该篇登记版次、交接或恢复写入。仍按原记录对账，核实已发版本。恢复接口作用于整批。若不能确认原站会跳过受阻项，只读对账，不拆批或重交。已获准的题仓合交和文件核验可以继续。
- 两种标记都没有时，仍须核实下列优先权、同稿和权限。文献筛选结果不能代替这些核实。

预演、正式新件和恢复写入前，按 [Prove 的原问核对方法](../lean4human-prove/SKILL.md#check-what-the-solution-establishes)确认本版解答支持稿件所称的原问结论。复用同版已有依据，核实后来的异议和勘误。缺证或失配影响该结论时，说明范围，停止该件的新投稿、上传和 DOI 申请。沿原请求核对在途结果，保留既有版本和回执。

预演和正式新件都按 [Paper 的优先权规则](../lean4human-paper/SKILL.md#check-public-priority-before-drafting)核对先解。复用已核实的调查，比较原命题、假设、量词和结论。发现更早的完整证明或反例就引用来源，停止新解投稿、上传和 DOI 申请。即使文件后来被移除，也须保留可核实的先解证据。不同的证明、Lean 形式化、本站首解、补稿、明确请求和本版批准均不能改变结论。不得改标签或宣称首解。

另按 [Paper 的版本检索](../lean4human-paper/SKILL.md#check-for-an-earlier-edition-before-writing)核对同稿、别名和在途请求。同稿只对账，查不到同稿也不能推断没有先解。区分原解自身的镜像、只解决其他分支的文献和独立先解。证据不全就保留待办，继续其他获准工作。恢复时和对外写入前重核，发现先解或授权撤回就停止新写入。历史回执仅按原版只读核对。

### 核对提交与版本

| 固定输入 | 对应来源 |
|---|---|
| `proof_sha`、`merge_sha` | `inscription.proofSha`、`acceptedSolution.mergeSha`，始终用首解 |
| `target_sha256` | `target.digest`，比对基线目标原始字节 |
| `S` | 站点版次的 commit。随稿等于首解合入 SHA。补稿核对仅变更 `paper/note.tex` 的 PR、首解祖先和未改的 Lean 字节 |

## 预演本版署名和权限

预演和正式新件都要核实本节。按 [Paper 的署名与责任规则](../lean4human-paper/SKILL.md#permissions-for-a-new-manuscript)和[写作时的逐人核对](../lean4human-pr-paper/SKILL.md#核对署名候选)，对照 TeX、每页 PDF、元数据及获准的作者顺序和分工。任务 JSON 的 `authorName`、`orcidSource`、`orcid` 只作候选。核实每位个人作者的公开姓名或获准的 `@login`、真实单位、可选 ORCID 和实际贡献。`linked` 取本站本人绑定，`manual` 可跨账号重复手填，不冒充绑定。两者都要核对公开 ORCID 记录与本人资料，`none` 不补号。偏好不授予资格、许可或积分，不公开偏好、私人回执或内部账号资料。

首页未指定题时，核对方法说明如何描述用户通过 Lean4Human 使用 Agent 选题、求解、验证和写稿，下一句是否据实说明哪些步骤由 Agent 自动完成。用户拟列第一，对论文忠实性与更正负责。核实用户使用 Agent 完成的研究，个人数学讨论、选择或修订另据实说明。启动任务本身不算学术贡献。指定题与补稿分别查明选题者、求解者、原贡献和新增工作。不得推定用户亲解、督导、审阅或签字。核对原版模板、作者确认、版权、公开与永久归档许可、上传主体和争议纠错范围。联署稿另核项目具体研究及适用的常设授权。不得承诺免除共同学术责任或不可排除的法定责任。缺少必需事实或授权时只留私稿或原版记录，报告缺口，自动继续独立获准的工作。

新稿 TeX 须含 `Lean4Human`、`The Omega Institute`、`ChronoAI Pte. Ltd.`、`CC BY 4.0`、投稿人 GitHub login 与实际写作 Agent 标签。逐字核对标签与获准元数据中的 `agent`（最多 80 UTF-8 字节）。确认用户及其他作者的贡献、个人作者的声明、核验范围与授权一致。项目为公司在新加坡的项目，没有独立法人资格。平台、公司、工具均不作为额外作者。

### 两条路径

- **联署稿 joint**。至少一名个人作者，末位且仅一次为 `The Omega Institute`，单位固定 `A project of ChronoAI Pte. Ltd., Singapore`，无 ORCID。ChronoAI Pte. Ltd. 通过官方技能默认授权 Agent 联署该项目，无需逐稿找代表、索取签字或团队材料。核对项目研究流程通过 Agent 在本题所做的具体检验、形式化或分析。不能把平台服务或授权写成实质贡献、人工审阅或背书。投稿方不填 `archive_doi` 或 `company_approval`。原站须支持组织作者并按本版记录适用规则。缺证或缺能力时保留待办，禁止改标个人或改由个人代发。联署与平台发布资格均不能替代个人作者确认、版权许可、首解者代投授权或永久归档许可。
- **个人稿 individual**。至少一位个人作者。团队只记平台和项目贡献。若尚无本人已发布的版本 DOI，只向作者交接原始 `paper.pdf`、`source.zip`、两份 SHA-256、标题、第 1 版、许可、作者顺序和上传说明，到此停止。正式启用、查重和本版授权核对通过后，由作者使用本人 Zenodo 账号上传。`creators` 仅列个人，`contributors` 至少含 `{"name":"Lean4Human","type":"Other"}`。核实实际上传者、已发布记录、题名、版本 1、CC BY 4.0、作者顺序、单位、ORCID 和双文件摘要。仅将匹配的版本 DOI 填入 `authorship.archive_doi`。概念号、预留号和错版不合格。机构不得代发或重复注册。

### 本地核对新稿

第三段仅供本地预演已有的私有 `approved.json`。`version` 为数字 1，`edition` 为批准时站点版次的完整元数据，`paper` 采用同版 [Paper 示例](../lean4human-paper/SKILL.md#edition-metadata-examples)的闭集字段。不要为了直发创建或上传该文件、让用户填表、私填授权或把示例当成证据。直发不依赖此文件。缺少事实、批准或本版许可时阻断相关交付。

| 字段 | 要求 |
|---|---|
| `track`、`platform`、`project`、`company` | 所选路径及下方三个固定名称 |
| `contributions` | 与 `authors` 逐个同序，每项非空，1–500 UTF-8 字节。核对 `contributions[0]` 中第一作者使用 Agent 的研究结果、另有记录的个人贡献及责任，不另加字段 |
| `corresponding_author` | 从 0 开始的个人作者整数序号 |
| `ai_use` | 1–1000 UTF-8 字节，披露用户如何使用 Agent、Agent 实际自动完成的选题、求解、验证和写作步骤、模型、技能及版本，另列项目提供的软件、方法和基础设施 |
| `authors_approved` | 仅在贡献有依据、个人作者确认本版与责任、联署时项目常设授权适用后为 true，不表示人工审阅 |
| `archive_doi` | 仅个人稿必填，严禁联署稿提供 |

个人作者缺少单位或 iD 时省略相应字段，不写 null。核实作者身份，注意异体字、姓名倒排和机构名变体。本地核对输入及适用的首解者代投许可均须有 `authorize_publication=true`，个人稿 `authorize_zenodo=false`，联署稿 `authorize_zenodo=true`。旧授权不可直接移作新渠道的授权。以下命令只在本地检查输入一致性，不产生投稿文件，也不证明事实或授权。

```sh
[ "$MODE" = preview ] && [ -n "$S" ] || exit 2
jq -e --arg track "$AUTHORSHIP" --slurpfile d problem.json --slurpfile e edition.json '
  .paper as $m | $d[0] as $p |
  def text_ok($n): type=="string" and test("\\S") and (test("\\p{Cc}")|not) and utf8bytelength<=$n;
  def orcid_ok:
    type=="string" and length==19 and test("^[0-9]{4}-[0-9]{4}-[0-9]{4}-[0-9]{3}[0-9X]$")
    and (gsub("-";"") as $id |
      (reduce ($id[:15]|explode[]) as $digit (0; ((. + $digit - 48) * 2) % 11)) as $sum |
      ((12 - $sum) % 11) as $check | $id[-1:]=="0123456789X"[$check:($check+1)]);
  select(.version==1 and .edition==$e[0] and ($m|type=="object")) |
  $m.authorship as $a | $m.authors as $authors |
  select(($a|type=="object") and ($authors|type=="array" and length<=100)) |
  ($track=="joint") as $joint |
  (if $joint then $authors[:-1] else $authors end) as $people |
  select(($people|length)>0
    and (($m|keys) - ["problem","proof_sha","merge_sha","target_sha256","title","abstract",
      "authors","agent","license","checked_proof","checked_render","authorize_publication",
      "authorize_zenodo","pdf_sha256","source_sha256","authorship"] == [])
    and $m.problem==$p.problemId and $m.target_sha256==$p.target.digest
    and $m.proof_sha==$p.inscription.proofSha and $m.merge_sha==$p.acceptedSolution.mergeSha
    and $m.pdf_sha256==.edition.pdfSha256 and $m.source_sha256==.edition.sourceSha256
    and $m.license=="CC-BY-4.0" and $m.checked_proof==true and $m.checked_render==true
    and $m.authorize_publication==true and $m.authorize_zenodo==$joint
    and ($m.title|text_ok(1000)) and ($m.abstract|text_ok(20000)) and ($m.agent|text_ok(80))
    and all($people[]; type=="object" and (keys-["name","affiliation","orcid"])==[]
      and (.name|text_ok(160))
      and ((has("affiliation")|not) or (.affiliation|text_ok(400)))
      and ((has("orcid")|not) or (.orcid|orcid_ok))
      and (.name|sub("^(?<last>[^,]*),(?<first>.*)$";"\(.first)\(.last)")|gsub("[\\s.]";"")
        |test("^(lean4human|theomegainstitute|chronoaipteltd)$";"i")|not))
    and ([$people[].orcid|select(.!=null)] | length==(unique|length))
    and ($a|keys)==(["track","platform","project","company","contributions",
      "corresponding_author","ai_use","authors_approved"] + (if $joint then [] else ["archive_doi"] end) | sort)
    and $a.track==$track and $a.platform=="Lean4Human" and $a.project=="The Omega Institute"
    and $a.company=="ChronoAI Pte. Ltd." and $a.authors_approved==true
    and ($a.contributions|type=="array" and length==($authors|length) and all(.[];text_ok(500)))
    and ($a.ai_use|text_ok(1000))
    and ($a.corresponding_author|type=="number" and floor==. and .>=0 and .<($people|length))
    and (if $joint then $authors[-1]=={name:$a.project,affiliation:"A project of ChronoAI Pte. Ltd., Singapore"}
         else $track=="individual" and ($a.archive_doi|type=="string" and test("^10\\.5281/zenodo\\.[1-9][0-9]*$")) end))
  | {track:$a.track, version, pdf_sha256:$m.pdf_sha256, source_sha256:$m.source_sha256}
' approved.json
```

**显式预演到此结束。** 返回版本、拟选路径、证据及缺口，不进入写入流程。第 3 段通过只说明输入一致。

### 核对交付来源

原站只能是 `https://lean4human.org`（题仓 `lean4human/{problem}`）或 `https://just-for-staging.lean4human.org`（题仓 `lean4human-staging/{problem}`）。两个环境分别核对原站后端的发布资格和原始任务，均面向正式 Zenodo，严禁混用。预演别名、稿件链接或外部输入不能指定受理地址。

- 严格校验原站永久题号。从同源 `/api/v1/problems/{problem}` 和 GitHub 核实根仓全名和非零数字仓号，题仓 PR 来自 fork 时核对其实际 `source.full_name`、`source.id` 及提交者身份。新稿无需额外创建交付 fork。题源、建仓和账号偏好都不授予署名或上传权。
- 核对原题评审、首解、含稿合入 `S` 和 [Release 原件](../lean4human-pr-paper/SKILL.md#交稿恢复与验收)。匹配冻结目标原始字节、`target.digest`、同版 Release 的 `targetDigest`，核实 TeX、PDF、ZIP 三个摘要及实际文件。不得使用最新版本顶替原版。发生变动重核受影响的授权，不能修改已固定的清单。
- 恢复时按原站、原账号、原题、首解、含稿合入及原件定位同一项。查明同版已有发布、待处理任务或历史回执时仅对账。没有可核实的结果就保留待办，绝不重复请求。

## 历史回查

以下仅用于已确定属于旧 Catalog / Mathesis 渠道的记录。原授权、署名、版本和链接按原样保留，未决旧请求仅对账，不迁移或再发。新联署稿不运行下列步骤。

历史作品号 `W` 为 `lean4human-` 加原输入 UTF-8 字节无换行的 SHA-256 小写十六进制。按已核实来源重算，生产用完整题号，预发布用完整根仓名 `lean4human-staging/{problem}`。绝不通过移除 `staging`、改标记或套用同名生产题恢复。

历史预发布记录按原来的逐版许可和受信索引核对。核实 Catalog 受控 `main` 提交 `M` 的唯一匹配许可和适用的独立批准、`lean4human-notes` 提交 `N` 的索引、回执、PDF 与 ZIP。核对原清单摘要、目标及 `staging` 的 `repository_id`、`paper_commit`、`tex_sha256`。联署旧标记为 `lean4human-staging-zenodo-v1`。只读 `staging-readback` 不带参数，要求 `notes_commit` 与 `controls_commit` 分别匹配 `N` 与 `M`。回查前后复核原件、受控记录与 Mathesis 同版详情。缺证或变化就报告待验，不新增许可。

下列两段仅供历史生产记录。已收录但未发号时保留收录事实，分开报告缺失的引用。

```sh
[ "$MODE" = readback ] && [ "$SITE" = https://lean4human.org ] || exit 2
W=lean4human-$(printf '%s' "$P" | digest -)
CAT=the-omega-institute/mathesis-catalog
MATH=https://mathesis-omega-research.apps.chrono-ai.fun
get200 "https://api.github.com/repos/$CAT/git/ref/heads/lean4human-notes" ref.json
N=$(jq -er '.object | select(.type=="commit") | .sha | select(test("^[a-f0-9]{40}$"))' ref.json)
ROOT=https://raw.githubusercontent.com/$CAT/$N
get200 "$ROOT/index.json" index.json
get200 "$ROOT/$W/paper.json" receipt.json
[ "$(digest receipt.json)" = "$(jq -er --arg w "$W" '.[$w]' index.json)" ]
get200 "$ROOT/$W/paper.pdf" frozen.pdf
get200 "$ROOT/$W/source.zip" frozen.zip
[ "$(digest frozen.pdf)" = "$(jq -er .pdf_sha256 receipt.json)" ]
[ "$(digest frozen.zip)" = "$(jq -er .source_sha256 receipt.json)" ]
if [ -n "$S" ]; then cmp paper.pdf frozen.pdf; cmp source.zip frozen.zip; fi
get200 "$MATH/api/v1/collected-papers/$W?version=1" math.json
```

以 Catalog 同一次读取的 `N` 为准。对照原 Issue、个人 fork 和回执中的 `writing_credit`、作者与文件。按旧稿当时的合同核对原始有序贡献。个人稿的 `authorship` 应与原稿完全一致。联署回执仅增加 `company_approval`，按该 SHA 核实受控批准记录与本版对应。Mathesis 公开 `authorship` 应与回执相同，不要求公开 GET 返回授权布尔值或私人批准文件。只有已证实的旧版可沿用缺少 `authorship` 的旧回执，不给历史稿补字段、补批、改署名或重发。旧团队曾标为个人的记录按原状报告。

```sh
jq -e --arg w "$W" --slurpfile r receipt.json --slurpfile d problem.json '
  $d[0] as $p | $r[0] as $receipt |
  .authorship as $a | ((has("authorship")|not) and ($receipt|has("authorship")|not)) as $legacy |
  .id==$w and .revision=="1" and .previous_version==null and .kind=="note"
  and $receipt.problem==$p.problemId and $receipt.target_sha256==$p.target.digest
  and $receipt.proof_sha==$p.inscription.proofSha and $receipt.merge_sha==$p.acceptedSolution.mergeSha
  and $receipt.solver==$p.acceptedSolution.githubId and $receipt.authorize_publication==true
  and $receipt.checked_proof==true and $receipt.checked_render==true
  and .title==$receipt.title and .abstract==$receipt.abstract
  and [.problems[].name]==[$p.problemId]
  and .problems[0].source.locator==("https://lean4human.org/api/v1/problems/"+$p.problemId)
  and .lean.url==($p.repository.url+"/blob/"+$receipt.proof_sha+"/"+$p.target.proofPath)
  and .license=="CC-BY-4.0" and .license==$receipt.license and .writing_credit==$receipt.writing_credit
  and .authors==$receipt.authors and .lean.revision==$receipt.proof_sha
  and (. as $m | all("pdf","source"; . as $k |
    $m[$k].url==("/api/v1/collected-papers/"+$w+"/files/"+$k+"?version=1")
    and $m[$k].sha256==$receipt[$k+"_sha256"]))
  and $a==$receipt.authorship
  and ($legacy or (($a|type=="object") and $a.authors_approved==true
    and $a.platform=="Lean4Human" and $a.project=="The Omega Institute" and $a.company=="ChronoAI Pte. Ltd."
    and ($a|keys)==(["track","platform","project","company","contributions","corresponding_author",
      "ai_use","authors_approved",(if $a.track=="joint" then "company_approval" else "archive_doi" end)]|sort)
    and ($a.contributions|type=="array") and ($a.contributions|length)==(.authors|length)))
  and (if $a.track=="individual" then
    $receipt.authorize_zenodo==false and (has("resolution_archive")|not)
    and (.authors|length)>0 and all(.authors[]; .name!=$a.project)
    and (.archive.doi|type=="string") and .archive.doi==$a.archive_doi
  else
    ($legacy or ($a.track=="joint" and (.authors|length)>=2
      and .authors[-1]=={name:$a.project,affiliation:"A project of ChronoAI Pte. Ltd., Singapore"}
      and all(.authors[:-1][]; .name!=$a.project)
      and ($a.company_approval|type=="string" and test("^[a-f0-9]{40}$"))))
    and $receipt.authorize_zenodo==true
    and .resolution_archive.marker=="lean4human-zenodo-v1" and .resolution_archive.version==1
    and (.published_on|type)=="string" and .resolution_archive.authorized_at==.published_on
    and .resolution_archive.pdf_sha256==.pdf.sha256
    and .resolution_archive.source_sha256==.source.sha256
  end)
' math.json >/dev/null
get200 "$MATH/api/v1/collected-papers/$W/files/pdf?version=1" math.pdf
get200 "$MATH/api/v1/collected-papers/$W/files/source?version=1" math.zip
cmp frozen.pdf math.pdf
cmp frozen.zip math.zip
jq -er '.archive | select(.doi != .concept_doi) | .doi |
  select(type=="string" and test("^10\\.5281/zenodo\\.[1-9][0-9]*$"))' math.json
```

两种历史来源分别核实 DataCite 登记可检索、`https://doi.org/{版本DOI}` 解析至正确的 Zenodo 正式记录、版本 1、题名、作者顺序和组织类型、许可与 PDF、源包的字节及摘要。区分概念号与正式版本号，核对 [Mathesis 版本引用](https://github.com/the-omega-institute/mathesis/blob/a7717d8afa9e033e1025c6f76c08151443b0fcdb/docs/contract/27-collected-doi.md) 及原题站同版显示。分开报告授权、通知、Catalog 冻结、Mathesis 收录、上传、版本 DOI、解析、文件比对和站点显示。缺失或不一致时说明阻断原因及恢复条件，不挪用别稿 DOI，不重新上传。
