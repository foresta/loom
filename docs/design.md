# Loom — Design Document

**Status**: Working Draft (v8)
**Author**: foresta
**Last updated**: 2026-05-15

> Intent を経糸に、Agent Run を緯糸に。AI 時代の harness を織る。

---

## Changelog

**v8 (2026-05-15)** — Q13 を decide (P3 案: 2 段階 session 起動、`claude -p --permission-mode plan` で Stage 1、detached tmux + `acceptEdits` で Stage 2) / Section 12.10 (Plan review philosophy) を新規追加、業界の 3 つの立場 (Anthropic 流 / OpenAI 流 / Martin Fowler 流) を踏まえた Loom の選択を明示 / References に harness engineering 界隈の重要文献を追加 / **Critical 4 (Q11/Q12/Q13/Q14) 完了**

**v7 (2026-05-15)** — 3 階層 Done の整理を反映 (Bead Done = DoD, Spec Done = Acceptance Criteria, Intent Done = UAT) / Verification system を導入

**v6 (2026-05-15)** — Q11/Q12 を統合 decide。階層型 CLAUDE.local.md + worktree 内 `.loom/constitutions/` 方式

**v5 (2026-05-15)** — Plan-Exec ループの循環性 (P10) / Escalation プロトコル

**v4 (2026-05-15)** — 実装言語を Rust に決定

**v3 (2026-05-15)** — `loom plan` と `loom exec` を分離

**v2 (2026-05-15)** — Knowledge 3 カテゴリ / ADR を Intent からの派生として位置づけ

**v1 (2026-05-15)** — 初版

---

## 0. このドキュメントの読み方

このドキュメントは 3 つの粒度で書かれている。

- **Section 1-2 (Philosophy)** — Loom が何のために存在し、どんな原理で設計されているか
- **Section 3 (Overall Architecture)** — 8 レイヤーと 2 つのフェーズの全体像
- **Section 4-11 (Detailed Architecture)** — レイヤーごとの責任、構成要素、データモデル
- **Section 13-14 (Implementation)** — 実装の順序と技術スタック
- **Section 15 (Decisions Made)** — これまで decide された設計判断の記録

詰まっていない部分は明示的に **`[TBD]`** と書いてある。

---

# Part I — Philosophy

## 1. 概要

**Loom** は、AI 時代の個人開発者のための harness ツールである。

主な機能は次の 5 つ:

- **F1**: 人間が「何を作るか / なぜ / 制約 / 成功条件」を考える時間 (Intent) を構造的に確保する
- **F2**: その判断を AI agent が必ず読む形に投影する
- **F3**: 複数の AI agent を並列・依存解決付きで自律実行させる
- **F4**: 生成物が判断と整合するかを機械的に検証する
- **F5**: 人間の最終レビューを 5 分で済む大局資料として準備する

### 誰のためか

- 中〜大規模モノレポを扱う個人開発者またはテックリード
- 既に AI コーディングエージェントを業務で使っている
- 並列に複数 agent を走らせたいが、いま手綱を握りきれていない

### Loom がやらないこと

- タスク管理ツール (Linear, Jira) の代替 — 連携する
- コードホスティング (GitHub) の代替 — 連携する
- 個人の思考ノート (Obsidian, Notion) の代替 — 関係しない
- GUI/Web アプリ — CLI + TUI + neovim plugin が中心

---

## 2. 設計思想 — 10 の原理

### P1. Intent is the unit of reasoning, Task is the unit of execution

人間が考える単位は **Intent**、AI が実行する単位は **Task**。

### P2. Distribute information, centralize reference

情報を Loom 内に集約しない。Intent ID を磁石として参照を繋ぐだけ。

### P3. Async is the default, sync is the exception

人間が画面を見ている時間は最も希少な資源。

**Operating principle**: コードを書かせる動作は常に async job、sync attach は介入の例外操作。

### P4. Conformance over coercion

prompt より hook で機械的に強制する。

### P5. Memory lives outside agents

Agent の context window は使い捨て。永続的な記憶は外部に置く。

### P6. Strategic review preparation is a first-class job

