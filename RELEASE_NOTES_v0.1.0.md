# Codex Desktop Installer v0.1.0 Preview

这是项目的首个公开预览版本，面向 Windows x64 用户。

## 本次包含

- Windows 版本与 x64 架构检测。
- 检查官方 ChatGPT Windows 桌面应用是否已安装。
- 从 OpenAI 官方分发地址下载 x64 MSIX。
- 显示真实下载进度。
- 调用 Windows AppX 部署组件安装官方应用。
- 安装后重新检测应用包。
- 检测到应用已安装时，提供一键启动入口。
- 安装失败时提供 OpenAI 官方下载页面。
- 修复中文系统字体回退与窗口底部背景绘制问题。

## 下载文件

| 文件 | 用途 |
| --- | --- |
| \`codex-desktop-installer.exe\` | Windows x64 安装器 |
| \`SHA256SUMS.txt\` | 安装器 SHA256 校验值 |

建议下载 EXE 与校验文件后，使用 PowerShell 验证：

\`\`\`powershell
Get-FileHash .\\codex-desktop-installer.exe -Algorithm SHA256
\`\`\`

将结果与本 Release 的 \`SHA256SUMS.txt\` 比对。若不一致，请不要运行。

## 系统要求

- Windows 10 build 17763 或更高版本。
- x64（Intel / AMD）处理器。
- 可访问 OpenAI 官方下载地址的网络连接。

当前版本不支持 ARM64。

## 已知限制

- 这是首个公开预览版本，尚未覆盖多种 Windows 设备和网络环境的首次安装测试。
- 当前只检测和安装当前用户的官方应用包。
- 安装器尚未进行 Authenticode 代码签名，Windows 可能显示未知发布者或 SmartScreen 提示。
- 如果官方安装包地址或 Windows AppX 部署策略发生变化，可能需要更新安装器。

## 测试说明

已在一台 Windows x64 设备上验证安装器能够启动、识别已安装的官方应用并提供启动入口。全新设备首次安装仍需要更多实际环境验证。

## 安全说明

本项目是第三方安装辅助工具，与 OpenAI / Microsoft 无隶属关系。安装器不收集账号、密码、Cookie、Token 或 API Key；不修改或重新打包官方 MSIX；不关闭 Windows 安全功能。
