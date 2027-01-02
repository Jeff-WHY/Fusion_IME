# Arch x86-64 · IBus 測試包

[English](SETUP.en.md) · 尚未完成 Arch 原生桌面驗收。請用普通帳戶核對及建置，不要以 root 執行 `makepkg` 或 `fusion-setup`。

1. 從 [GitHub Releases → Assets](https://github.com/Jeff-WHY/Fusion_IME/releases) 下載 `Fusion-Linux-x64-IBus-test.zip`，解壓後在外層目錄執行 `sha256sum -c SHA256SUMS`。解開 `.tar.gz`，檢視 `PKGBUILD` 及 `fusion-src.tar`。後者含 MIT、第三方聲明、授權全文及固定清單，不附七份字庫。
2. 準備 `base-devel` 及配方所列依賴後，在 `PKGBUILD` 旁執行 `makepkg`。Rust 依賴首次建置需要網絡。檢視 `pacman -Qlp ./*.pkg.tar.zst`，確認後 `sudo pacman -U ./*.pkg.tar.zst`。
3. 執行 `fusion-setup`，`y` 只補缺檔（最多 15.32 MiB），`i` 匯入本機有權使用的同版原檔，Enter 取消。`fusion-setup check` 核對；壞檔用 `fusion-setup repair` 或 `fusion-setup repair /本機/字庫`。下載前見 `/usr/share/doc/ibus-keyboard-test/THIRD_PARTY_NOTICES.md`。成功後才啟用。
4. **KDE Plasma + IBus**：確認已使用 IBus，在 `ibus-setup` 新增 Keyboard Test。**GNOME + IBus**：重新登入，在設定 → 鍵盤 → 輸入來源新增 Keyboard Test。分開記錄 `echo "$XDG_SESSION_TYPE"`、候選視窗、`anmk`、Shift、`think I am` 和焦點結果。
5. 移除前先切回原鍵盤及移除輸入來源，再 `sudo pacman -R ibus-keyboard-test`。保留使用者資料。
