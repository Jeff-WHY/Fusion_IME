# Ubuntu 24.04 · IBus d2.8

[繁體中文](UBUNTU.md) · **English** · [Fusion IME](README.en.md)

For the P1 test deb, verify `sha256sum -c SHA256SUMS` in the extracted artifact. If approved, run `sudo apt install ./ibus-keyboard-test_amd64.deb`, then `fusion-setup` **without sudo**. Only add the input source after setup succeeds. See [offline import and repair](DICTIONARY_INSTALLATION.en.md). Daily use remains unverified. The following alternative is for source builds only.

## Ubuntu 24.04 amd64 · local test installation

Run **one** of the first two commands as the normal user from the repository with seven pinned data files and `target/ibus-keyboard-test_amd64.deb`. To rebuild the package, prepare the headers as in [D1](TODO.en.md#d1-isolated-tests), then run `desktop/package.sh`. The script prepares verified user data first. Only dpkg uses sudo.

```bash
./desktop/install.sh          # D1
./desktop/install.sh memory   # D2
```

Log out and back in, then add **Keyboard Test (倉頡 3/5 + English)** under Settings → Keyboard → Input Sources → Chinese (Hong Kong). Keep a fallback keyboard. Test `wirm Space`, `zb 3`, `functoin Tab`. The engine is registered system-wide but requires per-account files in `~/.local/share/keyboard-test/`. Existing settings are preserved. No automatic switch or service restart.

D2 stores up to 100 confirmed words and 200 adjacent pairs locally in plaintext `recent.tsv.v2` (0600); no raw key logs. Use only with non-sensitive test text. `hello Space Tab` tests public prediction; `F13` while idle opens recents, arrows navigate, Enter selects, Esc closes. Switch away before `./desktop/install.sh clear` (disable and erase history), or remove the GNOME input source and run `./desktop/install.sh remove` (leaves user data). Log out and back in after changes.

**Ubuntu F13/F14:** The owner’s GTK tester showed `Tools` (191) and `Launch5` (192). Linux IBus accepts native F13 or `Tools` only at the F13 position (183 evdev / 191 XKB). With memory enabled, confirm a word, then press F13 while idle for recent confirmed words, not a keystroke log. F14 / `Launch5` remains unbound.

**d2.8 check:** In English priority, type `think I am` with the same Shift still held as you press Space after `I`. Repeat with `A`. The uppercase letter stays editable until confirmation; a single manual space follows. Test in the original client; isolated GTK success is not app acceptance. Run `desktop/package.sh` before upgrading and check `dpkg-deb -f target/ibus-keyboard-test_amd64.deb Version` for `0.1.0~d2.8`; the installer reuses an existing package.
