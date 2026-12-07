# Ferron

**用 Rust 从零编写的、内存安全的 Windows 兼容系统栈。**

[English](README.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Tiếng Việt](README.vi.md) · [العربية](README.ar.md)

> 状态：**pre-alpha / RFC 阶段。** 目前还不能启动。RFC 阶段本就该如此。

**先读 [MANIFESTO.md](MANIFESTO.md)** —— 那是论证。本文件是手册。

## 这是什么

一套从零构建的操作系统栈：

1. **第一行代码起就是 Rust**，`unsafe` 被当作稀缺资源：可枚举、可审计、可在 CI 中计数。
2. **说 NT ABI**：能加载 PE 二进制，实现 NT 系统调用的一个子集。
3. **内核优先**：内存管理、调度、对象模型，排在所有带界面的东西之前。

## 这不是什么

| 不是 | 原因 |
| --- | --- |
| Windows 11 的分支 / 魔改 | Windows 闭源：不能修改、不能重新分发、不能反编译。 |
| Wine 那样的转译层 | 我们造的是内核本身，不是 Linux 上的壳。 |
| 换了 Rust 桌面的 Linux 发行版 | 系统调用边界、调度器、对象模型都是我们自己的。 |
| 周末项目 | 十年量级的事。一开始就说清楚。 |

## 三样东西，不是一个

| | 是什么 | 为什么存在 |
| --- | --- | --- |
| 1 | **内核** —— NT ABI、Rust、内核优先 | 东西本身 |
| 2 | **一致性套件** —— NT 行为的可执行规格 | 把「我们在造 OS」变成一个数字 |
| 3 | **安全账本** —— 公开的 `unsafe` 计数，CI 强制 | 让核心主张可被证伪 |

计分板是它能被参与的原因。同一套 spec 可以对着 Ferron、ReactOS、Wine 或真 Windows 虚拟机跑，输出一句话：

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

路线图是承诺，这句话是证据。详见 [docs/conformance.md](docs/conformance.md)。

## 路线图

| M0 起步 | M1 启动与内存 | M2 执行 | M3 对象模型 | M4 I/O 与存储 | M5 ABI | M6 用户态 | M7 生态 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC、CI、spec | UEFI、分页、堆 | 调度、同步、IRQL | 句柄、引用计数、IPC | IRP、驱动、NVMe | PE 加载、系统调用 | kernel32、窗口 | GPU、网络、驱动 |

每个里程碑以一个**可录屏的 demo** 收尾。没有 demo 就没有里程碑。详见 [ROADMAP.md](ROADMAP.md)。

## 怎么参与

- **写一条 spec** —— 最容易上手：选一个已文档化的 NT 行为，写三十行。不需要内核经验。
- **写 RFC** —— 现阶段最有价值的贡献是论证，不是代码。
- **认领组件** —— 所有权表几乎全空，空行就是瓶颈。
- **翻译** —— 每种语言都需要母语者校对。
- **在真机上测试** —— M1 之后，启动报告是我们自己造不出来的数据。

提 PR 之前请读 [CONTRIBUTING.md](CONTRIBUTING.md)。里面的**净室规则**不是建议。

## 法律与净室

净室重实现：不反编译微软二进制、不使用泄露源码、不使用 WRK 代码。公开文档可用，PR 中须写明来源。提交须签名（`git commit -s`）。

## 为什么叫 Ferron

*ferron* 是「铁匠」——源自拉丁语 *ferrum*（铁）。名字指的是打铁的人，不是铁本身。

## 许可

MIT，见 [LICENSE](LICENSE)。

---

*本译文可能滞后于英文原文。发现错误请提 PR。*
