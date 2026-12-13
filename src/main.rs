#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};
use reqwest::blocking::Client;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use std::process::Command;
#[cfg(windows)]
use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const PACKAGE_URL: &str = "https://persistent.oaistatic.com/codex-app-prod/ChatGPT-x64.msix";
const OFFICIAL_INSTALLER: &str =
    "https://get.microsoft.com/installer/download/9PLM9XGG6VKS?cid=website_cta_psi";
const OFFICIAL_DOWNLOAD_PAGE: &str = "https://chatgpt.com/download/";
const PACKAGE_ID: &str = "OpenAI.Codex";
const MIN_WINDOWS_BUILD: u32 = 17763;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Clone)]
struct SystemInfo {
    windows: String,
    build: u32,
    architecture: String,
    supported: bool,
    installed: Option<String>,
}

enum Message {
    Checked(Result<SystemInfo, String>),
    Downloading(u64, Option<u64>),
    Installing,
    Finished(Result<String, String>),
}

enum State {
    Checking,
    Ready,
    Installed(String),
    Downloading(u64, Option<u64>),
    Installing,
    Success(String),
    Error(String),
    Unsupported(String),
}

#[derive(Clone, Copy)]
enum Action {
    Install,
    Launch,
    OfficialInstaller,
    DownloadPage,
}

struct Installer {
    state: State,
    info: Option<SystemInfo>,
    tx: Sender<Message>,
    rx: Receiver<Message>,
}

impl Installer {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = Color32::from_rgb(246, 248, 252);
        cc.egui_ctx.set_visuals(visuals);

        let (tx, rx) = mpsc::channel();
        let check_tx = tx.clone();
        thread::spawn(move || {
            let _ = check_tx.send(Message::Checked(detect_system()));
        });

        Self {
            state: State::Checking,
            info: None,
            tx,
            rx,
        }
    }

    fn install(&mut self) {
        self.state = State::Downloading(0, None);
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = install_official_app(&tx);
            let _ = tx.send(Message::Finished(result));
        });
    }

    fn launch(&mut self) {
        match launch_official_app() {
            Ok(()) => self.state = State::Success("官方应用已启动。".into()),
            Err(error) => self.state = State::Error(error),
        }
    }

    fn open_official_installer(&mut self) {
        if open::that(OFFICIAL_INSTALLER).is_err()
            && open::that(OFFICIAL_DOWNLOAD_PAGE).is_err()
        {
            self.state = State::Error(format!(
                "无法打开官方安装页面。请访问 {}",
                OFFICIAL_DOWNLOAD_PAGE
            ));
        }
    }

    fn receive_messages(&mut self) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                Message::Checked(Ok(info)) => {
                    self.state = if !info.supported {
                        State::Unsupported(format!(
                            "需要 Windows 10 build {} 或更高版本，以及 x64 处理器。当前检测：{}，build {}，{}。",
                            MIN_WINDOWS_BUILD, info.windows, info.build, info.architecture
                        ))
                    } else if let Some(version) = &info.installed {
                        State::Installed(version.clone())
                    } else {
                        State::Ready
                    };
                    self.info = Some(info);
                }
                Message::Checked(Err(error)) => self.state = State::Error(error),
                Message::Downloading(done, total) => {
                    self.state = State::Downloading(done, total)
                }
                Message::Installing => self.state = State::Installing,
                Message::Finished(Ok(message)) => self.state = State::Success(message),
                Message::Finished(Err(error)) => self.state = State::Error(error),
            }
        }
    }
}

impl eframe::App for Installer {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.receive_messages();
        ctx.request_repaint_after(Duration::from_millis(120));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut action = None;

        // Paint the complete client area so unused space never exposes the
        // renderer's black clear color (visible as a strip at the bottom).
        ui.painter().rect_filled(
            ui.max_rect(),
            0.0,
            Color32::from_rgb(246, 248, 252),
        );

