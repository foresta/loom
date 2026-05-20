# Loom

> AI 時代の harness ツール — Intent を経糸 (たていと) に、Agent Run を緯糸 (よこいと) に。

[![Status](https://img.shields.io/badge/status-pre--alpha-red)](https://github.com/foresta/loom)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-orange)](https://www.rust-lang.org/)

**Loom** は AI 時代の個人開発者向けの harness ツールです。Phase 単位で段階的に開発しています。

🇬🇧 **English README**: [README.md](README.md)

---

## ⚠️ ステータス: Pre-alpha (設計完了、実装これから)

このリポジトリには設計ドキュメントと開発中の実装が含まれます。**まだ install できるものはありません。** 今すぐ使えるツールを探している方は、後でまた来てください。

現時点で存在するもの:

- ✅ 詳細な設計ドキュメント ([docs/design.md](docs/design.md))
- 🚧 Phase 1 の実装 (開始中)
- ⏳ その他すべて

進捗を追いたい方は star してください。Contribute したい方は、まず設計ドキュメントを読んでから [CONTRIBUTING.md](CONTRIBUTING.md) (まだ無い) へ。

---

## Loom が目指すもの

Loom は単純な前提に立っています ── AI 時代のボトルネックはコードを書くことではなく、人間の思考の構造化と、複数の AI agent の調整である、と。

目指すのは、以下を可能にするツールです:

- チケットを次々こなすのではなく、長寿な単位 (Intent) で思考する
- 複数の AI agent を並列実行しつつ、それぞれの状況を見失わない
- 人間の判断と AI 実行の間に machine-checkable な gate を置く
- 変更を戦略的にレビューする (PR 30 分ではなく、機能 5 分)

想定するループ:

```
Intent (人間の思考、長寿)
   ↓
Plan (人間が承認する設計図)
   ↓
Bead (AI 実行、並列) → DoD check
   ↓
Spec acceptance verification (機械チェック)
   ↓
Intent UAT (人間 + 自動)
   ↓
Strategic Review Document → PR
```

各境界には machine-checkable な gate があります。人間が何が重要かを決め、AI が実行し、Loom が糸が絡まないようにします。


---

## Roadmap

Loom は 6 つの phase で段階的に作ります。各 phase は単独で意味があります。

### Phase 1 — Core (🚧 進行中)

1 Intent / 1 Bead で Loom を使い始められる最小版。

- [ ] `loom init --personal` — プロジェクト初期化 (personal phase、チーム設定不要)
- [ ] `loom intent new` — Intent 作成 (構造化された front matter を持つ markdown)
- [ ] `loom plan <intent-id>` — AI で Plan 生成、人間承認必須
- [ ] `loom exec <intent-id>` — 1 Bead を worktree で起動、Claude Code を 2 段階 (plan + exec) で実行
- [ ] `loom watch` — 現在状態を確認 (text-based、TUI は後で)

Phase 1 に含まれない: 並列 Bead、Escalation、コードレビュー、各種統合、その他全て

### Phase 2 — 並列化と調整 (⏳ 計画)

- [Steve Yegge の Beads](https://github.com/sjyegg/beads) による並列 Bead (依存解決つき task store)
- Escalation プロトコル (`request-human-input` カスタムツール、`loom respond` で対応)
- Bead 単位 review の `review_each_bead` 切り替え
- Verification system 基盤 (最初は test type のみ)

### Phase 3 — Conformance (⏳ 計画)

- DoD check を format/lint/typecheck/test に拡張 (現在は test のみ)
- Verification system に integration/bench を追加
- Fitness function のための hook
- ループ検出

### Phase 4 — Interface (⏳ 計画)

- `loom watch` の TUI 化 (text のみから昇格)
- CLI の完全実装 (sync 操作、debug コマンド)
- `loom verify <spec-id>` と `loom verify <intent-id>` コマンド

### Phase 5 — Review (⏳ 計画)

- Stage B AI reviewer (5 並列: quality、performance、test-coverage、docs、security)
- Strategic Review Document 生成
- Intent UAT チェックリスト (deferred item 対応)
- Verification system に e2e/manual を追加

### Phase 6 — Integration (⏳ 計画)

- Linear MCP 統合 (チケット ↔ Intent)
- GitHub MCP 統合 (Strategic Review Document を含む PR 作成)
- Neovim plugin
- Team phase (`loom promote` で personal → team 移行)

### v1.0.0 (⏳ 将来)

- Production-ready
- Cross-platform (Windows 含む)
- Stable plugin API

---

## 設計 (決まっていること)

Loom はまだほとんど実装されていませんが、設計は詳細に詰めてあります。重要な決定:

### Intent + Bead を 2 種類の単位に

人間は **Intent** (長寿、少数) で思考。AI は **Bead** (短寿、多数) で実行。Loom が両者を legible に保ちます。

### 階層型 Constitution overlay

1 つの巨大な AGENTS.md / CLAUDE.md ではなく、Constitution を overlay に分割し、Claude Code の CLAUDE.local.md 階層機能で path-scoped に適用。モノレポでは `apps/api/` 配下だけが API 関連ルールを読み込みます。

### 3 階層 Done フレームワーク

| 階層 | 業界の概念 | 判定者 |
|------|----------|--------|
| Bead Done | Scrum の Definition of Done | Loom (機械的) |
| Spec Done | Acceptance Criteria | Loom + verification system |
| Intent Done | User Acceptance Test (UAT) | 主に人間 |

### 選択的 plan review

Plan review に関する業界の対立 (Anthropic の plan-mode-first vs OpenAI Symphony の agent-to-agent) に対する Loom の立場:

- **Intent レベルの plan**: 常に人間 review
- **Bead レベルの plan**: 選択可 (プロジェクト設定)、default は agent-to-agent

### 2 段階の Bead 実行

各 Bead は 2 段階で動きます: 非対話の plan stage (Claude Code の `--permission-mode plan`) と、それに続く実装 stage (detached tmux で `--permission-mode acceptEdits`)。

全体像は [docs/design.md](docs/design.md) を参照。

---

## なぜこれが必要なのか

Harness engineering 界隈は急速に進化しています (OpenAI の Symphony、Anthropic の Plan Mode、Cursor agents 等)。しかし多くのツールは以下のいずれかをターゲットにしています:

- **企業チーム** (Symphony、Harness Worker Agents) ── 重量級、集中型、大規模チーム向け
- **エディタ統合** (Cursor、Cline) ── 編集体験中心、複数 Intent の思考には不向き
- **単一 session** (Claude Code 単体) ── 1 タスクには優秀、並列作業には弱い

Loom は **モノレポを扱う個人開発者** という gap を埋めます。以下を必要とする層:

- Local-first、インフラ不要
- Personal-first (1 人で始めて、後でチームに展開)
- 1 session 内ではなく、複数 session を貫く構造
- 既存ツールとの組み合わせ (Claude Code、Beads、Linear、tmux)、置き換えではなく

これらの制約があなたの状況に合わない場合、Loom は適切なツールではないかもしれません。Symphony、Claude Code 直接、[Augment Code](https://www.augmentcode.com/) を検討してください。

---

## ドキュメント

- **[DesignDoc](docs/design.md)** ── 完全なアーキテクチャ (v8)

---

## 謝辞

Loom は多くの人々とプロジェクトのアイデアを統合しています:

**Harness Engineering**

- [Mitchell Hashimoto](https://mitchellh.com/) ── 「harness engineering」を命名
- [Ryan Lopopolo / OpenAI](https://openai.com/index/harness-engineering/) ── 体系化
- [Steve Yegge](https://steve-yegge.medium.com/) ── Beads、Developer Agent Evolution
- [Geoffrey Huntley](https://ghuntley.com/) ── Ralph Loop
- [Martin Fowler / Birgitta Böckeler](https://martinfowler.com/articles/harness-engineering.html) ── 個人開発者向け harness 理論
- [HumanLayer (Dex Horthy)](https://www.humanlayer.dev/) ── 「Skill Issue」harness patterns
- [Anthropic](https://code.claude.com) ── Claude Code、Plan Mode

**影響を与えた概念**

- [Michael Nygard](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions) ── Architecture Decision Records (immutable)
- [Scrum Guide](https://scrumguides.org/) ── Definition of Done
- [TechDoctor blog](https://blog.tech-doctor.com/) ── AI 時代の単位としての Intent

**Loom が組み合わせて使うツール**

- [Claude Code](https://code.claude.com)、[Beads](https://github.com/sjyegg/beads)、[Linear](https://linear.app)、[tmux](https://github.com/tmux/tmux)、[neovim](https://neovim.io)

**前身**

- [ctt](https://github.com/foresta/ctt) ── Loom の系譜はここから、軽量な代替として継続保守中

---

## License

[MIT](LICENSE) © foresta

---

*この README は Loom と共に進化します。Phase 1 が release されたら Installation と Quick Start セクションが追加されます。Phase 6 が release されたら、Roadmap は Changelog になります。*
