# Fusion IME

[繁體中文](README.md) · **English**

Type Cangjie 3, Cangjie 5 and English in one candidate bar without switching languages. Try `wirm` for 國／国, `zb` for 明 with `z` standing in for a forgotten root, or `functoin` for `function`.

## Choose an x86-64 test build

`main` is a public test baseline, **not a stable release**. To try typing without changing your system input method, choose the command-line interface (CLI).

Sign in to GitHub, choose a successful [main build](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml?query=branch%3Amain), download the matching **Artifacts** entry below and extract it completely. Artifacts expire after 30 days. **Code → Download ZIP** contains source only.

| Environment | Artifact | Next step |
|---|---|---|
| Windows terminal | `keyboard-Windows-x64` | Double-click `Start.cmd` and follow the [CLI guide](TESTING.en.md) |
| Linux terminal | `keyboard-Linux-x64` | Run `chmod +x keyboard Start.sh && ./Start.sh` in the extracted folder |
| Ubuntu 24.04 GNOME + IBus | `Fusion-Linux-x64-IBus-test` | Use the `.deb` and [installation and removal guide](UBUNTU.en.md) |
| Arch KDE Plasma or GNOME + IBus | Same Linux IBus artifact | [Build on Arch](arch/SETUP.en.md) from the `.tar.gz`, not the Ubuntu package. Both desktops still need native testing |

**First run:** Dictionaries are not bundled. Enter `y` to fetch only missing files from pinned upstreams (15.32 MiB for all seven), `i` to [import matching originals you may use offline](DICTIONARY_INSTALLATION.en.md), or Enter to cancel. Once set up, typing works offline. For IBus, run `fusion-setup` separately for each account without `sudo`. Do not switch keyboards until it succeeds.

**Windows system input:** The [TSF engineering branch](https://github.com/Jeff-WHY/Fusion_IME/tree/codex/windows-tsf-preview) supports registration-free tests. It is not an installer for a Win+Space input method.

## Development and licensing

- [Status and remaining checks](TODO.en.md) · [Historical test results](docs/history/validation.en.md) · [Ranking feedback](RANKING_FEEDBACK.en.md)
- [Build and modules](DEVELOPMENT.en.md) · [Git and handoff](GIT_WORKFLOW.en.md) · [Maintenance rules](AGENTS.en.md) · [Requirements](keyboard_requirements.en.md) · [Design](FUSION_ARCHITECTURE.en.md) · [Research](research/README.en.md)
- Original code: [MIT](LICENSE). Dictionaries and other dependencies retain their own terms: [sources](DICTIONARY_SOURCES.en.md) · [third-party notices](THIRD_PARTY_NOTICES.en.md) · [licensing checklist](LICENSING.en.md).
