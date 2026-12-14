<div align="center">

# Codex Desktop Installer

**Windows 官方 ChatGPT / Codex 桌面应用一键安装器**

用一个轻量级 EXE，完成环境检测、官方下载、安装验证和应用启动。

[![Build Windows](https://github.com/ChenTingToDo/codex-desktop-installer/actions/workflows/build-windows.yml/badge.svg)](https://github.com/ChenTingToDo/codex-desktop-installer/actions/workflows/build-windows.yml)
[![Latest Preview](https://img.shields.io/github/v/release/ChenTingToDo/codex-desktop-installer?include_prereleases&label=latest%20preview)](https://github.com/ChenTingToDo/codex-desktop-installer/releases)
[![Downloads](https://img.shields.io/github/downloads/ChenTingToDo/codex-desktop-installer/total)](https://github.com/ChenTingToDo/codex-desktop-installer/releases)
![Windows x64](https://img.shields.io/badge/platform-Windows%20x64-0078D4)
![Rust](https://img.shields.io/badge/built%20with-Rust-orange)

<br />

<a href="https://github.com/ChenTingToDo/codex-desktop-installer/releases/download/v0.1.2/codex-desktop-installer.exe">
  <img src="https://img.shields.io/badge/下载%20Windows%20x64-v0.1.2%20Preview-2563EB?style=for-the-badge&logo=windows&logoColor=white" alt="下载 Windows x64 安装器" />
</a>
&nbsp;
<a href="https://github.com/ChenTingToDo/codex-desktop-installer/releases">
  <img src="https://img.shields.io/badge/所有版本-Releases-475569?style=for-the-badge&logo=github&logoColor=white" alt="查看所有版本" />
</a>

</div>

---

## 这是什么？

Codex Desktop Installer 是一个面向 Windows 普通用户的第三方安装辅助工具。

它会从 **OpenAI 官方分发地址**下载并安装官方 ChatGPT Windows 桌面应用。安装完成后，打开 ChatGPT，在应用导航中进入 **Codex** 即可使用。安装器默认普通权限运行；只有 Windows 明确返回需要管理员权限的打包服务错误时，才会请求 UAC 授权。

> **说明：** Codex Desktop Installer 不是 OpenAI 官方产品，不提供或修改 ChatGPT / Codex 客户端。它只负责帮助你获取和安装官方应用。

## 下载与安装

### 当前版本：v0.1.2 Preview

| 项目 | 说明 |
| --- | --- |
| 下载文件 | `codex-desktop-installer.exe` |
| 平台 | Windows x64 |
| 版本状态 | 公开预览版（Preview） |
| 下载来源 | 本项目 GitHub Releases |
| 安装来源 | OpenAI 官方 MSIX 分发地址 |

**安装步骤**

1. 点击页面顶部的「下载 Windows x64」按钮，下载 EXE。
2. 双击运行安装器。
3. 等待安装器自动检测电脑环境。
4. 如果尚未安装，点击「立即安装」；如果已经安装，点击「打开 ChatGPT / Codex」。
5. 安装完成后打开 ChatGPT，在导航中选择 Codex。

无需手动安装开发环境或配置命令行。

### 安装包缓存

下载完成并通过完整性检查后，安装包会保留在当前 Windows 用户目录：

```text
%LOCALAPPDATA%\CodexDesktopInstaller\ChatGPT-x64.msix
```

再次运行安装器时，会先确认当前 Windows 用户是否已安装应用。若检测成功且已安装，直接显示启动入口，不访问下载源；若检测失败，会重试并暂停，不会开始下载。只有明确确认未安装时，才检查本地缓存和官方 HTTP 元数据。缓存有效且没有检测到更新时，会直接复用，不重复下载。若下载中断或文件校验失败，临时文件不会被当作有效缓存。

如果官方源暂时无法连接，但本地已有完整缓存，安装器仍可尝试使用缓存安装。

### 下载校验（推荐）

[下载本版本 SHA256SUMS.txt](https://github.com/ChenTingToDo/codex-desktop-installer/releases/download/v0.1.2/SHA256SUMS.txt)

每个发布版本都会附带 `SHA256SUMS.txt`。下载 EXE 和校验文件后，在 PowerShell 中运行：

```powershell
Get-FileHash .\codex-desktop-installer.exe -Algorithm SHA256
```

将终端显示的 SHA256 值与同一 Release 中 `SHA256SUMS.txt` 对应文件的值进行比对。如果不一致，请不要运行该文件。

## 功能

- **可靠检测**：区分已安装、确认未安装和检测失败；检测失败时自动重试并暂停下载，避免误判。
- **官方下载**：仅从 OpenAI 官方分发地址获取 x64 MSIX 安装包。
- **下载进度**：显示实际下载进度和已下载大小。
- **一键安装**：调用 Windows 自带的 AppX 部署组件安装官方应用。
- **按需管理员授权**：默认普通权限安装；仅遇到 `0x80073D28` 时请求 UAC，不强制整个安装器以管理员身份运行。
- **账户安全检查**：若 UAC 使用了不同管理员账户，会阻止应用被静默安装到错误的用户账户。
- **安装验证**：安装后重新检测应用包，避免仅凭命令退出码误报成功。
- **安装包缓存**：保留已验证的官方 MSIX，重试或再次安装时避免重复下载。
- **缓存完整性检查**：检查 MSIX 结构、应用清单、签名文件、ZIP 内容校验及本地 SHA256。
- **版本检查**：网络可用时通过官方地址的 HTTP 元数据判断缓存是否需要更新；网络不可用时可复用有效缓存。
- **系统代理支持**：支持 reqwest 提供的系统代理配置，并可在没有缓存时直连官方源。
- **快速启动**：检测到应用已安装时，可直接打开官方 ChatGPT 桌面应用。
- **失败回退**：安装失败时提供官方安装页面入口。

## 系统要求

- Windows 10 build 17763 或更高版本。
- x64（Intel / AMD）处理器。
- 可访问 OpenAI 官方下载地址的网络连接。

当前版本暂不支持 Windows ARM64。

## 安全与隐私

- 只下载 OpenAI 官方 MSIX 安装包，不使用来源不明的第三方安装包或镜像。
- 不修改、重打包或替换官方应用。
- 不要求输入 ChatGPT 账号、密码或 API Key。
- 不读取 Cookie、Token 或其他登录凭据。
- 不上传安装日志或个人文件。
- 安装由 Windows 自带的 AppX 部署机制完成，不绕过系统安全检查。

### 关于 Windows SmartScreen

当前预览版尚未使用 Authenticode 代码签名证书。首次运行时，Windows 可能显示未知发布者或 SmartScreen 提示。这不代表安装器已经获得微软或 OpenAI 认证。

请只从本仓库 Releases 下载，并建议先核对 SHA256。不要运行来源不明的重新打包版本。

## 常见问题

<details>
<summary><strong>这是 OpenAI 官方安装器吗？</strong></summary>

不是。这是独立开发的第三方辅助工具。它下载的是 OpenAI 官方桌面应用安装包，项目与 OpenAI 没有隶属或背书关系。
</details>

<details>
<summary><strong>安装的是 Codex CLI 吗？</strong></summary>

不是。本项目安装的是官方 ChatGPT Windows 桌面应用，Codex 是该桌面应用提供的功能之一。本项目不安装 Codex CLI。
</details>

<details>
<summary><strong>电脑已经安装 ChatGPT，能否直接使用？</strong></summary>

可以。安装器检测到官方应用后，会显示「打开 ChatGPT / Codex」，不会重复下载和安装。
</details>

<details>
<summary><strong>安装器需要管理员权限吗？</strong></summary>

安装器默认以当前 Windows 用户权限运行。只有 Windows 明确返回打包服务需要管理员权限（`0x80073D28`）时，才会弹出 UAC。若系统要求输入另一个管理员账户，安装器会检查账户 SID；发现不是当前登录账户时会停止，避免把应用装到其他账户。
</details>

<details>
<summary><strong>下载或安装失败怎么办？</strong></summary>

先检查网络是否能够访问 OpenAI 官方下载地址，再重新尝试。如果仍然失败，可以使用 [OpenAI 官方 Windows 下载入口](https://chatgpt.com/download/) 手动安装，并在本仓库提交 Issue，附上 Windows 版本和错误提示。请勿上传账号凭据或个人文件。
</details>

<details>
<summary><strong>为什么 Windows 会提示未知发布者？</strong></summary>

当前预览版尚未进行 Authenticode 代码签名。请核对下载来源和 SHA256；正式面向更广泛用户发布前，会评估代码签名方案。
</details>

<details>
<summary><strong>可以把 ChatGPT / Codex 安装到自定义文件夹吗？</strong></summary>

当前安装器使用 Windows MSIX 部署机制。应用实际安装位置由 Windows 的应用包卷管理，不能像普通 EXE 程序一样指定任意文件夹。Windows 支持管理其他应用包卷，但是否能用于该应用需要单独验证。安装器下载缓存位置与应用实际安装位置是两回事。
</details>

## 已知限制

- 目前只提供 Windows x64 版本。
- 当前为 v0.1.2 公开预览版；自动 UAC 流程仍需在不同 Windows 账户类型和设备上实测。
- 当前安装器没有 Authenticode 代码签名。
- OpenAI 官方下载地址、应用包格式或 Windows 部署策略未来发生变化时，可能需要更新安装器。

## 开发与构建

项目使用 Rust + egui 构建 Windows GUI 程序。

本地开发需要 Rust stable 和 Windows MSVC C++ Build Tools：

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

生成路径：

```text
target/x86_64-pc-windows-msvc/release/codex-desktop-installer.exe
```

GitHub Actions 会在 Windows runner 上构建 EXE，并生成 SHA256 校验文件。公开下载请优先使用 **Releases**，不要使用短期有效的 Actions Artifacts 作为长期下载链接。

## 问题反馈

遇到安装问题或发现 Bug，请前往 [Issues](https://github.com/ChenTingToDo/codex-desktop-installer/issues) 提交反馈。建议提供：

- Windows 版本与系统架构
- 安装器版本
- 出错时所在步骤
- 完整错误提示（注意隐藏个人路径或隐私信息）

## 免责声明

本项目为独立第三方工具，与 OpenAI、Microsoft 均无隶属关系。ChatGPT、Codex 及相关商标归各自权利人所有。用户应遵守 OpenAI 产品适用地区、账户及服务条款。

---

<div align="center">

**如果这个小工具对你有帮助，欢迎 Star。**

[GitHub Repository](https://github.com/ChenTingToDo/codex-desktop-installer) · [Releases](https://github.com/ChenTingToDo/codex-desktop-installer/releases) · [Issues](https://github.com/ChenTingToDo/codex-desktop-installer/issues)

</div>
