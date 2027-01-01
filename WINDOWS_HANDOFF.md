# Windows 11 x64 筆電交接

**繁體中文** · [English](WINDOWS_HANDOFF.en.md) · [首頁](README.md) · [驗收矩陣](platform/windows/README.md)

**P1**：主工程 ZIP 改附[設定腳本](platform/windows/packaging/Download.ps1)和共用 Rust CLI 建置的 `fusion-setup.exe`。下方儲存庫根目錄的舊 `Download.ps1` 僅供原始碼副本使用。七檔留本機，不提交 `data/`。沒有修改 IPC 或註冊。

**今天只能做免註冊測試，不能用 Win+Space 選取 Fusion。** 新筆電是 Windows 前端唯一日常寫入者。Ubuntu 只維護共用核心、Linux 和獲准的隔離 VM 回歸，不再平行改 TSF。這份交接不依賴其他聊天、本機暫存檔或上一部電腦的權限。

## 1. 取得正確分支

用原生 Windows 的 **x64 Native Tools Command Prompt for VS 2022**（以下一律 cmd，非 WSL）。`C:\Dev` 是可替換的本機可寫路徑，不用管理員。若目錄已存在，跳過 clone，先看下一段。各步遇錯即停。

```bat
if not exist C:\Dev mkdir C:\Dev
cd /d C:\Dev
git clone --branch codex/windows-tsf-preview https://github.com/Jeff-WHY/Fusion_IME.git Fusion-TSF
cd /d C:\Dev\Fusion-TSF
git status --short --branch
git remote -v
git branch --show-current
git rev-parse HEAD
git rev-parse origin/codex/windows-tsf-preview
git ls-remote --heads origin main codex/core codex/testing-b2 codex/windows-tsf-preview
git merge-base --is-ancestor e3b4d6d971681412a6f0f2f26fb0313400a7c823 HEAD && echo BASE_OK
```

確認讀寫遠端均為 `Jeff-WHY/Fusion_IME`、分支正確、看到 `BASE_OK`。HEAD 可以是較新的文件提交。若錯分支、分叉、尚有本機提交或工作樹不乾淨：先讀 `git diff`、`git diff --cached`、`git status -uall`，保留未追蹤檔，在新目錄另 clone；不要 reset、clean、stash、強推或自動合併。只在乾淨正確分支每日同步：

```bat
git fetch origin
git log --oneline --left-right HEAD...origin/codex/windows-tsf-preview
git rev-list --left-right --count HEAD...origin/codex/windows-tsf-preview
rem Only proceed if the first count is 0 and the tree is clean.
git merge --ff-only origin/codex/windows-tsf-preview
git status --short --branch
```

`<` 表示本機另有提交，先停下。安全重現舊版：在另一份乾淨 clone 用 `git switch --detach e3b4d6d`，結束後 `git switch codex/windows-tsf-preview`。已分享的錯誤提交須另獲批准後以 `git revert <SHA>` 建立反向提交並重測，不改歷史。不要在舊工作目錄同步其他機器的未提交檔案。

## 2. 工具與最小測試

先確認 Git、VS 2022 C++ 桌面工作負載（MSVC x64、Windows SDK）、rustup 與 Rust 1.100.0 MSVC、Python 3.12、Windows PowerShell 5.1 和 PowerShell 7。缺少時先問本人，不自行安裝。從根目錄執行；`set` 僅作用於這個終端。

```bat
git --version
where cl link dumpbin rc python pwsh powershell cargo
if exist "%WindowsSdkDir%Include\%WindowsSDKVersion%um\msctf.h" echo TSF_SDK_OK
set VSCMD_ARG_TGT_ARCH
set WindowsSDKVersion
rustup toolchain list
python --version
powershell -NoProfile -Command "$PSVersionTable.PSVersion"
pwsh -NoProfile -Command "$PSVersionTable.PSVersion"
set "RUSTUP_TOOLCHAIN=1.100.0-x86_64-pc-windows-msvc"
set "KEYBOARD_NO_ASPELL=1"
set "PYTHONUTF8=1"
rustc -vV
cargo -V
if defined CARGO_TARGET_DIR echo STOP: custom CARGO_TARGET_DIR
```

目標必須是 x64、`host: x86_64-pc-windows-msvc`。應看到 `TSF_SDK_OK`，最後一項沒有輸出是預期結果；若有自訂輸出，請另開乾淨終端，不要讓兩工作區共用 target。`rust-toolchain.toml` 為 stable；以上覆寫對齊 CI。首次獲准連網才抓兩份鎖檔依賴，已快取可省略前兩行。小樣本不需要字庫。

