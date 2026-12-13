# Codex Desktop Installer v0.1.1 Preview

本版本重点改进安装包缓存与下载可靠性。

## 新增与改进

- 下载完成后保留官方 ChatGPT x64 MSIX，不再在安装后删除。
- 安装前检查本地缓存是否完整。
- 校验 ZIP/MSIX 结构、OpenAI.Codex 应用清单、AppxBlockMap 和签名文件。
- 首次下载时验证 ZIP 条目完整性，并保存 SHA256；再次使用缓存时重新计算 SHA256，发现文件变化或损坏则重新下载。
- 下载采用临时文件，完整校验通过后才写入正式缓存路径，避免中断下载被误认为有效安装包。
- 网络可用时通过官方源 HTTP 元数据检查缓存是否仍对应当前版本。
- 官方源暂时不可达时，允许复用已验证的本地缓存。
- 启用 reqwest system-proxy 功能，以适配通过系统代理环境配置的网络。
- 增加“检查缓存 / 复用缓存”状态提示。

## 缓存位置

```text
%LOCALAPPDATA%\\CodexDesktopInstaller\\ChatGPT-x64.msix
```

## 下载来源

仍然只从 OpenAI 官方 MSIX 地址下载：

https://persistent.oaistatic.com/codex-app-prod/ChatGPT-x64.msix

安装器 EXE 从本项目 GitHub Releases 下载。两者是不同的网络请求地址。

## 安装路径说明

ChatGPT Windows 桌面应用采用 MSIX 部署。Windows 管理应用包实际安装位置，当前版本不提供任意文件夹安装路径。Windows MSIX 支持指定已注册的应用包卷，但此版本暂不开放自定义卷选项，待验证 OpenAI 应用包在非默认卷上的兼容性后再考虑加入。

## 系统要求

- Windows 10 build 17763 或更高版本。
- x64（Intel / AMD）处理器。
- 首次下载时需要能够访问 `persistent.oaistatic.com`，或使用系统支持的代理配置。
- 已有完整缓存时，可在官方源暂时不可用的情况下尝试安装。

## 已知限制

- 本版本仍为 Preview，尚未在不同地区、运营商和无代理网络环境中完成充分测试。
- Watt Toolkit 的 GitHub 加速不等于对 `persistent.oaistatic.com` 的加速；是否能帮助该下载取决于具体代理/规则模式。
- 尚未 Authenticode 签名。

## 安全说明

安装包只从 OpenAI 官方分发域名获取。缓存通过结构检查和 SHA256 校验；最终安装仍由 Windows AppX 部署机制执行签名与部署验证。项目不收集 ChatGPT 账号、密码、Cookie、Token 或 API Key。