        egui::Frame::new()
            .fill(Color32::from_rgb(246, 248, 252))
            .inner_margin(egui::Margin::same(28))
            .show(ui, |ui| {
                ui.set_min_width(500.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("CODEX DESKTOP INSTALLER")
                            .size(12.0)
                            .strong()
                            .color(Color32::from_rgb(85, 101, 128)),
                    );
                    ui.add_space(22.0);
                    ui.label(
                        RichText::new("Codex 桌面端一键安装器")
                            .size(25.0)
                            .strong()
                            .color(Color32::from_rgb(25, 36, 56)),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("安装 OpenAI 官方 Windows 桌面应用")
                            .size(13.0)
                            .color(Color32::from_rgb(105, 118, 140)),
                    );
                    ui.add_space(25.0);
                });

                egui::Frame::group(ui.style())
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::same(24))
                    .show(ui, |ui| {
                        ui.set_min_height(285.0);
                        ui.vertical_centered(|ui| match &self.state {
                            State::Checking => {
                                ui.add_space(62.0);
                                ui.spinner();
                                ui.add_space(14.0);
                                ui.heading("正在检查电脑环境…");
                                ui.label("请稍候，无需进行任何设置。");
                            }
                            State::Ready => {
                                ui.add_space(35.0);
                                ui.heading("准备就绪");
                                ui.add_space(10.0);
                                ui.label("将从 OpenAI 官方地址下载最新 x64 安装包。");
                                ui.add_space(28.0);
                                if primary_button(ui, "立即安装") {
                                    action = Some(Action::Install);
                                }
                            }
                            State::Installed(version) => {
                                ui.add_space(34.0);
                                ui.heading("检测到应用已安装");
                                ui.add_space(10.0);
                                ui.label(format!("当前版本：{}", version));
                                ui.label("打开应用后，从导航菜单选择 Codex。");
                                ui.add_space(28.0);
                                if primary_button(ui, "打开 ChatGPT / Codex") {
                                    action = Some(Action::Launch);
                                }
                            }
                            State::Downloading(done, total) => {
                                ui.add_space(35.0);
                                ui.heading("正在下载官方安装包…");
                                ui.add_space(24.0);
                                if let Some(total) = total.filter(|n| *n > 0) {
                                    let progress = (*done as f32 / total as f32).clamp(0.0, 1.0);
                                    ui.add(
                                        egui::ProgressBar::new(progress)
                                            .desired_width(340.0)
                                            .show_percentage(),
                                    );
                                    ui.label(format!("{} / {}", format_bytes(*done), format_bytes(total)));
                                } else {
                                    ui.spinner();
                                    ui.label(format!("已下载 {}", format_bytes(*done)));
                                }
                                ui.add_space(16.0);
                                ui.label("请保持网络连接，不要关闭安装器。");
                            }
                            State::Installing => {
                                ui.add_space(65.0);
                                ui.spinner();
                                ui.add_space(15.0);
                                ui.heading("正在安装官方应用…");
                                ui.label("Windows 正在验证并注册应用程序包。");
                            }
                            State::Success(message) => {
                                ui.add_space(38.0);
                                ui.heading(RichText::new("安装成功").color(Color32::from_rgb(25, 145, 98)));
                                ui.add_space(12.0);
                                ui.label(message);
                                ui.add_space(25.0);
                                if primary_button(ui, "打开 ChatGPT / Codex") {
                                    action = Some(Action::Launch);
                                }
                            }
                            State::Error(error) => {
                                ui.add_space(22.0);
                                ui.heading(RichText::new("安装未完成").color(Color32::from_rgb(190, 104, 42)));
                                ui.add_space(10.0);
                                egui::ScrollArea::vertical()
                                    .max_height(90.0)
                                    .show(ui, |ui| {
                                        ui.label(error);
                                    });
                                ui.add_space(20.0);
                                if primary_button(ui, "重试安装") {
                                    action = Some(Action::Install);
                                }
                                ui.add_space(8.0);
                                if secondary_button(ui, "打开官方安装页面") {
                                    action = Some(Action::OfficialInstaller);
                                }
                            }
                            State::Unsupported(reason) => {
                                ui.add_space(45.0);
                                ui.heading("暂不支持此设备");
                                ui.add_space(12.0);
                                ui.label(reason);
                                ui.add_space(25.0);
                                if secondary_button(ui, "查看官方安装页面") {
                                    action = Some(Action::DownloadPage);
                                }
                            }
                        });
                    });

                ui.add_space(18.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("第三方安装辅助工具 · 仅使用官方安装源 · 不收集账号信息")
                            .size(10.0)
                            .color(Color32::from_rgb(135, 147, 166)),
                    );
                    if let Some(info) = &self.info {
                        ui.label(
                            RichText::new(format!(
                                "{} · Build {} · {} · v{}",
                                info.windows, info.build, info.architecture, APP_VERSION
                            ))
                            .size(10.0)
                            .color(Color32::from_rgb(155, 165, 181)),
                        );
                    }
                });
            });

        match action {
            Some(Action::Install) => self.install(),
            Some(Action::Launch) => self.launch(),
            Some(Action::OfficialInstaller) => self.open_official_installer(),
            Some(Action::DownloadPage) => {
                if open::that(OFFICIAL_DOWNLOAD_PAGE).is_err() {
                    self.state = State::Error("无法打开官方网页。".into());
                }
            }
            None => {}
        }
    }
}

