# Fusion IME

[繁體中文](README.md) · **English**

Type Cangjie 3, Cangjie 5 and English offline in one candidate bar. Try `wirm` for 國／国 or substitute lowercase `z` for one missing root: `zb` finds 明.

**Try it:** The [CLI](TESTING.en.md) leaves your system input method alone. [Ubuntu setup and removal](UBUNTU.en.md) require `codex/testing-b2`. See the [Windows TSF preview](https://github.com/Jeff-WHY/Fusion_IME/tree/codex/windows-tsf-preview). Neither platform has completed daily desktop acceptance.

**Develop:** [Git and machine handoff](GIT_WORKFLOW.en.md) · [Start here](AGENTS.en.md) · [Progress](TODO.en.md) · [Requirements](keyboard_requirements.en.md) · [Modules](DEVELOPMENT.en.md) · [Design proposal](FUSION_ARCHITECTURE.en.md) · [Research and licenses](research/README.en.md)

`codex/core` is for shared code, not installation. By default `Shift+1`–`Shift+5` select valid predictions after Chinese and preserve symbols after English. `Tab` picks the first after either. R7 inserts only new text, never rewrites stems.
