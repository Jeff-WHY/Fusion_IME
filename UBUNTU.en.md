# Ubuntu 24.04 x86-64 · GNOME + IBus

[繁體中文](UBUNTU.md) · **English** · [Fusion IME](README.en.md)

## Install the test package

Download `Fusion-Linux-x64-IBus-test` from a [successful main build](https://github.com/Jeff-WHY/Fusion_IME/actions/workflows/portable.yml?query=branch%3Amain) and extract it completely. Keep your original keyboard. Run each command in the extracted directory and stop on any failure.

```bash
sha256sum -c SHA256SUMS
dpkg-deb -f ./ibus-keyboard-test_amd64.deb Version
```

Both hashes should match. The P1 baseline is `0.1.0~d2.8+p1`. Only install trusted packages. The first command installs system-wide; each user runs the last two under their own account **without sudo**.

```bash
sudo apt install ./ibus-keyboard-test_amd64.deb
fusion-setup
fusion-setup check
```

Choose `y` for missing files or `i` for offline import. See [dictionary setup and repair](DICTIONARY_INSTALLATION.en.md). Once all seven files are ready, log out and back in. Add **Keyboard Test (倉頡 3/5 + English)** under Settings → Keyboard → Input Sources → Chinese (Hong Kong). Try `wirm Space`, `zb 3` and `functoin Tab` in a blank field.

## Remove

Switch back to your previous keyboard, remove Keyboard Test from GNOME input sources, then run `sudo apt remove ibus-keyboard-test`. This preserves dictionaries, settings and any memory data in `~/.local/share/keyboard-test/`.

## Source builds and optional memory

Skip these scripts if you installed the test package above. A full checkout needs the seven files under `data/`, cached Rust dependencies and IBus development headers ([D1 environment notes](docs/history/validation.en.md#d1-isolated-tests)). Rebuild with `desktop/package.sh`, then choose one installation mode:

```bash
./desktop/install.sh          # D1, memory off
./desktop/install.sh memory   # D2, local memory on
```

D2 stores up to 100 confirmed words and 200 adjacent pairs locally in plaintext `recent.tsv.v2` (0600); no raw key logs. Use only with non-sensitive test text. `hello Space Tab` tests public prediction; `F13` while idle opens recents, arrows navigate, Enter selects, Esc closes. Switch away before `./desktop/install.sh clear` (disable and erase history), or remove the GNOME input source and run `./desktop/install.sh remove` (leaves user data). Log out and back in after changes.

**Ubuntu F13/F14:** The owner’s GTK tester showed `Tools` (191) and `Launch5` (192). Linux IBus accepts native F13 or `Tools` only at the F13 position (183 evdev / 191 XKB). With memory enabled, confirm a word, then press F13 while idle for recent confirmed words, not a keystroke log. F14 / `Launch5` remains unbound.

**d2.8 check:** In English priority, type `think I am` with the same Shift still held as you press Space after `I`. Repeat with `A`. The uppercase letter stays editable until confirmation; a single manual space follows. Test in the original client; isolated GTK success is not app acceptance.
