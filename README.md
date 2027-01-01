# Fusion IME

**繁體中文** · [English](README.en.md)

**[Windows 筆電交接](WINDOWS_HANDOFF.md)** · `codex/windows-tsf-preview`

倉頡三代、五代和英文共用一列候選。忘了一個字根？用小寫 `z` 代替，例如 `zb` 找「明」。

## 現在能用嗎？

| 平台 | 目前狀態 | 從這裏開始 |
|---|---|---|
| Windows x64 | **還不能安裝鍵盤。** 僅有 Server 2022 元件測試與 Windows 11 專用實驗窗。 | [Windows 指南](platform/windows/USER_GUIDE.md) |
| Ubuntu 24.04 amd64 | 有對應字庫及本機測試包的使用者可試用 IBus 版。 | [安裝與移除](DEVELOPMENT.md#ubuntu-2404-amd64--本機試用安裝) |

Windows 兩個工程包都不會註冊輸入法。記事本、Edge、Chrome 和辦公程式尚未通過桌面驗收。安裝及獨立復原都驗證完成後，才會在這裏提供配對下載。

[Windows 測試矩陣](platform/windows/README.md) · [開發紀錄與 Linux](DEVELOPMENT.md) · [行為需求](keyboard_requirements.md) · [進度](TODO.md)

<details><summary>舊章節入口</summary>

<a id="ubuntu-2404-amd64--本機試用安裝"></a>[Ubuntu 24.04 amd64 · 本機試用安裝](DEVELOPMENT.md#ubuntu-2404-amd64--本機試用安裝)

<a id="文件導覽--documentation"></a>[文件導覽 · Documentation](DEVELOPMENT.md#文件導覽--documentation)

<a id="離線命令列cli-a1b21"></a>[離線命令列（CLI）· A1–B2.1](DEVELOPMENT.md#離線命令列cli-a1b21)

<a id="一先建索引再離線查詢"></a>[一、先建索引，再離線查詢](DEVELOPMENT.md#一先建索引再離線查詢)

<a id="二每次按鍵只由一個工作階段處理"></a>[二、每次按鍵只由一個工作階段處理](DEVELOPMENT.md#二每次按鍵只由一個工作階段處理)

<a id="查詢與排序"></a>[查詢與排序](DEVELOPMENT.md#查詢與排序)

<a id="策略與資料邊界"></a>[策略與資料邊界](DEVELOPMENT.md#策略與資料邊界)

<a id="選字取消及上屏"></a>[選字、取消及上屏](DEVELOPMENT.md#選字取消及上屏)

<a id="三平台邊界"></a>[三、平台邊界](DEVELOPMENT.md#三平台邊界)

<a id="四尚未定案的邊界行為"></a>[四、尚未定案的邊界行為](DEVELOPMENT.md#四尚未定案的邊界行為)

<a id="1a21b-暫定邊界"></a>[1A.2／1B 暫定邊界](DEVELOPMENT.md#1a21b-暫定邊界)

<a id="d1-隔離-ibus-原型"></a>[D1 隔離 IBus 原型](DEVELOPMENT.md#d1-隔離-ibus-原型)

<a id="rc-v1--2026-12-30"></a>[RC-v1 · 2026-12-30](DEVELOPMENT.md#rc-v1--2026-12-30)

<a id="f-pre-a--f-pre-b"></a>[F-pre-A / F-pre-B](DEVELOPMENT.md#f-pre-a--f-pre-b)

</details>

自有程式：[MIT](LICENSE)。[第三方聲明](THIRD_PARTY_NOTICES.md) · [主工程包 P1 字庫設定](platform/windows/USER_GUIDE.md)。
