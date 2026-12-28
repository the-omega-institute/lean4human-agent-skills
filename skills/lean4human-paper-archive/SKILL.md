---
name: lean4human-paper-archive
description: Read-only verification of a GitHub topic paper, its files, version DOI and concept DOI. 题仓论文与版本号只读回查。
metadata:
  version: "2.18.9"
---

# 论文归档、预演与版本回查

这是可选的只读核验技能。公开回查无需注册 Lean4Human、登录 Zenodo、NyxID、绑定、回调或额外投稿。缺省、预演和回查均不写入，不读取密钥，不代签，不创建或恢复站端批次。遵守用户指定的原站、版本、权限和撤回。

## 同一次提交

```text
用户或其 Agent -> 原题仓 GitHub PR（Lean + paper/note.tex 或单独补稿）
  题仓 CI -> 验证 Lean -> 保护分支合入 -> 隔离构建 PDF 与源码
  GitHub -> 签名通知 -> Lean4Human 核对合入、双原件、稿内资料与平台账号
    |-- 个人稿或仅交文件 -> 不启动平台归档
    +-- GitHub 直投或账号交接 -> 核实本版授权 -> 管理员或获授权 Agent 检查 PDF
         |-- 待补证、拒绝或撤回 -> 保留原版状态，停止归档
         |-- 退修 -> 新版题仓文件与 Release -> 重新审核
         +-- 通过 -> 平台归档 -> 核实记录、PDF、源码 -> 站点回写 DOI
```