人間レビュアーの認知負荷を最小化する資料を AI に作らせる。

### P7. Personal-first, team-scalable

個人で運用を始められ、運用に納得した時にチームに段階的に昇格できる。

### P8. Tool composition over tool unification

既に最適化された領域を置き換えない。Claude Code の CLAUDE.local.md、plan mode、階層走査機能を最大限再利用する。

### P9. Personal phase leaves no fingerprint in public artifacts

個人 phase で生成される public artifacts は、Loom を使っていない人が書くものと外見上区別できない。

### P10. Plan-Exec is a cycle, not a pipeline

実装中の発見が Plan を修正し、Plan の修正が実行を再開する。

---

# Part II — Overall Architecture

## 3. 全体のアーキテクチャ

### 3.1. 8 レイヤー構造

```
┌────────────────────────────────────────────────────────────┐
│  Layer 7  Integration                                      │
│  Layer 6  Interface                                        │
│  Layer 5  Review                                           │
│  Layer 4  Conformance                                      │
│  Layer 3  Execution                                        │
├════════════════════════════════════════════════════════════┤
│  Layer 2  Intent           (Intent 起草、Plan 生成)        │
│  Layer 1  Knowledge        (Constitution overlay, Done framework) │
│  Layer 0  Identity                                         │
└────────────────────────────────────────────────────────────┘
```

### 3.2. 2 つの Plan ── 階層的な計画モデル

**Intent-level plan** (`plan.md`) ── Layer 2 で生成、**人間が必ず承認** する

**Bead-level plan** (`<worktree>/.loom/bead-plan.md`) ── Layer 3 で Bead 起動時、Claude Code plan mode に委譲、**default は自動承認** (`review_each_bead = false`)

両者で review の必要性が異なる。詳細は Section 12.10 (Plan review philosophy) を参照。

### 3.3. Plan-Exec ループの循環構造

```
Intent → loom plan → 人間 approve → loom exec → 並列 Bead 実行
                                                        ↓
                              Bead 内発見 → learnings.md (自律)
                                                        ↓
                              Spec/Intent 影響 → escalate
                                                        ↓
                              Intervention queue → loom respond
                                                        ↓
                              上流修正 → loom exec --resume → (循環)
```

### 3.4. Constitution の階層構造

Constitution は overlay 群として構成され、CLAUDE.local.md の階層配置で path-scoped 適用される。

詳細は Section 5、12.8 を参照。

### 3.5. Done の 3 階層

| 階層 | 業界概念 | 性質 | 判定者 |
|------|---------|------|--------|
| **Bead Done** | Scrum の Definition of Done (DoD) | プロジェクト共通の品質ゲート | Loom (機械的) |
| **Spec Done** | Acceptance Criteria | Spec ごとの機能要件 | Loom + verification |
| **Intent Done** | User Acceptance Test (UAT) | Intent ごとの Success Criteria | 主に人間 |

詳細は Section 5 を参照。

### 3.6. Personal/Team Phase の二重構造

Personal phase では `git status` を一切汚さない。`loom promote` で項目ごとに公開度を選んで昇格する。

### 3.7. 中心ユニット ── Intent + Agent Run

- **Intent** — 人間の判断単位
- **Agent Run** — AI の実行単位 (Plan agent と Exec agent)

---

# Part III — Detailed Architecture

## 4. Layer 0 — Identity

### 責任

Loom が「自分はいまこのリポジトリのこのフェーズにいる」を認識する基礎。

### 構成要素

**Repository identifier**: `git remote get-url origin` から生成する slug。

**Configuration cascade**:
1. `<cwd>/.loom/project.toml` (team phase)
2. `~/.config/loom/projects/<repo-id>/project.toml` (personal phase)
3. なければ `loom init --personal` を促す

### データモデル