```bat
cargo fetch --locked
cargo fetch --locked --manifest-path platform\windows\Cargo.toml
cargo test --locked --offline
cd platform\windows
cargo test --locked --offline
cargo build --release --locked --offline
python tests\replay.py
call tests\native.cmd
call tests\pipe.cmd
cd ..\..
```

預期各步退出 0。`native.cmd` 編譯並直接載入 DLL，測 COM、UTF-16 和鍵判斷。`pipe.cmd` 先建靜態執行階段正式引擎，再用獨立 CI 端點測試（含 31 秒停頓），只停止自己建立的測試程序。不可把 `target\ci` 的引擎放進主包。普通 `cargo build` 只適用於重播，不能取代最後的管線建置。

## 3. 完整資料與兩份工程包

只在可執行未簽署工程測試的獲准環境操作。從乾淨 clone 根目錄執行；下載器按 [清單](research/sources.tsv) 核對七份公開資料的 SHA-256。若政策阻擋或摘要不符，停止並保留檔案，不更改政策或自行更新摘要。

```bat
pwsh -NoProfile -File .\Download.ps1
set "D=%CD%\data"
cargo test --locked --offline --release -- --include-ignored
cd platform\windows
python tests\replay.py --public --bench --idle
git status --short
pwsh -NoProfile -File packaging\package.ps1
```

執行打包前須已完成第 2 節，`git status --short` 無輸出。`tests/replay.py` 包含 61 秒閒置。對照 [CI](.github/workflows/tsf-native.yml)：[腳本](platform/windows/packaging/package.ps1) 只跑一次，另在乾淨解壓目錄下載及核實字庫、核對 PE x64、依賴、指南、摘要、復原預覽與完整回歸。已有輸出時用另一個新 clone 重跑，勿覆蓋或刪除未知檔案。不要偽造 CI 編號；本機 `VERSION.txt` 的 run 欄可能為空。

- 本機輸出：`platform/windows/target/engineering.zip`、`recovery.zip`（同目錄）；`engineering-extracted` 可試打，`recovery-extracted` 應能單獨預覽。CI 上傳乾淨目錄，**不能**上傳已下載字庫的解壓目錄。兩份 ZIP 雜湊不會相同，須比對內部版本與共用檔案。可在 `platform/windows` 執行：

```bat
fc /b target\engineering-extracted\VERSION.txt target\recovery-extracted\VERSION.txt
fc /b target\engineering-extracted\recovery.exe target\recovery-extracted\recovery.exe
pwsh -NoProfile -Command "Get-FileHash target\*.zip"
python tests\guides.py target\engineering-extracted
python tests\guides.py target\recovery-extracted
```

`package.ps1` 可能在 `platform/windows` 留下 `profile.obj`。不可提交它、`target/`、字庫、日誌、憑證、VM 或帳戶資料。只列明要提交的檔案，先查 `git diff --cached`，再按另行授權提交或推送。工程建置不等同發版。

## 4. 實驗視窗與定位

先讀[使用指南](platform/windows/USER_GUIDE.md)和[復原限制](platform/windows/RECOVERY.md)。獲准後從 `platform/windows` 執行下列其中一種。不要同時跑兩個實例。

```bat
cd target\engineering-extracted
TypingLab.cmd
```

等引擎預熱，確認使用英文直通，在空白欄位按實體鍵，不是輸入 `:keys`。退出順序：關閉實驗視窗，在自己的引擎主控台按 Ctrl+C。另測 `TypingLab.cmd --isolate`；單獨測正式端點則用 `Start-Engine.cmd` 或 `Start-Engine.cmd --memory-off`，停止同上；它不會啟用鍵盤。`recovery.exe verify` 在本版預期回傳 11（未簽署），不是安裝許可。不要執行 `--apply`。

- 最小重現：`ab` 顯示明 → 停 33 秒 → Space 只提交一次；重試 Esc 不增字。`wirm 2` → 国；↓↑ 跨 5↔6；←→ 移碼、Backspace 退碼。`functoin` + Tab → `function `，Enter → `functoin`。
- 預測：中文確認後有效 Shift+1–5，`ab Space Shift+1` → 明天，`mlwkydhml Space Shift+1` → `更新firmware `。英文 `hello Space Shift+1` 與 `firmware Space Shift+2` 應保留鍵盤符號；Alt+數字、空格位、閒置 Tab 直通；`hello Space Tab` → `hello world `。英文標點前仍可能多一格。
- 分開測左右 Shift 輕按（小於 500 ms）、長按、組合、重複、`my Down Shift Shift Space`、`STM32 GPIO_PIN`、失焦、貼上、引擎停止。不可吞鍵、重送或跨欄。微軟注音仍可能搶先切換，`--isolate` 不保證有效。用合成資料記錄 Windows 組建、鍵盤配置、提交、欄位、按鍵、預期與實際，不記私人文字。
- 定位：啟動失敗先查 `dumpbin /dependents engine.exe`、七檔及同版組合；無候選查 `lab/typing.cpp` 焦點、`tsf/service.cpp` 的 `eligible`、`tsf/edit.h` 的範圍與兩個 HRESULT；選錯查 `prediction.conf`、`tsf/client.h`、`engine/src/main.rs` 的 `shift-v2`、快照與 ACK。不可放寬敏感欄位限制。

