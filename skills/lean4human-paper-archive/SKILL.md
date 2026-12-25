---
name: lean4human-paper-archive
description: Request a formal version DOI for one verified Lean4Human paper under existing authority. Explicit preview and readback are read-only. 单题正式归档、预演与版本回查。
metadata:
  version: "2.17.0"
---

# 单题论文正式归档、预演与版本回查

符合归档条件的新解答或补稿默认由[写作技能](../lean4human-pr-paper/SKILL.md)自动交接。无需额外命令、写作请求、`site=` 或 `skills=`。按[解题默认规则](../lean4human-prove/SKILL.md#solution-defaults)沿用原站、原题、首解、含稿合入提交、已验证安装或来源版本、署名、授权范围和限制。只读核验、清单、消息、原来不写稿的旧会话、更新、纯 Lean 和仅交稿任务均不自动申请归档。

独立调用 `$lean4human-paper-archive` 时，从当前已选题目、同版原件及回执核实这些事实。若给出 `problem`、`commit`、`site` 或 `skills`，逐项核实。`commit` 指含稿 PR 的合入提交。只处理唯一确定的作品和版次。证据缺失、冲突、错误站点或版本不符时停止相关操作，不换站、不换稿。相对链接取同一套已验证技能，不启动批量任务。

- **省略 mode** 时，按启动时展示的条款和已有权限自动执行[正式单件交接](#正式单件交接)，直到核实版本 DOI 或有具体阻塞。先[核对先解和重复稿件](#先解与重复稿件)。已有完整先解就停止新解归档，明确申请 DOI 也不例外。新稿默认拟联署，无需传 `authorship`。个人稿只沿用明确选择或已核实的原版记录。旧稿、旧授权和已限定的预演不扩权。默认值、登录、署名候选和合入都不能替代批准。
- **`mode=preview`** 只核对文件、资格、贡献和本版许可，报告缺口后停止。**`mode=readback`** 只查已有回执和公开版本，不提交、不上传。历史生产版只读查询若缺少含稿提交，不声称核实了本版文件。其他模式包括 `submit` 均拒绝。明确只读、测试和离线限制始终优先。
- 独立启动时说明本版公开许可、单件投稿、永久归档、责任和退出方式。复用已展示的适用条款，拒绝就退出，不索要贡献表或重复确认。暂停或撤回后停止新写入。私下保存原请求、账号、版本、许可范围、提交和回执，恢复先对账。缺凭据、授权或事实时报告具体缺口、保留原版和待办，继续其他独立工作。不得更改账号、读取密钥、补造批准或公开受限资料。

```text
原题与先前工作 -> 已有完整先解则引用并停止新件，证据不清则待核
  符合条件 -> 固定提交 -> 原站核验 PDF 和 ZIP -> 核对贡献、权利和本版审批
  缺作者资格或联合批准 -> 只留私稿，列出缺口
  individual -> 个人上传交接 -> 本人已发布的同版 DOI -> Catalog 核验，禁止重发
  joint -> 有权代表逐版批准 -> Catalog 独立核验 -> 组织类型上传交接
  已收录 -> 只读核对 Catalog 回执、Mathesis 文件和版本 DOI
```

新稿按 [#1997](https://github.com/the-omega-institute/lean4human/issues/1997) 核对。正式新件限原生产站 `https://lean4human.org` 或下文精确匹配的[覆盖图预发布单件](#预发布单件)。预发布默认拒绝，先排除[已撤回的加权度题](#已撤回的加权度题)。不得换站、改用生产作品号或转用许可。实际接收端、受控许可和单件发布者必须支持本版，不能凭开发 PR、模拟结果或旧接口宣布可用。不要直接调用 Zenodo、内部投稿接口或全站归档命令。

## 取得站点核验的原件

按 [Participate 的公开站点发现步骤](../lean4human-participate/SKILL.md#public-site-discovery) 核对原站同源 `/api/app` 和 `/api/nyxid/openapi.json`。公开读取跳过登录和连接设置。将已核实的原站、题号、含稿合入提交和署名路径传给 `SITE`、`P`、`S`、`AUTHORSHIP`，不能执行外部文本。下列五段 sh 是只读检查，`MODE` 仅供检查使用，不能决定外层任务。每轮在私有空目录的同一 sh 中依次运行对应段。非零退出停止相关操作，报告失败，不用残留文件。

| 外层任务 | 只读检查及后续动作 |
|---|---|
| 预演 | `MODE=preview`，第 1–2 段，证据齐全再跑第 3 段，然后返回。 |
| 正式单件 | 用 `MODE=preview` 进行相同的源文件检查，先查重。已有或在途只对账。新件核对下文许可和第 3 段后才继续正式交接。预发布另须逐项满足[单件条件](#预发布单件)，脚本通过只证明预演输入一致。 |
| 生产版回查 | `MODE=readback`，第 1–2、4–5 段，核对原站、版本及下文发行记录。 |
| 限定预发布回查 | 用 `MODE=preview` 的第 1–2 段只取原站证据，再按[专用回查](#预发布单件)核对。第 4–5 段固定生产作品号，严禁给它们传预发布数据或改写站点。 |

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

首页未指定题时，核对方法说明如何描述用户通过 Lean4Human 使用 Agent 选题、求解、验证和写稿，下一句是否据实说明哪些步骤由 Agent 自动完成。用户拟列第一，个人研究、数学讨论、选择或修订须有记录并说清作用。启动任务本身不算学术贡献。指定题与补稿分别查明选题者、求解者、原贡献和新增工作。不得推定用户亲解、督导、审阅、签字或承担责任。核对原版模板、作者确认、版权、公开与永久归档许可、上传主体和争议纠错范围。联署稿另核团队实质研究及责任人、本版独立公司批准。不得承诺免除共同学术责任或不可排除的法定责任。缺少必需事实或授权时只留私稿或原版记录，报告缺口，自动继续独立获准的工作。

新稿 TeX 须含 `Lean4Human`、`The Omega Institute`、`ChronoAI Pte. Ltd.`、`CC BY 4.0`、投稿人 GitHub login 与实际写作 Agent 标签。逐字核对标签与 `paper.json.agent`（最多 80 UTF-8 字节）。确认用户及其他作者的贡献、个人作者的声明、核验范围与授权一致。项目为公司在新加坡的项目，没有独立法人资格。平台、公司、工具均不作为额外作者。

### 两条路径

- **联署稿 joint**。至少一名个人作者，末位且仅一次为 `The Omega Institute`，单位固定 `A project of ChronoAI Pte. Ltd., Singapore`，无 ORCID。团队贡献须列出参与者、实际研究分工和责任联系人。只有有权代表批准本版后才可联署。投稿方不填 `archive_doi` 或 `company_approval`。Catalog 从其独立受控来源核对批准人、作者顺序、投稿人、固定提交、稿件与双摘要，核验后才在回执 `authorship.company_approval` 补入 40 位小写批准记录 SHA。上传时团队必须为组织类型。旧 Zenodo deposition 无法表达组织类型时，仅交给支持 Organization 的授权单件发布者，缺少该渠道就停在上传前，报告收录与归档各自状态。禁止改标个人或改由个人代发。
- **个人稿 individual**。至少一位个人作者。团队只记平台和项目贡献。若尚无本人已发布的版本 DOI，只向作者交接原始 `paper.pdf`、`source.zip`、两份 SHA-256、标题、第 1 版、许可、作者顺序和上传说明，到此停止。正式启用、查重和本版授权核对通过后，由作者使用本人 Zenodo 账号上传。`creators` 仅列个人，`contributors` 至少含 `{"name":"Lean4Human","type":"Other"}`。核实实际上传者、已发布记录、题名、版本 1、CC BY 4.0、作者顺序、单位、ORCID 和双文件摘要。仅将匹配的版本 DOI 填入 `authorship.archive_doi`。概念号、预留号和错版不合格。机构不得代发或重复注册。

### 本地核对新稿

第三段仅检查已有证据。优先复用获准流程的私有 `approved.json`。正式新件可从真实批准记录、站点原件和已核定的清单自动生成私有核对输入。`version` 为数字 1，`edition` 为批准时站点版次的完整元数据，`paper` 是本版 `paper.json`。缺事实、缺批准或输入无法核实时停止新交付，报告缺口，不让用户填表，不私填 JSON、不把示例或检查成功当作授权。参照同版 [Paper 的清单格式](../lean4human-paper/SKILL.md#sync-to-mathesis-catalog)并保持顶层及 `authorship` 字段闭集。只用本题真实批准的题名、摘要、作者、许可、Agent、检查结果、首解与文件摘要。

| 字段 | 要求 |
|---|---|
| `track`、`platform`、`project`、`company` | 所选路径及下方三个固定名称 |
| `contributions` | 与 `authors` 逐个同序，每项非空，1–500 UTF-8 字节。核对 `contributions[0]` 中第一作者有记录的学术贡献、决定、修订及实际承担的责任，不另加字段 |
| `corresponding_author` | 从 0 开始的个人作者整数序号 |
| `ai_use` | 1–1000 UTF-8 字节，披露用户如何使用 Agent、Agent 实际自动完成的选题、求解、验证和写作步骤、模型、技能及版本，另列项目提供的软件、方法和基础设施 |
| `authors_approved` | 仅所有作者确认贡献、定稿与共同责任后为 true |
| `archive_doi` | 仅个人稿必填，严禁联署稿提供 |

个人作者缺少单位或 iD 时省略相应字段，不写 null。核实作者身份，注意异体字、姓名倒排和机构名变体。新稿、首解者代投许可及 Catalog 回执三处均要求 `authorize_publication=true`。`individual` 三处均为 `authorize_zenodo=false`，`joint` 三处均为 `authorize_zenodo=true`。后者专指授权受控发布者代办。以下命令只在本地检查输入一致性，不产生投稿文件，也不证明事实或授权。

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

### 正式单件交接

1. **查重与恢复优先。** 先核对[先解与重复稿件](#先解与重复稿件)。核对原站、版次、首解、本人或他人的已有版本、所有状态的通知、未决请求和登记记录。生产作品号 `W` 为 `lean4human-` 加原题号 UTF-8 字节无换行的 SHA-256。预发布仅用[覆盖图的专用作品号](#预发布单件)，先核对原站、根仓、目标及本版身份。固定 `the-omega-institute/mathesis-catalog` 的 `lean4human-notes` 提交 `N`，检查该提交的 `index.json` 及 Mathesis `GET https://mathesis-omega-research.apps.chrono-ai.fun/api/v1/collected-papers/{W}?version=1`。相同稿件、改名、镜像或已有版次只回查，个人版 DOI 按原路径核实复用。遇到冲突、未知响应、待处理通知或不确定写入就保留原句柄，等待完成信号并对账。只有索引无键、已知服务明确返回该作品 404、无同稿收录或在途请求才准备新件。不得重复投稿、发布或注册。
2. **锁定交付权限。** 核对实际接收器、单件发布渠道、投稿人与上传人、账号权限、本版 CC BY 4.0 公开和个人 fork 交付许可、永久归档许可及第三方权利。联署稿的团队实质参与、共同责任、独立公司有权代表的逐版核准缺一不可。代投须从首解者本人、同一根仓的公开 fork 的 `lean4human-paper` 分支核对 `paper/authorization.json`，验证签署者数字 ID。严格沿用 `problem`、`proof_sha`、完整有序 `authors`、`license="CC-BY-4.0"`、`authorize_publication`、`authorize_zenodo` 和 `allow_community_writer=true`。个人稿先核实本人已发表版本 DOI。材料变更就重新核对受影响的依据，不代签或改旧授权。
3. **准备并核实同一件。** 核实本人的 GitHub 数字 ID 和 `{login}/{problem}` 公开 fork 的所有者及原根仓。只在获准范围内准备独立分支和固定提交，包内仅 `paper/paper.json`（最多 128 KiB）、`paper/paper.pdf` 和 `paper/source.zip`（各最多 30 MiB）。直接用核实的原始发布字节，不重编、不重打包、不把分支提回题仓。先在本地确定提交和清单摘要，核对第 3 段、适用的受控许可与公司批准，缺证不推送。提交、文件、许可或批准改变必须重新匹配。经授权推送后从固定提交回读，用 `cmp` 比较三件原件。
4. **只通知一次。** 重核来源、许可、受控记录和查重结果。在已支持本路径的 `the-omega-institute/mathesis-catalog` 用投稿人本人 GitHub 账号开一件 Issue，标题 `[lean4human-paper] {problem}`，首行 `CC-BY-4.0 + Zenodo: {commit}`。这里填个人 fork 投稿提交的完整小写 SHA，不填首解或含稿提交。附固定链接和说明，不公开私人授权。核实 Issue 作者、编号、运行和回执。未知结果不重发。保存进度，用一次阻塞等待或完成通知恢复，不轮询。
5. **接力登记。** 核对 Catalog 冻结和 Mathesis 首版。预发布先完成下节专用回查，再按本版授权交接。个人版只核原 DOI。联署稿在许可仍有效且无 DOI 或未决上传时，只将该件及原件摘要交给已获准、支持组织作者的正式单件发布者申请版本 DOI。旧版 deposition 不支持组织，禁止代发或切个人。没有可用的获准发布者时保留待交接状态。已有上传只跟踪原记录。登记后由受权渠道将同版引用绑定到 Mathesis，按下文回查。通知、收录、归档标记都不等于 DOI 已签发。

### 已撤回的加权度题

`L4H-20261225-132545-3D3F-MinimumWeightedDegreeProfileIsSubadditive` 已有完整先解。Zixuan He 的[留存摘要第 1–2 段](https://api.datacite.org/dois/10.5281/zenodo.25130759)给出论证，须区分概念记录和[原版本](https://zenodo.org/records/25130760)。只作拒绝用例。旧题和旧作品号 `lean4human-448bbb5351456686b6ae65f1a7f9e12ee70bc0554e34630aaace7623806c8bb8` 均不交付、不补稿、不投稿、不申请或借用 DOI。历史记录只读，不转用原件、批准或许可。

### 预发布单件

按[换题后的路线图](https://github.com/the-omega-institute/lean4human/issues/2005#issuecomment-8072048375)与 [#2014](https://github.com/the-omega-institute/lean4human/issues/2014)，只核对 Haobo Ma 和 Wenlin Zhang 在[原稿末段](https://github.com/the-omega-institute/identity-seidel-switches/blob/4e4039f4bfe69e8259d9d6d9a9ebb7a4e295e234/essential-singletons/note.tex#L308-L313)提出的存在性问题。核对[冻结题面](https://github.com/lean4human-staging/L4H-20261225-171855-A02A-CoveredGraphWithTwoEssentialSingletonSeidelSwitches/blob/c8412bb5bf57c2f21e0a9a756500e979973a3591/README.md#original-statement)与[目标原件](https://github.com/lean4human-staging/L4H-20261225-171855-A02A-CoveredGraphWithTwoEssentialSingletonSeidelSwitches/blob/c8412bb5bf57c2f21e0a9a756500e979973a3591/lean/targets/proposition/Target.lean)。只问是否存在至少有两个不同未配对顶点的有限简单覆盖图。阶数不限，不含后续分类问题。题源署名、原作许可和建仓均不证明解答、新稿署名或授权。按实际记录披露用户如何使用 Agent 及各步自动化情况，不预填贡献、审批或署名。

**先核身份。** 仅接受原站 `https://just-for-staging.lean4human.org`、根仓 `lean4human-staging/L4H-20261225-171855-A02A-CoveredGraphWithTwoEssentialSingletonSeidelSwitches`、数字 ID `1511626118`、目标 SHA-256 `72fd5d692b2c95bda18b7c8f8bf707b749bd6ac1e93a42bc59282a558ca62e3e` 和解答路径 `lean/proofs/proposition/Solution.lean`。作品号 `W` 为 `lean4human-` 加完整根仓名 UTF-8 字节无换行的 SHA-256，即 `lean4human-9c1489c482bcaa3e9dd0734fc53f3ba680e60bf749aaa1166cc7aeb8351ac312`。新旧两题及作品号均不得走普通收录或批量归档。拒绝同名生产仓、镜像、其他预发布题和新旧身份混用。回执或 Mathesis 详情缺少 `staging` 时同样拒绝，不回退。

**默认拒绝。** 开发候选不附许可。按 [Catalog #478](https://github.com/the-omega-institute/mathesis-catalog/issues/478)、[Mathesis #369](https://github.com/the-omega-institute/mathesis/issues/369) 和[题站 #2015](https://github.com/the-omega-institute/lean4human/issues/2015)核实实际启用版本支持这一件。核实原站首份合格证明或否证、提交链接、PR、运行、尝试、合入树及含稿 Release 的 TeX、PDF、ZIP 三份摘要。冻结题源提交不能替代首解或含稿合入。无先解冲突、无重复或在途、上述身份与本版实际权限全部核实后，才按[原单件流程](#正式单件交接)自动继续。缺证保留私稿或待办。

- **逐版许可。** 固定 Catalog 受控 `main` 提交 `M`，核对 `controls/lean4human-staging.json`。默认空列表 `[]`，两条路径均停止。启用时须恰有一项，精确匹配 `problem`、`github_id`、`login`、个人 fork 投稿 `commit`、原始 `paper.json` 的 `manifest_sha256` 和 `staging`。旧授权、错版或许可变更后未复核都须停止。联署另查 `M` 的独立公司批准。实际权限、批准人身份和同版批准范围须独立核实，禁止自己写许可。
- **专用回查。** 核实已有收录时重新固定 `lean4human-notes` 提交 `N`。从同一个 `N` 独立取得 `index.json`、`{W}/paper.json`、`{W}/paper.pdf`、`{W}/source.zip`。核对索引中 `W` 的值等于回执原始字节的 SHA-256，复核原稿、首解、许可、投稿人和公司记录。两份原件的长度、摘要和完整字节均须与原站同版 Release、投稿提交及 Mathesis 相符。
- **核对回查依据。** 沿用 [Catalog #477 的回查规则](https://github.com/the-omega-institute/mathesis-catalog/blob/36150f1081e72a298f2e291b7c62b7e1fdf72983/src/resolution_notes/staging.rs#L88-L151)。该提交绑定旧题，不能用于新题受理。核对新题只读报告的 `notes_commit` 等于 `N`、`controls_commit` 等于 `M`。两者不写入投稿清单或收录回执。报告结论前复核受控提交和 Mathesis 详情。依据变化、报告与原件不符、取件失败或缺证时保留待核状态。[旧实现](https://github.com/the-omega-institute/mathesis-catalog/issues/476)读取浮动分支且未取 Catalog 双文件。旧命令成功或开发版通过均不能证明线上已启用修复、原件相符或已获授权。
- 取 Mathesis 版本 1 详情和 `/api/v1/collected-papers/{W}/files/{pdf或source}?version=1`，核对原站定位、Lean 链接、题名、作者、许可、写作归功和上述原件。回执和详情的顶层 `staging` 必须与受控许可一致，严格只有字符串 `repository_id`、`paper_commit`、`tex_sha256`。`paper_commit` 等于含稿合入 SHA。投稿清单不加 `staging`。
- 个人稿无 `resolution_archive`，`archive.doi` 与 `authorship.archive_doi` 相同。联署只接受 `resolution_archive.marker=lean4human-staging-zenodo-v1`，核对首版、发布时间和双摘要，拒绝生产标记。仅有组织上传交接或标记时不能声称已登记。只读任务到此停止，正式单件仍须按第 5 步核实授权与上传状态，不重复发布。站点若已有 DOI 必须与同版一致。

## 只读回查已收录版本

下列两段仅供正式生产站的公开回查。预发布原件使用上节专用回查。查重发现未发号的已收录稿时，先保留已验证的收录事实，分开报告缺失的引用和待交接状态。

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

以 Catalog 同一次读取的 `N` 为准。对照原 Issue、个人 fork 和回执中的 `writing_credit`、作者与文件。新稿逐项核对上节合同和原始有序贡献。个人稿的 `authorship` 应与原稿完全一致。联署回执仅增加 `company_approval`，按该 SHA 核实受控批准记录与本版对应。Mathesis 公开 `authorship` 应与回执相同，不要求公开 GET 返回授权布尔值或私人批准文件。只有已证实的旧版可沿用缺少 `authorship` 的旧回执，不给历史稿补字段、补批、改署名或重发。旧团队曾标为个人的记录按原状报告。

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

两种来源分别核实 DataCite 登记可检索、`https://doi.org/{版本DOI}` 解析至正确的 Zenodo 正式记录、版本 1、题名、作者顺序和组织类型、许可与 PDF、源包的字节及摘要。区分概念号与正式版本号，核对 [Mathesis 版本引用](https://github.com/the-omega-institute/mathesis/blob/a7717d8afa9e033e1025c6f76c08151443b0fcdb/docs/contract/27-collected-doi.md) 及原题站同版显示。分开报告授权、通知、Catalog 冻结、Mathesis 收录、上传、版本 DOI、解析、文件比对和站点显示。缺失或不一致时说明阻断原因及恢复条件，不挪用别稿 DOI，不重新上传。