```toml
[project]
name = "string"

[languages.<lang>]
paths = ["path", ...]

[commands]
test = "pnpm test"
lint = "pnpm lint"
typecheck = "pnpm typecheck"
format = "pnpm format"

[verification.test]
command = "pnpm test {pattern}"

[verification.integration]
command = "pnpm test:integration {pattern}"

[verification.e2e]
command = "pnpm test:e2e {pattern}"

[verification.bench]
command = "pnpm bench {pattern}"
parse_output = "duration_ms"

[verification.manual]
type = "checkbox"

[harness]
preset = "balanced"
max_retries = 3
token_budget_per_bead = 50000
token_budget_per_intent = 200000
max_beads_per_intent = 15
monthly_budget = 1000000
max_escalations_per_bead = 3

[bead.dod]
required = ["test"]  # Phase 1

[plan]
# Intent-level plan は常に人間 review (設定不可)
# Section 12.10 (Plan review philosophy) 参照
review_each_bead = false

[constitution]
default = ["00-mission.md", "10-architecture.md", "20-typescript.md"]

[constitution.overlays."apps/api"]
overlays = ["30-api-patterns.md", "35-auth.md"]

[constitution.overlays."apps/web"]
overlays = ["40-frontend.md"]

[adr]
existing_dir = "./docs/adr"
new_target = "./docs/adr"
personal_prefix = "LOOM-ADR-"

[pr.granularity]
default = "spec"
```

---

## 5. Layer 1 — Knowledge

### 責任

プロジェクトの持続する記憶の **storage と access**、および **Done の判定基準** の保持。

### Knowledge の 4 種類

| 概念 | 寿命 | 数 | 何を書く | Mutability |
|------|------|---|---------|-----------|
| **Constitution** | プロジェクトの一生 | overlay 群 (5-20 個) | 不変原則、What | 編集可能だが稀 |
| **Intent** | 機能・リファクタ単位 | 多数 | 目的、成功条件、制約 | 編集可能 |
| **Spec** | 実装単位 | Intent から派生 | 具体的な仕様 | 編集可能、完了で閉じる |
| **ADR** | 1 つの判断の記録 | 多数 | なぜその決定をしたか、Why | **Immutable** |

### Constitution

What (現在の制約・原則) のみを書く、overlay 群として構成。Why は ADR、How は Spec / 別文書。詳細は Section 12.8 を参照。

### Done の 3 階層

#### Bead Done = Definition of Done (DoD)

Scrum の DoD に相当、**プロジェクト共通の品質ゲート**。Stop hook で format/lint/typecheck/test を順次実行。

```toml
[bead.dod]
required = ["test", "lint", "typecheck", "format"]
```

#### Spec Done = Acceptance Criteria

Spec ごとの機能要件、Spec.md の `acceptance_criteria` + verification で machine-checkable。

```yaml
acceptance_criteria:
  - description: "CSV format で export 可能"
    verification: "test:export_csv_format"
  - description: "1000 タスク 3 秒以内"
    verification: "bench:export_1k_tasks"
    threshold: "< 3000ms"
```

#### Intent Done = User Acceptance Test (UAT)

Intent ごとの Success Criteria、人間判断を含む。E2E や manual UAT を含めて運用後の verification も可能。

```yaml
success_criteria:
  - description: "ユーザーが迷わず操作できる"
    verification: "manual:ux_review"
  - description: "1000 タスクまで 3 秒以内"
    verification: "bench:export_1k_tasks"
```

### Verification system

`[verification.<type>]` で project.toml に拡張可能。組み込みで test/integration/e2e/bench/manual を提供。

### ADR の性質

ADR は **Record (記録)** であり、**immutable** (Michael Nygard の原典に従う)。状況が変わった時は新規 ADR で `Supersedes ADR-NNNN` を明示。Loom と既存 ADR の関係:

- 既存 ADR (`docs/adr/*.md`): read-only 参照
- 新規 ADR: `LOOM-ADR-*` prefix で user-scope
- Promote 時に正式番号 (ADR-NNNN) で昇格

### LEARNINGS

実装中に agent が `<worktree>/.loom/learnings.md` に追記。Stop hook で user-scope に永続化。

---

## 6. Layer 2 — Intent

### 責任

人間の判断を構造化して保持し、**Plan の生成、Spec/Bead の派生、ADR の派生、Knowledge の Agent への注入** を担う。

