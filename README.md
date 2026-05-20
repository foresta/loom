# Loom

> A harness for the AI era — Intent as warp threads (経糸), Agent Run as weft threads (緯糸).

[![Status](https://img.shields.io/badge/status-pre--alpha-red)](https://github.com/foresta/loom)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-orange)](https://www.rust-lang.org/)

**Loom** is a harness tool for individual developers in the AI era. It's being built in the open, one phase at a time.

🇯🇵 **日本語の README**: [README.ja.md](README.ja.md)

---

## ⚠️ Status: Pre-alpha (design phase complete, implementation just starting)

This repository contains a design document and an emerging implementation. **There is nothing installable yet.** If you're here looking for a tool to use today, please come back later.

What exists right now:

- ✅ A detailed design document ([docs/design.md](docs/design.md))
- 🚧 Phase 1 implementation (starting)
- ⏳ Everything else

If you want to follow along, star this repo. If you want to contribute, read the design document first, then [CONTRIBUTING.md](CONTRIBUTING.md) (when it exists).

---

## What Loom will be

Loom is built on a simple premise: in the AI era, the bottleneck is no longer writing code — it's the structure of human reasoning and the orchestration of multiple AI agents.

The goal is a tool that lets you:

- Reason in long-lived units (Intents) instead of jumping ticket to ticket
- Run multiple AI agents in parallel without losing track of what each is doing
- Have machine-checkable gates between human judgment and AI execution
- Review changes strategically (5 minutes for a feature, not 30 minutes for a PR)

The intended loop:

```
Intent (human reasoning, long-lived)
   ↓
Plan (human-approved blueprint)
   ↓
Beads (AI execution, parallel) → DoD check
   ↓
Spec acceptance verification (machine-checkable)
   ↓
Intent UAT (human + automated)
   ↓
Strategic Review Document → PR
```

Each boundary has machine-checkable gates. Humans decide what matters; AI executes; Loom keeps the threads from tangling.

---

## Roadmap

Loom is being built in 6 phases. Each phase is meaningful on its own.

### Phase 1 — Core (🚧 in progress)

The minimum that lets you use Loom for one Intent with one Bead.

- [ ] `loom init --personal` — initialize a project (personal phase, no team setup)
- [ ] `loom intent new` — create an Intent (markdown file with structured front matter)
- [ ] `loom plan <intent-id>` — generate a Plan via AI, human approval required
- [ ] `loom exec <intent-id>` — dispatch one Bead in a worktree, run Claude Code in two stages (plan + exec)
- [ ] `loom watch` — see current state (text-based, TUI comes later)

Phase 1 doesn't include: parallel Beads, escalation, code review, integrations, anything else.

### Phase 2 — Parallelism & Coordination (⏳ planned)

- Parallel Beads via [Steve Yegge's Beads](https://github.com/sjyegg/beads) (dependency-aware task store)
- Escalation protocol (`request-human-input` custom tool, `loom respond` for handling)
- `review_each_bead` toggle for per-Bead human review
- Verification system foundation (test type only initially)

### Phase 3 — Conformance (⏳ planned)

- DoD checks expanded to format/lint/typecheck/test (currently test-only)
- Verification system expanded with integration/bench types
- Hooks for fitness functions
- Loop detection

### Phase 4 — Interface (⏳ planned)

- TUI for `loom watch` (replacing text-only)
- Full CLI surface (sync operations, debug commands)
- `loom verify <spec-id>` and `loom verify <intent-id>` commands

### Phase 5 — Review (⏳ planned)

- Stage B AI reviewers (5 parallel: quality, performance, test-coverage, docs, security)
- Strategic Review Document generation
- Intent UAT checklist with deferred items
- Verification system expanded with e2e/manual types

### Phase 6 — Integration (⏳ planned)

- Linear MCP integration (tickets ↔ Intents)
- GitHub MCP integration (PR creation with Strategic Review Document)
- Neovim plugin
- Team phase (`loom promote` for personal → team transition)

### v1.0.0 (⏳ future)

- Production-ready
- Cross-platform (including Windows)
- Stable plugin API

---

## Design (what's decided)

Even though most of Loom isn't built yet, the design has been worked out in detail. The key architectural decisions:

### Intent + Bead as the dual unit

Humans reason in **Intents** (long-lived, few). AI executes in **Beads** (short-lived, many). Loom keeps both legible.

### Hierarchical Constitution overlays

Rather than one big AGENTS.md or CLAUDE.md, Constitution rules are split into overlays that apply path-scoped via Claude Code's CLAUDE.local.md hierarchy. For a monorepo, `apps/api/` only loads API-related rules.

### 3-tier Done framework

| Tier | Industry concept | Decided by |
|------|-----------------|------------|
| Bead Done | Scrum's Definition of Done | Loom (mechanical) |
| Spec Done | Acceptance Criteria | Loom + verification system |
| Intent Done | User Acceptance Test (UAT) | Primarily human |

### Selective plan review

Loom takes a position on the industry debate (Anthropic plan-mode-first vs OpenAI Symphony agent-to-agent):

- **Intent-level plans** always reviewed by humans
- **Bead-level plans** reviewed optionally (project setting), agent-to-agent by default

### Two-stage Bead execution

Each Bead runs in two stages: a non-interactive plan stage (Claude Code's `--permission-mode plan`) followed by an implementation stage (`--permission-mode acceptEdits` in detached tmux).

For the full picture, read [docs/design.md](docs/design.md).

---

## Why does this need to exist?

The harness engineering landscape is evolving fast (Symphony from OpenAI, Plan Mode from Anthropic, Cursor agents, etc.), but most tools target one of:

- **Enterprise teams** (Symphony, Harness Worker Agents) — heavy, centralized, designed for large teams
- **Editor integration** (Cursor, Cline) — focused on the editing experience, not on multi-Intent reasoning
- **Single-session use** (Claude Code alone) — excellent for one task, less so for parallel work

Loom occupies the gap for **individual developers running monorepos** who need:

- Local-first, no infrastructure
- Personal-first (start solo, scale to team later)
- Structure across many sessions, not within one
- Composition with existing tools (Claude Code, Beads, Linear, tmux), not replacement

If those constraints don't match your situation, Loom may not be the right tool. Check Symphony, or Claude Code directly, or [Augment Code](https://www.augmentcode.com/).

---

## Documentation

- **[Design Document](docs/design.md)** — Full architecture (v8)

---

## Acknowledgments

Loom synthesizes ideas from many people and projects:

**Harness engineering**

- [Mitchell Hashimoto](https://mitchellh.com/) — coined "harness engineering"
- [Ryan Lopopolo / OpenAI](https://openai.com/index/harness-engineering/) — formalized the discipline
- [Steve Yegge](https://steve-yegge.medium.com/) — Beads, Developer Agent Evolution
- [Geoffrey Huntley](https://ghuntley.com/) — Ralph Loop
- [Martin Fowler / Birgitta Böckeler](https://martinfowler.com/articles/harness-engineering.html) — harness theory for individual developers
- [HumanLayer (Dex Horthy)](https://www.humanlayer.dev/) — "Skill Issue" harness patterns
- [Anthropic](https://code.claude.com) — Claude Code, Plan Mode

**Influential concepts**

- [Michael Nygard](https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions) — Architecture Decision Records (immutable)
- [Scrum Guide](https://scrumguides.org/) — Definition of Done
- [TechDoctor blog](https://blog.tech-doctor.com/) — Intent as a unit in the AI era

**Tools Loom is designed to compose with**

- [Claude Code](https://code.claude.com), [Beads](https://github.com/sjyegg/beads), [Linear](https://linear.app), [tmux](https://github.com/tmux/tmux), [neovim](https://neovim.io)

**Predecessor**

- [ctt](https://github.com/foresta/ctt) — Loom's lineage starts here, still actively maintained as a lightweight alternative

---

## License

[MIT](LICENSE) © foresta

*This README will evolve as Loom does. Once Phase 1 ships, it will gain Installation and Quick Start sections. Once Phase 6 ships, the Roadmap will become a Changelog.*
