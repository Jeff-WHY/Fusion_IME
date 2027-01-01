# Fusion IME

[繁體中文](README.md) · **English**

Type Cangjie 3, Cangjie 5 and English offline in one candidate bar. Try `wirm` for 國／国 or substitute lowercase `z` for one missing root: `zb` finds 明.

**P1 x86-64 test packages:** Open a successful [build](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml) and download `Fusion-Linux-x64-IBus-test` (Ubuntu deb + Arch source kit), or `keyboard-Linux-x64` / `keyboard-Windows-x64` for terminal testing. [Dictionaries and setup](DICTIONARY_INSTALLATION.en.md) · [MIT for original code](LICENSE) · [Third-party notices](THIRD_PARTY_NOTICES.en.md). No bundled dictionaries. Arch KDE and GNOME still need native acceptance.

**Try it:** The [CLI](TESTING.en.md) leaves your system input method alone. [Ubuntu setup and removal](UBUNTU.en.md) cover the IBus package. See the [Windows TSF preview](https://github.com/Jeff-WHY/Fusion_IME/tree/codex/windows-tsf-preview). Neither platform has completed daily desktop acceptance.

**Develop:** [Git and machine handoff](GIT_WORKFLOW.en.md) · [Start here](AGENTS.en.md) · [Progress](TODO.en.md) · [Requirements](keyboard_requirements.en.md) · [Modules](DEVELOPMENT.en.md) · [Design proposal](FUSION_ARCHITECTURE.en.md) · [Research and licenses](research/README.en.md)

`codex/core` is for shared code, not installation. By default `Shift+1`–`Shift+5` select valid predictions after Chinese and preserve symbols after English. `Tab` picks the first after either. R7 inserts only new text, never rewrites stems.
