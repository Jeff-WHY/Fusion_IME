# Fusion IME

[繁體中文](README.md) · **English** · [Documentation guide](GUIDE.en.md)

Type Cangjie 3, Cangjie 5 and English in one candidate bar without switching languages. Try `wirm` for 國／国, `zb` for 明, or `functoin` for `function`.

## [Download the Ubuntu 24.04 installer (.deb)](https://github.com/Jeff-WHY/Fusion_IME/releases/download/v0.1.0-p1/ibus-keyboard-test_amd64.deb)

**Recommended: Ubuntu 24.04 LTS · x86-64 · GNOME + IBus.** P1 is a pre-release. Download the `.deb` directly, no ZIP or build required. [Verify, install and enable the keyboard](docs/install/UBUNTU.en.md) · [All GitHub Releases](https://github.com/Jeff-WHY/Fusion_IME/releases)

In the download folder, after verifying the package, run these commands one at a time. Use `sudo` only for installation.

```bash
sudo apt install ./ibus-keyboard-test_amd64.deb
fusion-setup
fusion-setup check
```

Once all seven files are ready, log out and back in. Under **Settings → Keyboard → Input Sources → Chinese (Hong Kong)**, add **Keyboard Test (倉頡 3/5 + English)**. Keep your original keyboard.

## Other x86-64 downloads

Choose a ZIP below or open **Assets** on the [P1 release page](https://github.com/Jeff-WHY/Fusion_IME/releases/tag/v0.1.0-p1). Extract the whole ZIP. **Source code** is not an installer.

| Goal | Direct download | After extraction |
|---|---|---|
| Arch KDE Plasma / GNOME + IBus | [Linux IBus ZIP](https://github.com/Jeff-WHY/Fusion_IME/releases/download/v0.1.0-p1/Fusion-Linux-x64-IBus-test.zip) | [Build the `.tar.gz` on Arch](arch/SETUP.en.md), not the Ubuntu `.deb`. Both desktops await native testing. |
| Try typing in a Linux terminal | [Linux CLI ZIP](https://github.com/Jeff-WHY/Fusion_IME/releases/download/v0.1.0-p1/keyboard-Linux-x64.zip) | Run `chmod +x keyboard Start.sh && ./Start.sh` |
| Try typing in a Windows terminal | [Windows CLI ZIP](https://github.com/Jeff-WHY/Fusion_IME/releases/download/v0.1.0-p1/keyboard-Windows-x64.zip) | Double-click `Start.cmd`. Not a Windows system input installer. |

**Just trying it out?** The command-line interface (CLI) leaves your system input method alone. [Typing examples](docs/install/TESTING.en.md) · [Windows TSF engineering branch](https://github.com/Jeff-WHY/Fusion_IME/tree/codex/windows-tsf-preview)

**First run:** The CLI prompts on launch. For IBus, each user runs `fusion-setup` once after installation without `sudo`. Enter `y` to fetch missing files from pinned sources (15.32 MiB for all seven), `i` to [import offline](docs/install/DICTIONARY_INSTALLATION.en.md), or Enter to cancel. Switch input methods only after setup succeeds. Typing then works offline.

## License and attribution

[MIT](LICENSE) covers only original code Fusion may license. Dictionaries are not bundled. Dictionaries and dependencies retain their own terms. Attribution does not imply endorsement of Fusion IME.

[Third-party notices](THIRD_PARTY_NOTICES.en.md) · [Dictionary sources](DICTIONARY_SOURCES.en.md) · [Licensing](LICENSING.en.md) · [Report an issue](docs/feedback/RANKING_FEEDBACK.en.md)
