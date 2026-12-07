# Ferron

**以 Rust 從零撰寫、記憶體安全的 Windows 相容系統堆疊。**

[English](README.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [العربية](README.ar.md)

> 狀態：**pre-alpha / RFC 階段。** 目前還無法開機。RFC 階段本來就是這樣。

**先讀 [MANIFESTO.md](MANIFESTO.md)** —— 那是論證。本檔案是手冊。

## 這是什麼

一套從零建構的作業系統堆疊：

1. **從第一行就是 Rust**，`unsafe` 被當成稀缺資源：可列舉、可稽核、可在 CI 中計數。
2. **說 NT ABI**：能載入 PE 二進位檔，實作 NT 系統呼叫的一個子集。
3. **核心優先**：記憶體管理、排程、物件模型，排在所有帶介面的東西之前。

## 這不是什麼

| 不是 | 原因 |
| --- | --- |
| Windows 11 的分支 / 改機 | Windows 是閉源的：不能修改、不能重新散布、不能反編譯。 |
| 像 Wine 那樣的轉譯層 | 我們做的是核心本身，不是 Linux 上的外殼。 |
| 換了 Rust 桌面的 Linux 發行版 | 系統呼叫邊界、排程器、物件模型都是我們自己的。 |
| 週末專案 | 十年量級的事。一開始就講清楚。 |

## 三樣東西，不是一個

| | 是什麼 | 為什麼存在 |
| --- | --- | --- |
| 1 | **核心** —— NT ABI、Rust、核心優先 | 東西本身 |
| 2 | **一致性套件** —— NT 行為的可執行規格 | 把「我們在做 OS」變成一個數字 |
| 3 | **安全帳本** —— 公開的 `unsafe` 計數，CI 強制 | 讓核心主張可被否證 |

計分板是它能被參與的原因。同一套 spec 可以對著 Ferron、ReactOS、Wine 或真實 Windows 虛擬機執行，輸出一句話：

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

路線圖是承諾，這句話是證據。詳見 [docs/conformance.md](docs/conformance.md)。

## 路線圖

| M0 起步 | M1 開機與記憶體 | M2 執行 | M3 物件模型 | M4 I/O 與儲存 | M5 ABI | M6 使用者態 | M7 生態 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC、CI、spec | UEFI、分頁、堆積 | 排程、同步、IRQL | 控制代碼、引用計數、IPC | IRP、驅動、NVMe | PE 載入、系統呼叫 | kernel32、視窗 | GPU、網路、驅動 |

每個里程碑都以一個**可錄影的 demo** 收尾。沒有 demo 就沒有里程碑。詳見 [ROADMAP.md](ROADMAP.md)。

## 怎麼參與

- **寫一條 spec** —— 最好上手：挑一個已文件化的 NT 行為，寫三十行。不需要核心經驗。
- **寫 RFC** —— 現階段最有價值的貢獻是論證，不是程式碼。
- **認領元件** —— 所有權表幾乎全空，空的那一行就是瓶頸。
- **翻譯** —— 每種語言都需要母語者校對。
- **在真實機器上測試** —— M1 之後，開機報告是我們自己生不出來的資料。

送 PR 之前請讀 [CONTRIBUTING.md](CONTRIBUTING.md)。裡面的**淨室規則**不是建議。

## 法律與淨室

淨室重實作：不反編譯微軟二進位檔、不使用外洩原始碼、不使用 WRK 程式碼。公開文件可用，PR 中須註明來源。提交須簽章（`git commit -s`）。

## 為什麼叫 Ferron

*ferron* 是「鐵匠」——源自拉丁文 *ferrum*（鐵）。名字指的是打鐵的人，不是鐵本身。

## 授權

MIT，見 [LICENSE](LICENSE)。

---

*本譯文可能落後於英文原文。發現錯誤請送 PR。*