### 構成要素

**Intent CRUD** — `loom intent new`, `edit`, `promote-status`, `close`, `abandon`

**Plan generation** — `loom plan INT-001` で Spec/Bead の分割案 + acceptance_criteria の draft を生成、**人間が必ず承認** (Section 12.10 参照)

**ADR derivation** — Decision Log の `[significant]` から `LOOM-ADR-*` を派生

**Intent Graph** — 動的計算で可視化

**Knowledge injection to Agent** — 階層型 CLAUDE.local.md と worktree 内 `.loom/`

**Status machine**: draft → active → achieved / abandoned

---

## 7. Layer 3 — Execution

### 責任

承認された Plan を読み、Bead を並列・依存解決付きで実行する。Bead-level plan は Claude Code の plan mode に委譲。

### Operating Principle

- コードを書かせる動作は常に async
- 実装中の発見は **必ず報告される** (escalation プロトコル)
- Plan-Exec ループは循環的

### Bead execution flow (v8 で具体化)

Bead 起動を **2 段階** に分ける (Q13 decision)。

**Stage 1: Plan generation (非対話、短時間)**

```bash
$ cd <worktree> && claude -p --permission-mode plan \
    "Read .loom/intent.md, .loom/spec.md, and relevant CLAUDE.local.md files.
     Plan implementation for this Bead.
     Write the plan to .loom/bead-plan.md following the template at .loom/bead-plan-template.md.
     Then exit cleanly."
```

- `-p` で非対話実行
- `--permission-mode plan` で plan mode、ファイル書き込みは template 経由の `.loom/bead-plan.md` のみ
- 完了 → exit

**Stage 1.5: Plan review (オプション)**

- `review_each_bead = false` (default): 自動進行
- `review_each_bead = true`: Loom が一時停止、人間に通知、`loom respond BD-N --approve-plan` で Stage 2 起動

**Stage 2: Implementation (detached tmux、長時間)**

```bash
$ cd <worktree> && tmux new-session -d -s loom-BD-N \
    "claude --permission-mode acceptEdits"
```

Initial prompt (tmux send-keys で送信):
```
Read .loom/bead-plan.md and implement accordingly.
Run tests before declaring completion.
If you discover that the plan needs revision, use request-human-input tool.
```

**Bead state machine**:

```
ready → implementing → met-dod (DoD pass)
                          ↓
                       reviewed (Stage B 通過)
                          ↓
                spec-acceptance-met (Spec の AC pass)
                          ↓
                 intent-uat-passed (Intent の UAT pass)
                          ↓
                       approved (PR 作成可能)
```

### Bead-level plan template

Loom が `<worktree>/.loom/bead-plan-template.md` を provide:

```markdown
---
bead_id: <BD-ID>
intent_id: <INT-ID>
spec_id: <SPEC-ID>
---

# Bead Plan: <title>

## Files to modify
## Files to create
## Approach
## Tests to add or modify
## Edge cases
## Verification (which acceptance criteria does this contribute to)
## Estimated effort
```

### 7.6. Escalation プロトコル

(v5/v6 と同じ、Bead 内 (A) は自律対応、Spec/Intent 影響 (B-F) は `request-human-input` で escalate)

### Sync operations

| Operation | Purpose |
|-----------|---------|
| `loom attach <task-id>` | tmux session に接続 |
| `loom chat [--context <id>]` | sync 議論 |
| `loom debug <task-id>` | 問題分析 |
| `loom respond <task-id> ...` | Escalation への応答 |

---

## 8. Layer 4 — Conformance

PostToolUse hook、fitness functions、intervention queue (5 detectors)、loop prevention。

DoD check (Stop hook で format/lint/typecheck/test 実行) は Conformance Layer の中核機能。

---

## 9. Layer 5 — Review

3 階層 Done に対応した review pipeline:

- **Bead Stage B**: 5 並列 AI reviewer (quality, performance, test-coverage, docs, security)
- **Spec Acceptance Check**: Loom が verification を自動実行
- **Intent UAT Check + Strategic Review Document**: 人間が確認、`loom done` で approved