fn primary_button(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add_sized(
        [300.0, 46.0],
        egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
            .fill(Color32::from_rgb(42, 99, 214))
            .corner_radius(10),
    )
    .clicked()
}

fn secondary_button(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add_sized(
        [300.0, 40.0],
        egui::Button::new(label)
            .fill(Color32::from_rgb(244, 246, 250))
            .corner_radius(10),
    )
    .clicked()
}

fn format_bytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

#[cfg(windows)]
fn powershell(script: &str) -> Result<String, String> {
    let mut command = Command::new("powershell.exe");
    command.args([
        "-NoLogo",
        "-NoProfile",
        "-NonInteractive",
        "-WindowStyle",
        "Hidden",
        "-Command",
        script,
    ]);
    command.creation_flags(CREATE_NO_WINDOW);

    let output = command
        .output()
        .map_err(|e| format!("无法启动 Windows 安装组件：{}", e))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if detail.is_empty() {
            format!("Windows 安装组件执行失败，退出码 {:?}。", output.status.code())
        } else {
            detail
        })
    }
}

#[cfg(windows)]
fn detect_installed_version() -> Option<String> {
    let script = "$p = Get-AppxPackage -Name 'OpenAI.Codex' | Select-Object -First 1; if ($p) { [Console]::Out.Write($p.Version) }";
    powershell(script).ok().filter(|s| !s.is_empty())
}

#[cfg(windows)]
fn detect_system() -> Result<SystemInfo, String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm
        .open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion")
        .map_err(|e| format!("无法读取 Windows 版本信息：{}", e))?;

    let windows = key
        .get_value::<String, _>("ProductName")
        .unwrap_or_else(|_| "Windows".into());
    let build = key
        .get_value::<String, _>("CurrentBuildNumber")
        .unwrap_or_else(|_| "0".into())
        .parse::<u32>()
        .unwrap_or(0);

    let arch = std::env::var("PROCESSOR_ARCHITEW6432")
        .or_else(|_| std::env::var("PROCESSOR_ARCHITECTURE"))
        .unwrap_or_else(|_| "Unknown".into())
        .to_ascii_uppercase();

    let architecture = match arch.as_str() {
        "AMD64" | "X86_64" => "x64",
        "ARM64" => "ARM64",
        "X86" => "x86",
        _ => "Unknown",
    }
    .to_string();

    Ok(SystemInfo {
        windows,
        build,
        supported: build >= MIN_WINDOWS_BUILD && architecture == "x64",
        architecture,
        installed: detect_installed_version(),
    })
}

#[cfg(not(windows))]
fn detect_system() -> Result<SystemInfo, String> {
    Err("此安装器仅支持 Windows。".into())
}