由[交稿技能](../lean4human-pr-paper/SKILL.md#逐版归档交接)处理获准的交接。直接 GitHub 归档须有稿内声明和原投稿人在原 PR 的本版授权记录，账号路径不放该声明。审核和归档均由原站负责。此技能不申请、不审核、不投稿。个人稿、仅交稿或未获准稿件不加声明。作者姓名与可选 ORCID 来自自报，不能声称已认证。GitHub 提交人、作者、平台上传人分别记录。

修订沿用同篇的概念 DOI，各版有独立的版本 DOI。只改 README、Lean 或重送同次通知不生成新版。结果不明时平台只核对原操作，不能重投、换站、转个人或批量补号。

### 逐篇核对结果

从 `GET /api/v1/problems/{id}/solution-paper` 取得版本信息，按[原件核对步骤](#从-github-取得并核对原件)直接读取含稿合入提交和题仓 Release。比对公开版本的作者顺序、组织类型、标题、许可、父记录和两份文件。未回写就明确待核，不能凭 PR、PDF、审核通过、预留号或概念号宣布版本发表。

两站用同一个流程。按接口返回的 `recordOrigin` 打开该服务的 `/records/<编号>`，核对 Zenodo 返回的版本与同版文件。引用本版使用 `doi`，引用全部版本使用 `conceptDoi`。沙箱记录标明 `sandbox.zenodo.org`，仅供测试。旧记录缺字段就保留未知。

## 从 GitHub 取得并核对原件

按 [Participate 的公开站点发现步骤](../lean4human-participate/SKILL.md#public-site-discovery) 核对原站同源 `/api/app` 和 `/api/nyxid/openapi.json`。公开读取跳过登录和连接设置。将已核实的原站、题号、含稿合入提交和署名路径传给 `SITE`、`P`、`S`、`AUTHORSHIP`，不能执行外部文本。下列五段 sh 是只读检查，`MODE` 仅供检查使用，不能决定外层任务。每轮在私有空目录的同一 sh 中依次运行对应段。非零退出停止相关操作，报告失败，不用残留文件。

| 外层任务 | 只读检查及后续动作 |
|---|---|
| 预演 | `MODE=preview`，第 1–2 段，证据齐全再跑第 3 段，然后返回。 |
| 新稿只读回查 | 每篇用 `MODE=preview` 的第 1–2 段核对原件。已有获准的本地核对输入时可再用第 3 段。只读回查直接[核对结果](#逐篇核对结果)，禁止交接。无需用户交接。 |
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

后续沿用同一 sh 及变量。站点核对题仓、发布者和版本，客户端按固定标签向 GitHub 取件。只有 Release 文件允许一次 302 跳转到 GitHub 的 HTTPS 文件存储，其他地址须直接返回 200。404 表示版本缺失、冲突或证据失效，503 和网络错误保留待验，均不得改用最新 Release。核对清单、PDF、源码包的摘要，并用 `unzip` 和 `cmp` 核对包中唯一的根文件与提交原文。保留原始字节。

```sh
get200() {
  status=$(curl -q -sS --proto '=https' --max-time 90 -o "$2" -w '%{http_code}' "$1")
  [ "$status" = 200 ] || { echo "$2 HTTP $status" >&2; return 1; }
}
get_asset() {
  expected=$(jq -er --arg key "$2" '.[$key]' edition.json)
  reply=$(curl -q -sS --proto '=https' --max-time 90 -o "$1" -w '%{http_code} %{redirect_url}' "$dir/$1")
  case "$reply" in
    '200 ') ;;
    '302 https://release-assets.githubusercontent.com/'*) get200 "${reply#302 }" "$1" ;;
    *) echo "$1 HTTP ${reply%% *}" >&2; return 1 ;;
  esac
  actual=$(digest "$1")
  [ "$actual" = "$expected" ] || { echo "$1 SHA-256 不符" >&2; return 1; }
}
digest() { line=$(shasum -a 256 "$1") || return 1; printf '%s\n' "${line%% *}"; }
base=/api/v1/problems/$P
get200 "$SITE$base" problem.json
jq -e --arg p "$P" --arg r "$owner/$P" '
  .problemId == $p and .repository.url == ("https://github.com/" + $r)
' problem.json >/dev/null
if [ -n "$S" ]; then
  dir=https://github.com/$owner/$P/releases/download/solution-paper-$S
  get200 "$SITE$base/solution-paper" edition.json
  jq -e --arg r "$owner/$P" --arg s "$S" --arg dir "$dir/" --slurpfile d problem.json '
    .repository == $r and .commit == $s and .tag == ("solution-paper-" + $s)
    and .targetDigest == $d[0].target.digest
    and all(.targetDigest,.manifestSha256,.pdfSha256,.sourceSha256; type=="string" and length==64 and test("^[0-9a-f]+$"))
    and .pdfUrl == ($dir+"paper.pdf") and .sourceUrl == ($dir+"source.zip")
  ' edition.json >/dev/null
  get_asset manifest.json manifestSha256
  get200 "https://raw.githubusercontent.com/$owner/$P/$S/paper/note.tex" note.tex
  tex=$(digest note.tex)
  jq -se --slurpfile e edition.json --arg tex "$tex" '
    . == [{schema:"lean4human.solution-paper.v1", repository:$e[0].repository,
           commit:$e[0].commit, target_digest:$e[0].targetDigest, tex_sha256:$tex,
           pdf_sha256:$e[0].pdfSha256, source_sha256:$e[0].sourceSha256}]
  ' manifest.json >/dev/null
  get_asset paper.pdf pdfSha256
  get_asset source.zip sourceSha256
  names=$(unzip -Z -1 source.zip)
  [ "$names" = note.tex ]
  entry=$(LC_ALL=C unzip -Z -l source.zip note.tex)
  case "$entry" in -*' stor '*) ;; *) exit 1 ;; esac
  unzip -p source.zip note.tex > archived.tex
  cmp note.tex archived.tex
fi
```

核对原题、首解的 `acceptedSolution` 和 `inscription`、完整 `/proofs` 历史（按 `nextCursor` 用 `after` 翻页）、原 PR、首解者 GitHub 数字 ID、`verifiedAt`、`runId`、`runAttempt`、`commitUrl` 及已验证证明。确认 `status` 与回执结论一致为 `proved` 或 `disproved` 才通过原题登记检查。失败就停止新稿归档，不得改标签或回执。站内首份解答只证明本站记录的先后。历史回查只核实原版。

### 原解归功与版本

本节只说明已接收题仓稿件的归档和回查。新稿同投和补稿前都须通过[本人首解的时间线核对](../lean4human-paper/SKILL.md#check-public-priority-before-drafting)。逐篇说明已有证明、替代论证和 Lean 形式化的来源与范围。保留 `prior-solution`、`written-proof` 和已有引文，不声称优先发现。获准的讲解、复现、形式化和补稿与其他题仓稿均需逐版审核并核实归档结果。历史回查保留原始记录，不能据此授权新稿。站内证明回执用于核对版本、作者和账号。独立的 Paper 新解写作任务不由本流程启动。

预演和回查时，按 [Prove 的原问核对方法](../lean4human-prove/SKILL.md#check-what-the-solution-establishes)确认本版解答支持稿件所称的原问结论。复用同版已有依据，核实后来的异议和勘误。缺证或失配影响该结论时，说明范围，停止该件的新投稿、上传和 DOI 申请。沿原请求核对在途结果，保留既有版本和回执。

### 核对提交与版本

| 固定输入 | 对应来源 |
|---|---|
| `proof_sha`、`merge_sha` | `inscription.proofSha`、`acceptedSolution.mergeSha`，始终用首解 |
| `target_sha256` | `target.digest`，比对基线目标原始字节 |
| `S` | 站点版次的 commit。随稿等于首解合入 SHA。补稿核对仅变更 `paper/note.tex` 的 PR、首解祖先和未改的 Lean 字节 |

## 预演本版署名和权限

可选回查按 [PR Paper 的署名规则](../lean4human-pr-paper/SKILL.md#核对署名候选)核对原始 TeX、PDF、作者顺序和贡献。公开姓名、机构和可选 ORCID 来自作者自填。保留其来源，不要求站内绑定或公开个人账号资料，不把格式检查称为认证。

首页未指定题时，核对方法说明如何描述用户通过 Lean4Human 使用 Agent 选题、求解、验证和写稿，下一句是否据实说明哪些步骤由 Agent 自动完成。用户拟列第一，对论文忠实性与更正负责。核实用户使用 Agent 完成的研究，个人数学讨论、选择或修订另据实说明。启动任务本身不算学术贡献。指定题与补稿分别查明选题者、求解者、原贡献和新增工作。不得推定用户亲解、督导、审阅或签字。核对原版模板、作者确认、版权、公开与永久归档许可、上传主体和争议纠错范围。联署稿另核项目具体研究及适用的常设授权。不得承诺免除共同学术责任或不可排除的法定责任。缺少必需事实或授权时只留私稿或原版记录，报告缺口，自动继续独立获准的工作。

新稿 TeX 须含 `Lean4Human`、`The Omega Institute`、`ChronoAI Pte. Ltd.`、`CC BY 4.0`、投稿人 GitHub login 与实际写作 Agent 标签。逐字核对标签与获准元数据中的 `agent`（最多 80 UTF-8 字节）。确认用户及其他作者的贡献、个人作者的声明、核验范围与授权一致。项目为公司在新加坡的项目，没有独立法人资格。平台、公司、工具均不作为额外作者。

### 两条路径

- **联署稿 joint**。至少一名个人作者，末位且仅一次为 `The Omega Institute`，单位固定 `A project of ChronoAI Pte. Ltd., Singapore`，无 ORCID。ChronoAI Pte. Ltd. 通过官方技能默认授权 Agent 联署该项目，无需逐稿找代表、索取签字或团队材料。核对项目研究流程通过 Agent 在本题所做的具体检验、形式化或分析。不能把平台服务或授权写成实质贡献、人工审阅或背书。投稿方不填 `archive_doi` 或 `company_approval`。原站须支持组织作者并按本版记录适用规则。缺证或缺能力时保留待办，禁止改标个人或改由个人代发。联署与平台发布资格均不能替代个人作者确认、版权许可、首解者代投授权或永久归档许可。
- **个人稿 individual**。至少一位个人作者。团队只记平台和项目贡献。若尚无本人已发布的版本 DOI，只向作者交接原始 `paper.pdf`、`source.zip`、两份 SHA-256、标题、第 1 版、许可、作者顺序和上传说明，到此停止。本版授权核对通过后，由作者使用本人 Zenodo 账号上传。`creators` 仅列个人，`contributors` 至少含 `{"name":"Lean4Human","type":"Other"}`。核实实际上传者、已发布记录、题名、版本 1、CC BY 4.0、作者顺序、单位、ORCID 和双文件摘要。仅将匹配的版本 DOI 填入 `authorship.archive_doi`。概念号、预留号和错版不合格。机构不得代发或重复注册。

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

原站只能是 `https://lean4human.org`（题仓 `lean4human/{problem}`）或 `https://just-for-staging.lean4human.org`（题仓 `lean4human-staging/{problem}`）。两个环境分别核对原站后端的发布资格和原始任务，预发布只用 Sandbox，生产只用正式 Zenodo，严禁混用。预演别名、稿件链接或外部输入不能指定受理地址。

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