---

## 10. Layer 6 — Interface

### コマンド体系 ── 4 カテゴリ

**Category I: Judgment**
```
loom intent new [--from-linear <id>]
loom intent edit <id>
loom intent list
loom intent promote-status <id> --to <status>
loom adr propose --intent <id>
```

**Category II: Plan & Exec**
```
loom plan <intent-id>
loom plan <intent-id> --review / --diff / --revise / --approve
loom exec <intent-id>
loom exec <intent-id> --resume / --abort
```

**Category III: Exception**
```
loom attach <task-id>
loom chat [--context <intent-id>]
loom debug <task-id>
loom ask <task-id> <question>
loom revise <task-id> <instruction>
loom respond <task-id> --accept / --reject / --revise-intent / --replan-spec / --abort
loom respond <task-id> --approve-plan      # v8 新規: review_each_bead = true 時の Bead plan 承認
```

**Category IV: Observation**
```
loom watch
loom status
loom ready
loom graph <intent-id>
loom review <task-id>
loom verify <spec-id|intent-id>
loom done <intent-id> [--force]
```

---

## 11. Layer 7 — Integration

Linear MCP、GitHub MCP、Sidecar Index。

---

# Part IV — Cross-cutting Concerns

## 12. 横断的な設計

### 12.1. Promote

個別項目ごとに公開度を選択。

### 12.2. 参照方向

Storage: artifact → Intent。View: 動的計算。

### 12.3. Knowledge の AI agent への注入

階層型 CLAUDE.local.md と worktree 内 `.loom/` 方式。

### 12.4. 設定の 3 層構造

User / Project / Branch。

### 12.5. ADR の派生フロー

Intent.md Decision Log → `loom adr propose` → `LOOM-ADR-*` → `loom promote` で正式番号。

### 12.6. Plan as a tangible artifact

Terraform `plan` → `apply` パターン。

### 12.7. Escalation as first-class operation

Agent → Loom → 人間の協調プロトコル。

### 12.8. Constitution overlay system

階層型 CLAUDE.local.md による path-scoped 適用。

### 12.9. Done framework

3 階層 Done と verification system による拡張性。

### 12.10. Plan review philosophy (v8 で新規)

Loom は plan review について、業界の 3 つの立場を踏まえて **選択的レビュー (立場 C)** をデフォルトとする。

#### 業界の 3 つの立場

| 立場 | 主な提唱者 | 主張 |
|------|----------|------|
| **A. 必須レビュー** | Anthropic Claude Code、Blink、Claude Directory | Plan で直すのが最も安い、artifact 化で批判可能、並列を成立させるゲート |
| **B. レビュー不要** | OpenAI Codex / Symphony | human attention がボトルネック、agent-to-agent review に置換、強力な CI が前提 |
| **C. 選択的レビュー** | Martin Fowler、Harness Worker Agents、Red Hat、Adnan Masood | タスクの性質と並列度によって選択、approval gate を設定可能に |

#### 共通する原則

3 立場が分かれる中で、共通する原則:

1. **Plan は artifact として独立しているべき** ── chat の中ではなくファイル / 構造化データ
2. **Plan review を skip するなら、強い CI が必須** ── Symphony の警告「CI が regression を通すと merrily merge する」
3. **Review bottleneck は移動するだけ** ── plan review を skip しても PR review に bottleneck が残る
4. **タスク粒度と並列度がトレードオフを決める** ── 並列度 3-5 で human review が現実的、10+ で agent-to-agent 必須

#### Loom の選択

**Intent-level plan**: 常に人間 review (`loom plan --approve` 必須、設定不可)
- 戦略的判断点
- Strategic Review Document の基盤
- ここで間違うと downstream 全部が間違う
- 立場 A 寄り

**Bead-level plan**: `review_each_bead` で選択可、default は false
- 戦術的判断、Stage A (DoD) と Stage B (5 並列 reviewer) で品質確保
- 立場 C (選択可能) を採用
- default false は立場 B (agent-to-agent) 寄り、変えれば立場 A 寄りに

#### `review_each_bead = true` 推奨場面