## 5. 已知證據與下一步

- [e3b4d6d 原生 CI](https://github.com/Jeff-WHY/Fusion_IME/actions/runs/52927763767)：Windows Server 2022 建置、直接載入、隔離管線、八種預測設定、解壓及兩包檢查。Linux 乾淨副本：49 項離線、60 項全量、適配 2 項、重播 11 項。這不是新筆電的實測。工程產物只保留七天；按提交及 run/attempt 配對，另存可信離線副本，過期從原始碼重建。不要下載舊 CLI 代替。
- Windows 11 Home 26300.9457 VM 的 RichEdit 實驗窗使用 QEMU 鍵盤事件和 TSF 編輯工作階段。英文直通下測到明天、明顯、明白、明確、明星、`更新firmware `、`hello !`、`firmware @`、`hello world `、空格位 `%`、`wirm 2`、大寫及 33 秒停頓。**未解**：首次快速 `ab` 曾錯序；注音開啟時 `my` 被攔截，單按 Shift 會失去組字，`--isolate` 也未解決。新機先重現兩者，分開記錄左／右 Shift 及原鍵盤狀態。
- [工程紀錄](platform/windows/ENGINEERING.md)：仍缺可信簽章、可回復安裝及 Win+Space、正式 DLL 和引擎的實際連線、傳統及封裝記事本（VM 套件 11.2609.11.0）、Edge／Chrome 一般文字欄、日用編輯器、Persistent、S01–S17、實機效能及真正獨立解除。`Uninstaller` 只測工程暫存檔。不要改白名單或假定未知欄位安全。

## 6. 共用核心與安全回退

`main` 穩定入口，`codex/core` 共用驗證，`codex/testing-b2` Ubuntu/IBus，`codex/windows-tsf-preview` Windows；`codex/windows-cli` 退役，不依賴其存在。Ubuntu 工作目錄的 `platform/windows` 不一定是本分支。Windows 固定 `fb77f8e` + `eb05237`（RAM/ACK）+ `18d9b9f`（Shift）；不需任何跨分支檔案。

已比較 `codex/core` 快照 `2e8457d`：`f52f776` 與 `eb05237` 的 src/tests 相同；`92233c4` 已在 Config 中解析預測設定，Windows 引擎仍呼叫 `Session::configure_prediction`。其補丁在 `src/session.rs:26` 衝突，**未同步**；不重複套用 ACK，不帶入 `6c88c16` 的 R7 或 IBus。若日後獲准，在另一份乾淨 clone 根目錄先檢查：

```bat
git fetch origin refs/heads/codex/core
git log --oneline fb77f8e..FETCH_HEAD
git diff eb05237 f52f776 -- src tests
git diff 92233c4 HEAD -- src/session.rs src/policy.rs tests/intent.rs
git diff f52f776 92233c4 --binary | git apply --check -
```

最後一行預期失敗，不寫入。先協調選定純核心 SHA，另做最小適配，把 `prediction.conf` 接至共用 Config，保留 `shift-v2`、ACK 及八組回歸，再跑第 2–4 節。不要整支 merge 或直接覆蓋。若另案 cherry-pick 發生衝突，可在該隔離副本 `git cherry-pick --abort`；若已分享，按第 1 節反向提交。

## 7. 貼給新筆電 Codex

> 以繁體中文回覆。這部 Windows 11 x64 筆電是 TSF 唯一日常寫入者。先讀 AGENTS.md、WINDOWS_HANDOFF.md、TODO.md 的 Windows 入口、keyboard_requirements.md、platform/windows/README.md、USER_GUIDE.md、ENGINEERING.md、RECOVERY.md（後三份也在 platform/windows）。核對目前分支、遠端、SHA、工作樹、工具鏈及 CI。先報缺項；已有依賴時執行免註冊離線回歸，分列預期、實測與未測。請先問我才下載、安裝依賴、啟動實驗窗、改共用接口、推送或做任何系統變更。未獲新授權不得註冊／解除、切換預設鍵盤、變更安全政策、安裝信任根、讀私人歷史、操作 VM 或發布。只用公開樣本，先定位快速 ab 錯序與注音 Shift 衝突；別把實驗窗當成系統 IME。不要依賴其他聊天。
