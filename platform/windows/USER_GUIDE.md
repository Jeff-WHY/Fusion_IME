# Alpha 1 · 工程包及獨立復原包

[English](USER_GUIDE.en.md) · **未通過桌面驗收，不可安裝或交朋友日用。** 本版移除舊的註冊入口，沒有可啟用的鍵盤。不要執行舊版 profile.exe 或 regsvr32。兩包只供工程檢查。

## 先保存復原包

1. 先取得 `Alpha1-Uninstaller-ENGINEERING-UNVALIDATED`，再取得同一次建置的 `Alpha1-ENGINEERING-UNVALIDATED`。下載兩包後另存於可信的離線媒體，不依賴七天的下載連結。核對外部 ZIP 摘要，分開完整解壓；比對兩份 `VERSION.txt` 的提交、建置與重跑編號，核對 `SHA256SUMS.txt`。不可混用。
2. 在復原包雙擊 `Status.cmd`，不需網路、原目錄、字庫或開發工具。`Repair.cmd`、`Uninstall.cmd`、`Clean.cmd` 都只預覽。工具只認本帳戶 `%LOCALAPPDATA%\FusionIME-Alpha` 內相同建置的檔案暫存區。不是其他預覽版或 Stable 的系統解除工具。
3. 僅在另獲同意的隔離 VM：從主包 PowerShell 執行 `./recovery.exe stage` 預覽，再用 `./recovery.exe stage --apply` 暫存兩個已核對的二進制檔。這不註冊、不改預設、不啟動。缺檔可從同版主包 `./recovery.exe repair --apply` 補回。復原包本身不含主程式，不能重建遺失的二進制檔。
4. 若要清理，先手動切回原鍵盤、正常關閉測試程式及自己啟動的引擎（Ctrl+C）。從獨立復原包先預覽，再執行 `./recovery.exe remove --apply`。清除模式需 `./recovery.exe clean --confirm-clean-alpha1`。兩者目前只移除已核對的暫存 EXE、DLL 和擁有權記錄，沒有個人資料、設定或快取可清。原下載／解壓資料夾不由工具刪除。重新執行 Status 核對暫存區消失，並檢查原鍵盤未變。
5. 檔案被鎖時關閉相關應用後重試，不強制結束。版本不合、記錄損壞或遺失、註冊衝突、殘留或安全政策阻擋，請停止並回報，不要手刪登錄項、放寬權限或提權。不可直接升降級。若已安裝舊預覽，這個工具不會解除它。

## 實體輸入驗收目標（未開放）

將來在批准的桌面先下載公開資料、手動啟動引擎、驗證註冊及切換，通過後才提供安裝步驟。不要在日用機執行。目標為一般文字欄 `ab` 顯示「明」，Space 上屏一次，Esc 取消；`wirm` 按 2 選国；`functoin` 按 Tab 選 `function `、Enter 保留原文。Backspace 刪碼／撤銷，1–5 選當頁，↑↓ 翻頁、←→ 移碼。單按左右 Shift 切換中／EN 優先，組合鍵不切換；試 `my`、`STM32`、`GPIO_PIN`。閒置控制鍵與快捷鍵應直通。真實按鍵、游標、焦點、瀏覽器及辦公程式未驗收。

工程引擎預設 Session，只用 RAM（100 詞、200 對），重用公開續詞，僅在成功確認寫入後學習。停止引擎即可清空；用 `Start-Engine.cmd --memory-off` 重啟可關閉。未開放持久化，不匯入舊歷史。有效預測顯示時 Tab 接第一項，Alt+1–5 選有效格，其他閒置控制鍵應直通。測 `hello` → Space → Tab 得 `hello world `，以及更新 → firmware。實體操作尚未驗收。請勿輸入私人文字。匿名回報只列版本、Windows 組建、應用版本、公開重現步驟、錯誤碼、預期與結果、回復情況；不要附帳號、路徑或完整日誌。