- 不慣れなコードベース、新規プロジェクト
- 認証・決済・データ操作などの高リスク領域
- 並列度 3-5 程度の小〜中規模プロジェクト
- Loom 導入直後の信頼構築期間

#### Bottleneck 移動への対策

Spec acceptance criteria と Intent UAT を verification system で機械化することで、review を別の段階に「移動」するだけでなく「機械化」する戦略を取る。これにより review bottleneck の総量を実際に削減する。

---

# Part V — Implementation Strategy & Technology

## 13. 実装の順序

**Phase 1**:
- Core (Layer 0-2) の最小機能
- `loom init`, `loom intent new`, `loom plan`, `loom exec` 最小版
- 2 段階 session 起動 (Stage 1: plan / Stage 2: implementation)
- Bead-level plan template の provide
- DoD は test のみ、Spec/Intent acceptance は人間が手動チェック

**Phase 2**:
- Plan 機能の充実、Bead-level plan の review_each_bead 機能
- Escalation プロトコル
- Verification system 最小実装 (test type)

**Phase 3**:
- loom-conform (Layer 4)
- DoD に format/lint/typecheck を統合
- Verification に integration/bench 追加

**Phase 4**:
- loom-cli Category III/IV、loom-tui
- `loom verify` コマンド

**Phase 5**:
- loom-review (Stage B、Strategic Review Document)
- Intent UAT チェックリスト
- Verification に e2e/manual 追加

**Phase 6**: Integration と polish

## 14. Technology Stack

Rust + cargo workspace + 主要 crate (clap, tokio, gix, ratatui, reqwest, beads-rust, etc.)。Distribution: `cargo-dist` + Homebrew tap。

## 15. Decisions Made

### Q11 — `.claude/` ディレクトリの汚染問題 (DECIDED in v6)

階層型 CLAUDE.local.md + worktree 内 `.loom/` 方式。

### Q12 — モノレポでの Constitution 階層 (DECIDED in v6)

Constitution overlay 群 + project.toml `[constitution.overlays]` 宣言。

### Q13 — Bead-level plan mode の起動方法 (DECIDED in v8)

**採用**: 案 P3 ── 2 段階 session 起動

- **Stage 1 (Plan)**: `claude -p --permission-mode plan` で非対話実行、`.loom/bead-plan.md` を生成
- **Stage 1.5 (Optional Review)**: `review_each_bead = true` なら一時停止、人間が `loom respond --approve-plan` で進行
- **Stage 2 (Exec)**: detached tmux + `claude --permission-mode acceptEdits`、Initial prompt で bead-plan.md を読ませる
- **Plan template**: Loom が `.loom/bead-plan-template.md` を provide

**規範的根拠** (Section 12.10):
- Intent-level plan は立場 A (必須レビュー)
- Bead-level plan は立場 C (選択可能)、default は立場 B 寄り (agent-to-agent)

**Phase 1 開始前検証** (90 分):
- `claude -p --permission-mode plan` の動作
- Plan mode で `.loom/bead-plan.md` への write 許可
- Stage 2 で bead-plan.md を context に読ませる方法 (initial prompt、CLAUDE.local.md import、または `@` 参照)
- Detached tmux + acceptEdits の permission prompt 検出
- Claude Code の最低 version 要件

### Q14 — Bead の「完了」判定 (DECIDED in v7)

3 階層 Done として整理:
- Bead Done = Scrum DoD
- Spec Done = Acceptance Criteria
- Intent Done = UAT

Verification system でプロジェクトごとに拡張可能。

---

**Critical 4 (Q11/Q12/Q13/Q14) は v8 で完了**。Phase 1 の設計判断は揃った。残るは Important / Moderate の TBD で、これらは実装中に decide できる。

## 16. Open Questions

### ★★ Important (Phase 2-3 までに decision が必要)

Q1, Q2, Q3, Q4, Q5, Q15, Q16, Q19, Q20, Q21, Q22, Q23, Q24, Q25, Q26 (前 version から継続)

### ★ Moderate (Phase 4-5 までに decision が必要)

