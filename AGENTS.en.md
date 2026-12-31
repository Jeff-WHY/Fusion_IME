# Workspace language

[繁體中文](AGENTS.md) · **English**

On this branch start with [Windows laptop handoff](WINDOWS_HANDOFF.en.md). The laptop owns TSF; Linux D1 is not its next task. No inherited host permissions.

Reply and write explanations in Traditional Chinese even for English prompts. Give the English term in parentheses on first use, e.g. 萬用字元（wildcard）. Preserve identifiers, commands, filenames, input examples and case.

## Handoff order

1. Check [TODO](TODO.en.md) for the next task, prerequisites and latest verification. Only do what the user requested. A backlog entry is not authorization. Distinguish design review from executable tests.
2. Read the relevant [requirements](keyboard_requirements.en.md) and acceptance criteria, then check [Development](DEVELOPMENT.en.md) for boundaries and open questions. Requirements govern behavior, TODO governs stages, DEVELOPMENT describes implementation. Flag conflicts at equal priority rather than expanding scope.
3. [Research](research/README.en.md) and [runtime assessment](research/runtime.en.md) document evidence and trade-offs, not tasks. The [Rime guide](rime_cangjie_en_guide.en.md) is historical. Do not run its installation or deployment commands. Research output is not product acceptance.
4. Inspect files and changes, run the smallest available test first, then record results and next steps per TODO. Do not depend on temporary paths. Without explicit permission, do not switch input methods, install system packages, restart services or read private history.

## AI-assisted development and maintenance

Users describe behavior; AI writes and maintains most code (vibe coding). Evaluate readability for agents, local edits, offline verification and diagnostics alongside correctness, latency, resources and licensing.

- Make the smallest testable change. Preserve English, platform and voice interfaces without implementing later modules.
- Assess stability, failure impact, idle CPU, memory and key latency for resident components. Separate measurements from estimates; see [runtime](research/runtime.en.md). Reuse reliable tools rather than rewriting for language consistency.
- Use Rust for the core and Chinese, prefer existing C/C++ libraries for English and reserve Python for test scripts. Prefer one language per module, few dependencies, explicit types and data flow. Separate core, providers and frontends. No language bridges or rewrites for unmeasured performance issues.
- Allow offline key replay with fixtures, without switching keyboards or reading history. Add regression cases for behavior changes. Trace ranks to sources and scores; never log real keys by default.
- Give runnable checks, expected and observed results and untested areas. Update documentation with behavior or interface changes.

## Bilingual documentation

Keep `name.md` (Traditional Chinese) and `name.en.md` (English) together. Update content, case IDs and links in both. [TODO.md](TODO.md) is authoritative for progress.
