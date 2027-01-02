# Fusion IME documentation guide

[繁體中文](GUIDE.md) · **English** · [Home](README.en.md) · [GitHub Releases](https://github.com/Jeff-WHY/Fusion_IME/releases)

## Setup, testing and feedback

| I want to… | Read |
|---|---|
| Choose a download and try typing without changing my keyboard | [Download table](README.en.md) · [Windows/Linux CLI examples](docs/install/TESTING.en.md) |
| Install or remove a Linux desktop input method | [Ubuntu GNOME](docs/install/UBUNTU.en.md) · [Arch KDE Plasma/GNOME](arch/SETUP.en.md) |
| Download, verify, import offline or repair dictionaries | [P1 dictionary setup](docs/install/DICTIONARY_INSTALLATION.en.md) |
| Report ranking or typing problems | [Feedback and reproductions](docs/feedback/RANKING_FEEDBACK.en.md). Share public examples only, never private input history |
| Check progress and outstanding platform tests | [Current status](docs/development/TODO.en.md) · [Windows TSF engineering guide](https://github.com/Jeff-WHY/Fusion_IME/blob/codex/windows-tsf-preview/platform/windows/USER_GUIDE.en.md) |

### Fallback download

If the desired build is not on [Releases](https://github.com/Jeff-WHY/Fusion_IME/releases), sign in to GitHub, open [main builds](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml?query=branch%3Amain) and choose the most recent successful run. Under **Artifacts**, choose `Fusion-Linux-x64-IBus-test` for the Ubuntu `.deb` or Arch kit, or `keyboard-Linux-x64` / `keyboard-Windows-x64` for the CLI. These test artifacts expire after 30 days and are separate from release **Assets**.

## License and sources

[MIT for original code](LICENSE) · [Third-party notices and credits](THIRD_PARTY_NOTICES.en.md) · [Seven dictionary sources](DICTIONARY_SOURCES.en.md) · [Licensing and release checklist](LICENSING.en.md) · [License texts](LICENSES/)

## Development and maintenance

- [Requirements and acceptance](docs/development/keyboard_requirements.en.md) define behavior. [Development and modules](docs/development/DEVELOPMENT.en.md) covers builds, tests and boundaries. [Architecture proposals](docs/development/FUSION_ARCHITECTURE.en.md) are not implementation claims.
- [Git ownership and handoff](docs/development/GIT_WORKFLOW.en.md) · [Workspace rules](AGENTS.en.md)
- [Public data research](research/README.en.md) · [Runtime evaluation](research/runtime.en.md)

## History (not installation instructions)

[Past validation](docs/history/validation.en.md) · [Original dictionary design](docs/history/dictionary-design.en.md) · [Retired Rime proposal](docs/history/rime_cangjie_en_guide.en.md)