Q6, Q7, Q8, Q9, Q10, Q17, Q18, Q27

---

# Part VI — References

## 17. 影響を受けた事例と人物 (v8 で更新)

**Harness engineering 系**:
- **Steve Yegge** — Beads, Gas Town, Developer Agent Evolution Model
- **Geoffrey Huntley** — Ralph Loop, harness engineering
- **Damian Galarza** — Linear-Driven Agent Loop with Claude Code
- **Martin Fowler / Birgitta Böckeler** — Harness engineering for coding agent users
- **HumanLayer (Dex Horthy)** — CLAUDE.md, Harness Engineering, "Skill Issue"
- **Anthropic** — Effective harnesses for long-running agents、Claude Code 公式 docs (plan mode、auto mode)
- **OpenAI (Ryan Lopopolo)** — Harness engineering ("Humans steer. Agents execute.")、Symphony
- **Mitchell Hashimoto** — Harness engineering 用語の発祥
- **Adnan Masood** — Agent Harness Engineering: The Rise of the AI Control Plane
- **Viv Trivedy** — Anatomy of an Agent Harness
- **Augment Code** — Harness Engineering Best Practices
- **Addy Osmani** — Agent Harness Engineering
- **Sakasegawa** — Harness Engineering Best Practices 2026

**Plan review philosophy 系 (v8 で追加)**:
- **Claude Directory** — Claude Code Plan Mode (2026) ガイド
- **Blink Blog** — Plan Mode が 90% のミスを防ぐ
- **Armin Ronacher** — Plan mode の批判的検討 (YOLO mode 派)
- **MindStudio** — Plan review bottleneck の警告

**ADR 系**:
- **Michael Nygard** — ADR (Architecture Decision Records, immutable record)

**Done framework 系**:
- **Scrum Guide** — Definition of Done

**Spec-driven 系**:
- **GitHub Spec Kit**
- **伊藤さん (TechDoctor blog)** — AI 時代のチケットと Intent

**Industry trends**:
- **DORA** — State of AI-assisted Software Development 2025
- **Linear** — "Issue tracking is dead"
- **OWASP LLM06:2025** — Excessive Agency

## 18. Glossary

- **Harness** — AI agent を ship 可能なシステムに変換する scaffold 全体
- **Intent** — 人間が判断する単位
- **Agent Run** — AI が実行する 1 セッション
- **Spec** — Intent を実現する具体的仕様
- **Plan (Intent-level)** — `loom plan` の出力、**常に人間 review 必須**
- **Bead Plan (Bead-level)** — Claude Code plan mode が生成、**default は自動承認**
- **Constitution** — プロジェクト全体の不変原則、overlay 群として構成
- **Constitution overlay** — Constitution を構成する markdown ファイル
- **ADR** — Architecture Decision Record、immutable な Record
- **Bead** — Beads システムにおける単一タスク
- **Sidecar Index** — artifact ID → Intent ID のマッピング
- **Promote** — Personal phase から team phase への昇格
- **Personal-first** — 個人で始められ、チームに昇格できる性質
- **Async by default** — コードを書かせる動作は常に async job
- **Decision Log** — Intent.md 内の判断記録セクション
- **Plan/Exec separation** — Intent-level plan は人間承認、exec は async
- **Escalation** — Agent が `request-human-input` で上流変更を要求
- **Plan-Exec cycle** — 実装の発見が上流に戻る循環構造
- **CLAUDE.local.md** — Claude Code 公式の gitignored エントリポイント
- **DoD (Definition of Done)** — Scrum 由来、Bead レベルの品質ゲート
- **Acceptance Criteria** — Spec レベルの機能要件、verification 付き
- **UAT (User Acceptance Test)** — Intent レベルの最終確認
- **Verification system** — project.toml で拡張可能な check 仕組み
- **2-stage session launch (v8)** — Bead 起動を Plan stage と Exec stage に分離する Q13 の実装
- **review_each_bead (v8)** — Bead-level plan を人間 review するかの設定、default false
- **Plan review philosophy (v8)** — Loom が選択的レビュー (立場 C) を採用する規範
