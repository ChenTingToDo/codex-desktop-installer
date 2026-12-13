# Codex Desktop Installer

面向 Windows 普通用户的轻量级一键安装器。使用 Rust + egui 构建为独立 GUI EXE，下载并安装 OpenAI 官方 Windows 桌面应用，安装后即可在应用中选择 Codex。

> 本项目是第三方安装辅助工具，与 OpenAI 无隶属关系。它不提供 Codex 客户端，也不修改官方应用。

## 第一版范围

- 检测 Windows 版本、系统架构和官方应用安装状态。
- 从 OpenAI 官方部署文档提供的最新 x64 MSIX 地址下载。
- 显示下载进度。
- 调用 Windows 内置 AppX 部署组件，以当前用户身份安装。
- 检查安装结果并尝试启动官方应用。
- 安装失败时提供官方 Windows 安装器入口。

不包含 Codex CLI、API Key、模型配置、Skills、MCP、开发环境安装或账号管理。

## 官方来源

- Windows 部署文档：https://learn.chatgpt.com/docs/enterprise/windows-deployment
- 新版桌面应用说明：https://help.openai.com/en/articles/20001276-moving-to-the-new-chatgpt-desktop-app
- 最新 x64 MSIX：https://persistent.oaistatic.com/codex-app-prod/ChatGPT-x64.msix
- 官方 Windows 安装器：https://get.microsoft.com/installer/download/9PLM9XGG6VKS?cid=website_cta_psi
- 官方下载页：https://chatgpt.com/download/

OpenAI 的部署文档说明，上述 MSIX 地址会提供对应架构的最新版本。Windows 的 AppX 部署机制会验证应用包签名；本项目不修改安装包，也不绕过 Windows 安全检查。

## 系统要求

- Windows 10 build 17763 或更高版本。
- 第一版仅支持 x64。
- 需要互联网连接。
- 不要求用户预装 Node.js、Python、Git、Rust、.NET 或 WebView2。
- 安装器内部调用 Windows 自带的 Windows PowerShell 和 AppX 部署组件。

## 构建

开发环境需要 Rust stable 和 Windows MSVC C++ Build Tools。

```powershell
cargo build --release --target x86_64-pc-windows-msvc
```

生成文件：

```
target/x86_64-pc-windows-msvc/release/codex-desktop-installer.exe
```

## GitHub Actions

推送到 main 或手动触发 Actions 会构建 Windows x64 EXE，并上传为 30 天有效的构建制品。推送 v 开头的 tag 会自动创建 GitHub Release 并附上 EXE 与 SHA256 校验文件。

## 发布前检查

- 在干净的 Windows 10/11 x64 设备上测试安装、重复运行、启动和失败恢复。
- 验证不同网络环境下的下载行为。
- 正式向客户分发前，建议使用代码签名证书对 EXE 进行 Authenticode 签名。
- 当前版本尚未经过 Windows 真机安装验证；请以 GitHub Actions 构建和后续实机测试结果为准。

## 隐私

本程序不收集 ChatGPT 账号、密码、Cookie、Token、API Key 或个人文件，不上传安装日志。下载仅访问 OpenAI 官方 MSIX 地址；安装由 Windows 自带的 AppX 部署机制完成。
