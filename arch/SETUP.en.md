# Arch x86-64 · IBus test kit

[繁體中文](SETUP.md) · Native Arch desktop acceptance pending. Run `makepkg` and `fusion-setup` as a regular user, never as root.

1. Download `Fusion-Linux-x64-IBus-test.zip` from [GitHub Releases → Assets](https://github.com/Jeff-WHY/Fusion_IME/releases) and extract it. Run `sha256sum -c SHA256SUMS` in the outer artifact. Extract the `.tar.gz`, inspect `PKGBUILD` and `fusion-src.tar`. The latter includes MIT, notices, license texts and the pinned manifest, not the seven dictionaries.
2. With `base-devel` and recipe dependencies available, run `makepkg` next to `PKGBUILD`. Initial Rust dependency retrieval requires network. Inspect `pacman -Qlp ./*.pkg.tar.zst`, then if approved run `sudo pacman -U ./*.pkg.tar.zst`.
3. Run `fusion-setup`: `y` fetches missing files only (up to 15.32 MiB), `i` imports authorized local originals, Enter cancels. Use `fusion-setup check`, `fusion-setup repair` or `fusion-setup repair /local/dictionaries`. Read `/usr/share/doc/ibus-keyboard-test/THIRD_PARTY_NOTICES.en.md` before downloading. Only enable on success.
4. **KDE Plasma + IBus**: confirm IBus is active and add Keyboard Test via `ibus-setup`. **GNOME + IBus**: log in again and add Keyboard Test under Settings → Keyboard → Input Sources. Record `echo "$XDG_SESSION_TYPE"`, candidates, `anmk`, Shift, `think I am` and focus results separately.
5. Switch back and remove the input source before `sudo pacman -R ibus-keyboard-test`. User data stays.