fn install_official_app(tx: &Sender<Message>) -> Result<String, String> {
    #[cfg(not(windows))]
    {
        let _ = tx;
        Err("此安装器仅支持 Windows。".into())
    }

    #[cfg(windows)]
    {
        let info = detect_system()?;
        if !info.supported {
            return Err(format!(
                "当前设备暂不支持：{} / {}。",
                info.windows, info.architecture
            ));
        }
        if let Some(version) = info.installed {
            return Ok(format!("检测到官方应用已安装，版本 {}。", version));
        }

        let local = std::env::var("LOCALAPPDATA")
            .map_err(|_| "无法定位当前用户的应用数据目录。".to_string())?;
        let directory = PathBuf::from(local).join("CodexDesktopInstaller");
        fs::create_dir_all(&directory)
            .map_err(|e| format!("无法创建临时安装目录：{}", e))?;
        let package = directory.join("ChatGPT-x64.msix");

        let client = Client::builder()
            .connect_timeout(Duration::from_secs(20))
            .timeout(Duration::from_secs(600))
            .user_agent(concat!("CodexDesktopInstaller/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| format!("无法初始化下载连接：{}", e))?;

        let mut response = client
            .get(PACKAGE_URL)
            .send()
            .map_err(|e| format!("连接 OpenAI 官方下载源失败：{}", e))?;

        if !response.status().is_success() {
            return Err(format!("官方下载源返回 HTTP {}。", response.status()));
        }

        let total = response.content_length();
        let mut file =
            File::create(&package).map_err(|e| format!("无法创建安装包文件：{}", e))?;
        let mut downloaded = 0_u64;
        let mut buffer = [0_u8; 64 * 1024];

        loop {
            let count = response
                .read(&mut buffer)
                .map_err(|e| format!("下载中断：{}", e))?;
            if count == 0 {
                break;
            }
            file.write_all(&buffer[..count])
                .map_err(|e| format!("保存安装包失败：{}", e))?;
            downloaded += count as u64;
            let _ = tx.send(Message::Downloading(downloaded, total));
        }

        file.sync_all()
            .map_err(|e| format!("无法完成安装包写入：{}", e))?;
        drop(file);

        let size = fs::metadata(&package).map(|m| m.len()).unwrap_or(0);
        if size < 1_048_576 {
            let _ = fs::remove_file(&package);
            return Err("下载文件不完整，未达到有效安装包大小。请重试。".into());
        }

        let _ = tx.send(Message::Installing);
        let script = r#"$ErrorActionPreference = 'Stop'; $path = Join-Path $env:LOCALAPPDATA 'CodexDesktopInstaller\ChatGPT-x64.msix'; try { Add-AppxPackage -Path $path -ErrorAction Stop; exit 0 } catch { [Console]::Error.WriteLine($_.Exception.Message); exit 1 }"#;
        let install_result = powershell(script);
        let _ = fs::remove_file(&package);
        install_result?;

        for _ in 0..20 {
            thread::sleep(Duration::from_millis(1500));
            if let Some(version) = detect_installed_version() {
                return Ok(format!(
                    "官方桌面应用已安装，版本 {}。现在可以打开应用并选择 Codex。",
                    version
                ));
            }
        }

        Err("安装命令已执行，但暂时没有检测到已注册的官方应用。请重新检查，或使用官方安装页面。".into())
    }
}

#[cfg(windows)]
fn launch_official_app() -> Result<(), String> {
    let script = r#"$p = Get-AppxPackage -Name 'OpenAI.Codex' | Select-Object -First 1; if (-not $p) { [Console]::Error.WriteLine('未检测到官方应用'); exit 2 }; $prefix = $p.PackageFamilyName + '!'; $a = Get-StartApps | Where-Object { $_.AppID.StartsWith($prefix) } | Select-Object -First 1; if (-not $a) { [Console]::Error.WriteLine('未找到应用启动入口'); exit 3 }; Start-Process explorer.exe -ArgumentList ('shell:AppsFolder\' + $a.AppID); exit 0"#;
    powershell(script).map(|_| ())
}

#[cfg(not(windows))]
fn launch_official_app() -> Result<(), String> {
    Err("此安装器仅支持 Windows。".into())
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([620.0, 650.0])
            .with_min_inner_size([560.0, 600.0])
            .with_resizable(false),
        // eframe 0.37's system font provider supplies missing CJK glyphs
        // from fonts installed in Windows (e.g. Microsoft YaHei).
        system_font_fallback: true,
        ..Default::default()
    };

    eframe::run_native(
        "Codex 桌面端一键安装器",
        options,
        Box::new(|cc| Ok(Box::new(Installer::new(cc)))),
    )
}
