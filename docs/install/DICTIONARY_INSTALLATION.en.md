# P1 dictionary setup · x86-64

[繁體中文](DICTIONARY_INSTALLATION.md) · **English**

Choose a [test package](../../README.en.md) first. Dictionaries are not bundled. The [manifest](../../research/sources.tsv) pins names, digests and URLs; see [sources](../../DICTIONARY_SOURCES.en.md) and [the original proposal](../history/dictionary-design.en.md).

Seven files total **16,067,705 bytes (15.32 MiB)**. Use a trusted package: an embedded manifest detects changes to the external list, not replacement of the entire package. Use a private writable local folder, not a network drive or links. Enter `y` to fetch missing files from pinned sources, `i` for a directory of matching originals you may use, or Enter to cancel. Read [notices](../../THIRD_PARTY_NOTICES.en.md) first. Preserve names from column one and original line endings.

| Entry | Start | Management examples |
|---|---|---|
| Windows portable CLI | Extract and double-click `Start.cmd` | `./keyboard.exe dictionaries check`, `./Download.ps1 import "D:\字庫 備份"` |
| Linux portable CLI | `chmod +x keyboard Start.sh && ./Start.sh` | `./Start.sh check`, `./Start.sh import "/local/my dictionaries"` |
| Ubuntu / Arch IBus | Run `fusion-setup` as a normal user after package installation | `fusion-setup check`, `fusion-setup repair /local/dictionaries` |

`check` is read-only. `setup` checks first and prompts only when incomplete. `import DIR` never downloads. A mismatch requires explicit `repair` (prompts) or `repair DIR` (offline); originals stay in `dictionary-backup-*`. Use `setup --yes` or `repair --yes` only with prior explicit approval, e.g. CI. Linux downloads use curl, Windows uses system PowerShell. The [ZIP wrapper](../../packaging/Download.ps1) differs from the TSF engineering wrapper. The CLI is not a desktop IME.

Keep portable `data/` and IBus `~/.local/share/keyboard-test/data/`. Setup preserves existing settings and does not read personal history. A writer lock guards same-volume staging, per-file verification and an `anmk` load test. First install renames the directory; existing installs publish only missing or explicitly repaired files with reverse rollback on errors. The latter is not a directory-wide atomic swap and needs hard links. After forced interruption rerun `check`, then complete setup or repair. `.stage-*` is never active. Do not enable a failed installation.

## IBus packages

[Ubuntu deb](UBUNTU.en.md) · [Arch source kit](../../arch/SETUP.en.md). From a full Arch checkout only: `out=$(./arch/prepare.sh) && cd "$out" && makepkg`. The downloaded kit already contains a generated PKGBUILD; skip preparation. Build dependencies may require network even for offline dictionary import.
