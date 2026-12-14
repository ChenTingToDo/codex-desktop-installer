#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};
use reqwest::blocking::Client;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use zip::ZipArchive;
use sha2::{Digest, Sha256};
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
enum AppInstallStatus {
    Installed(String),
    NotInstalled,
    DetectionFailed(String),
}

struct SystemInfo {
    windows: String,
    build: u32,
    architecture: String,
    supported: bool,
    app_status: AppInstallStatus,
    cached_package: bool,
}

enum Message {
    Checked(Result<SystemInfo, String>),
    Downloading(u64, Option<u64>),
    VerifyingPackage,
    UsingCachedPackage,
    RequestingAdmin,
    Installing,
    Finished(Result<String, String>),
}

enum State {
    Checking,
    DetectionFailed(String),
    Ready,
    Installed(String),
    CheckingPackage,
    Downloading(u64, Option<u64>),
    VerifyingPackage,
    UsingCachedPackage,
    RequestingAdmin,
    Installing,
    Success(String),
    Error(String),
    Unsupported(String),
}

#[derive(Clone, Copy)]
enum Action {
    Install,
    RetryDetection,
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
        let mut installer = Self {
            state: State::Checking,
            info: None,
            tx,
            rx,
        };
        installer.start_detection();
        installer
    }

    fn start_detection(&mut self) {
        self.state = State::Checking;
        self.info = None;
        let check_tx = self.tx.clone();
        thread::spawn(move || {
            let _ = check_tx.send(Message::Checked(detect_system()));
        });
    }

    fn install(&mut self) {
        self.state = State::CheckingPackage;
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
                    } else {
                        match &info.app_status {
                            AppInstallStatus::Installed(version) => State::Installed(version.clone()),
                            AppInstallStatus::NotInstalled => State::Ready,
                            AppInstallStatus::DetectionFailed(error) => State::DetectionFailed(error.clone()),
                        }
                    };
                    self.info = Some(info);
                }
                Message::Checked(Err(error)) => self.state = State::DetectionFailed(error),
                Message::Downloading(done, total) => {
                    self.state = State::Downloading(done, total)
                }
                Message::VerifyingPackage => self.state = State::VerifyingPackage,
                Message::UsingCachedPackage => self.state = State::UsingCachedPackage,
                Message::RequestingAdmin => self.state = State::RequestingAdmin,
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
                            State::DetectionFailed(error) => {
                                ui.add_space(24.0);
                                ui.heading(RichText::new("暂时无法确认安装状态").color(Color32::from_rgb(190, 104, 42)));
                                ui.add_space(10.0);
                                ui.label("为避免重复下载，安装器已暂停后续操作。请重新检测。");
                                egui::ScrollArea::vertical()
                                    .max_height(75.0)
                                    .show(ui, |ui| {
                                        ui.label(error);
                                    });
                                ui.add_space(18.0);
                                if primary_button(ui, "重新检测") {
                                    action = Some(Action::RetryDetection);
                                }
                            }
                            State::Ready => {
                                ui.add_space(35.0);
                                ui.heading("准备就绪");
                                ui.add_space(10.0);
                                if self.info.as_ref().map(|info| info.cached_package).unwrap_or(false) {
                                    ui.label("已发现本地安装包缓存，验证通过后将跳过重复下载。");
                                } else {
                                    ui.label("将从 OpenAI 官方地址下载最新 x64 安装包。");
                                }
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
                            State::CheckingPackage => {
                                ui.add_space(62.0);
                                ui.spinner();
                                ui.add_space(14.0);
                                ui.heading("正在检查本地安装包…");
                                ui.label("先验证缓存和官方版本信息，避免重复下载。");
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
                            State::VerifyingPackage => {
                                ui.add_space(62.0);
                                ui.spinner();
                                ui.add_space(14.0);
                                ui.heading("正在验证安装包…");
                                ui.label("正在检查 MSIX 内容与文件完整性，请稍候。");
                            }
                            State::UsingCachedPackage => {
                                ui.add_space(62.0);
                                ui.spinner();
                                ui.add_space(14.0);
                                ui.heading("已找到完整安装包");
                                ui.label("本次跳过下载，正在准备安装。");
                            }
                            State::RequestingAdmin => {
                                ui.add_space(62.0);
                                ui.spinner();
                                ui.add_space(14.0);
                                ui.heading("需要 Windows 管理员授权");
                                ui.label("请在系统弹窗中确认；安装器本身不会始终以管理员身份运行。");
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
            Some(Action::RetryDetection) => self.start_detection(),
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
    let wrapped_script = format!(
        "$utf8 = [System.Text.UTF8Encoding]::new($false); [Console]::OutputEncoding = $utf8; [Console]::InputEncoding = $utf8; $ErrorActionPreference = 'Stop'; {}",
        script
    );

    let mut command = Command::new("powershell.exe");
    command.args([
        "-NoLogo",
        "-NoProfile",
        "-NonInteractive",
        "-WindowStyle",
        "Hidden",
        "-Command",
        &wrapped_script,
    ]);
    command.creation_flags(CREATE_NO_WINDOW);

    let output = command
        .output()
        .map_err(|e| format!("无法启动 Windows 安装组件：{}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

    if output.status.success() {
        Ok(stdout)
    } else {
        let detail = if !stderr.is_empty() && !stdout.is_empty() {
            format!("{}\n{}", stderr, stdout)
        } else if !stderr.is_empty() {
            stderr
        } else if !stdout.is_empty() {
            stdout
        } else {
            format!("Windows 安装组件执行失败，退出码 {:?}。", output.status.code())
        };
        Err(detail)
    }
}

fn parse_app_status_output(output: &str) -> Result<AppInstallStatus, String> {
    let output = output.trim();
    if output == "NOT_INSTALLED" {
        return Ok(AppInstallStatus::NotInstalled);
    }
    if let Some(version) = output.strip_prefix("INSTALLED|") {
        let version = version.trim();
        if !version.is_empty() {
            return Ok(AppInstallStatus::Installed(version.to_string()));
        }
        return Err("Windows 返回了已安装标记，但没有返回应用版本。".into());
    }
    Err(if output.is_empty() {
        "Windows 应用检测命令没有返回结果。".into()
    } else {
        format!("Windows 返回了无法识别的检测结果：{}", output)
    })
}

#[cfg(windows)]
fn detect_installed_status() -> AppInstallStatus {
    let script = r#"
try {
    # Enumerate the current user's AppX inventory first. A successful empty
    # filtered query alone is not enough to prove that package detection worked.
    $allPackages = @(Get-AppxPackage -ErrorAction Stop)
    if ($allPackages.Count -eq 0) {
        throw 'The current user AppX inventory was empty; installation state is unknown.'
    }

    $package = $allPackages |
        Where-Object {
            $_.Name -eq 'OpenAI.Codex' -or
            $_.PackageFamilyName -like 'OpenAI.Codex_*'
        } |
        Select-Object -First 1

    if ($null -ne $package) {
        [Console]::Out.WriteLine(('INSTALLED|' + [string]$package.Version))
    } else {
        [Console]::Out.WriteLine('NOT_INSTALLED')
    }
    exit 0
} catch {
    [Console]::Error.WriteLine($_.Exception.ToString())
    exit 17
}
"#;

    let mut last_error = String::from("Windows 没有返回可识别的应用检测结果。");
    let mut consecutive_not_installed = 0_u8;

    for attempt in 0..4 {
        match powershell(script) {
            Ok(output) => match parse_app_status_output(&output) {
                Ok(AppInstallStatus::Installed(version)) => {
                    return AppInstallStatus::Installed(version);
                }
                Ok(AppInstallStatus::NotInstalled) => {
                    consecutive_not_installed += 1;
                    if consecutive_not_installed >= 2 {
                        return AppInstallStatus::NotInstalled;
                    }
                    last_error = "首次查询未发现 Codex，正在进行二次确认，暂不开始下载。".into();
                }
                Ok(AppInstallStatus::DetectionFailed(error)) => {
                    consecutive_not_installed = 0;
                    last_error = error;
                }
                Err(error) => {
                    consecutive_not_installed = 0;
                    last_error = error;
                }
            },
            Err(error) => {
                consecutive_not_installed = 0;
                last_error = error;
            }
        }

        if attempt < 3 {
            let delay_ms = 450_u64 << attempt;
            thread::sleep(Duration::from_millis(delay_ms));
        }
    }

    AppInstallStatus::DetectionFailed(last_error)
}

#[cfg(not(windows))]
fn detect_installed_status() -> AppInstallStatus {
    AppInstallStatus::DetectionFailed("此安装器仅支持 Windows。".into())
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
        app_status: detect_installed_status(),
        cached_package: package_cache_paths()
            .ok()
            .map(|(package, _)| validate_msix(&package, false).is_ok())
            .unwrap_or(false),
    })
}

#[cfg(not(windows))]
fn detect_system() -> Result<SystemInfo, String> {
    Err("此安装器仅支持 Windows。".into())
}


#[cfg(windows)]
fn package_cache_paths() -> Result<(PathBuf, PathBuf), String> {
    let local = std::env::var("LOCALAPPDATA")
        .map_err(|_| "无法定位当前用户的应用数据目录。".to_string())?;
    let directory = PathBuf::from(local).join("CodexDesktopInstaller");
    fs::create_dir_all(&directory)
        .map_err(|e| format!("无法创建安装包缓存目录：{}", e))?;
    let package = directory.join("ChatGPT-x64.msix");
    let metadata = directory.join("ChatGPT-x64.msix.meta");
    Ok((package, metadata))
}

#[cfg(windows)]
fn validate_msix(path: &Path, verify_all_entries: bool) -> Result<(), String> {
    let size = fs::metadata(path)
        .map_err(|e| format!("无法读取安装包：{}", e))?
        .len();
    if size < 1_048_576 {
        return Err("文件体积异常，安装包可能没有下载完整。".into());
    }

    let file = File::open(path).map_err(|e| format!("无法打开安装包：{}", e))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| format!("MSIX 压缩包结构损坏：{}", e))?;

    let mut manifest = String::new();
    archive
        .by_name("AppxManifest.xml")
        .map_err(|_| "安装包缺少 AppxManifest.xml。".to_string())?
        .read_to_string(&mut manifest)
        .map_err(|e| format!("无法读取应用清单：{}", e))?;

    if !manifest.contains("OpenAI.Codex") || !manifest.to_ascii_lowercase().contains("x64") {
        return Err("安装包身份或处理器架构与预期的 OpenAI Codex x64 不匹配。".into());
    }

    let block_map_size = archive
        .by_name("AppxBlockMap.xml")
        .map_err(|_| "安装包缺少 AppxBlockMap.xml。".to_string())?
        .size();
    let signature_size = archive
        .by_name("AppxSignature.p7x")
        .map_err(|_| "安装包缺少 AppxSignature.p7x。".to_string())?
        .size();

    if block_map_size == 0 || signature_size == 0 {
        return Err("安装包的完整性清单或签名文件为空。".into());
    }

    if verify_all_entries {
        for index in 0..archive.len() {
            let mut entry = archive
                .by_index(index)
                .map_err(|e| format!("读取安装包条目失败：{}", e))?;
            io::copy(&mut entry, &mut io::sink())
                .map_err(|e| format!("安装包内容校验失败：{}", e))?;
        }
    }

    Ok(())
}

#[cfg(windows)]
fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("无法读取安装包进行校验：{}", e))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 1024 * 1024];
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|e| format!("计算安装包 SHA256 失败：{}", e))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(windows)]
fn metadata_value(metadata: &Path, key: &str) -> Option<String> {
    fs::read_to_string(metadata).ok().and_then(|text| {
        text.lines()
            .find_map(|line| line.strip_prefix(&format!("{}=", key)))
            .map(str::to_string)
            .filter(|value| !value.is_empty())
    })
}

#[cfg(windows)]
fn cached_package_is_current(
    client: &Client,
    package: &Path,
    metadata: &Path,
) -> bool {
    if validate_msix(package, false).is_err() {
        return false;
    }

    let expected_hash = match metadata_value(metadata, "sha256") {
        Some(hash) => hash,
        None => return false,
    };
    let actual_hash = match sha256_file(package) {
        Ok(hash) => hash,
        Err(_) => return false,
    };
    if !actual_hash.eq_ignore_ascii_case(&expected_hash) {
        return false;
    }

    let local_size = match fs::metadata(package) {
        Ok(meta) => meta.len(),
        Err(_) => return false,
    };

    // A metadata-only request checks whether OpenAI has replaced the
    // latest-package alias. If the network is unavailable, a valid cache
    // remains usable for an offline retry.
    let response = match client
        .head(PACKAGE_URL)
        .timeout(Duration::from_secs(12))
        .send()
    {
        Ok(response) if response.status().is_success() => response,
        _ => return true,
    };

    if let Some(remote_size) = response.content_length() {
        if remote_size != local_size {
            return false;
        }
    }

    let remote_etag = response
        .headers()
        .get("etag")
        .and_then(|value| value.to_str().ok());
    let local_etag = metadata_value(metadata, "etag");
    if let (Some(remote), Some(local)) = (remote_etag, local_etag.as_deref()) {
        return remote == local;
    }

    let remote_modified = response
        .headers()
        .get("last-modified")
        .and_then(|value| value.to_str().ok());
    let local_modified = metadata_value(metadata, "last-modified");
    if let (Some(remote), Some(local)) = (remote_modified, local_modified.as_deref()) {
        return remote == local;
    }

    // A structurally valid cache with a matching SHA256 is reusable when the
    // server does not provide comparable version metadata. Avoid redownloading
    // solely because an ETag or Last-Modified header was unavailable locally.
    true
}

fn is_admin_required_error(error: &str) -> bool {
    let upper = error.to_ascii_uppercase();
    upper.contains("0X80073D28")
        || upper.contains("80073D28")
        || upper.contains("ERROR_PACKAGED_SERVICE_REQUIRES_ADMIN_PRIVILEGES")
}

#[cfg(windows)]
fn ps_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

#[cfg(windows)]
fn install_with_elevation(package: &Path) -> Result<(), String> {
    let expected_sid = powershell(
        "[Console]::Out.Write([Security.Principal.WindowsIdentity]::GetCurrent().User.Value)"
    )?;
    let expected_sid = expected_sid.trim();
    if expected_sid.is_empty() {
        return Err("无法确认当前 Windows 用户身份，已取消管理员安装以避免装到错误账户。".into());
    }

    let result_path = package.with_extension("elevated-install.log");
    let _ = fs::remove_file(&result_path);

    let child_script = format!(
        "$ErrorActionPreference = 'Stop'; $expectedSid = {}; $packagePath = {}; $resultPath = {}; $currentSid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value; if ($currentSid -ne $expectedSid) {{ exit 31 }}; try {{ Add-AppxPackage -Path $packagePath -ErrorAction Stop; exit 0 }} catch {{ $hr = '0x{{0:X8}}' -f $_.Exception.HResult; $detail = ('HRESULT=' + $hr + [Environment]::NewLine + $_.Exception.ToString()); try {{ Set-Content -LiteralPath $resultPath -Value $detail -Encoding UTF8 }} catch {{}}; exit 1 }}",
        ps_quote(expected_sid),
        ps_quote(&package.to_string_lossy()),
        ps_quote(&result_path.to_string_lossy())
    );

    let parent_script = format!(
        "$childScript = {}; $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($childScript)); $argumentLine = '-NoProfile -NonInteractive -WindowStyle Hidden -EncodedCommand ' + $encoded; try {{ $process = Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList $argumentLine -Wait -PassThru -ErrorAction Stop; [Console]::Out.Write('ELEVATED_EXIT|' + $process.ExitCode) }} catch {{ if ($_.Exception.NativeErrorCode -eq 1223) {{ [Console]::Out.Write('UAC_CANCELLED') }} else {{ [Console]::Error.WriteLine($_.Exception.ToString()); exit 1 }} }}",
        ps_quote(&child_script)
    );

    let output = powershell(&parent_script)?;
    let output = output.trim();

    if output == "UAC_CANCELLED" {
        return Err("你取消了 Windows 管理员授权，安装没有继续。已下载的安装包会保留，下次可以直接重试。".into());
    }

    let exit_code = output
        .strip_prefix("ELEVATED_EXIT|")
        .and_then(|value| value.parse::<i32>().ok())
        .ok_or_else(|| format!("无法确认管理员安装结果：{}", output))?;

    match exit_code {
        0 => Ok(()),
        31 => Err("Windows 要求管理员授权，但弹出的管理员账户与当前登录账户不同。为避免把 Codex 安装到另一个账户，安装器已停止。请使用当前账户的管理员授权，或联系管理员协助安装。安装包已保留。".into()),
        _ => {
            if let AppInstallStatus::Installed(_) = detect_installed_status() {
                let _ = fs::remove_file(&result_path);
                return Ok(());
            }
            let detail = fs::read_to_string(&result_path).unwrap_or_default();
            let _ = fs::remove_file(&result_path);
            if detail.trim().is_empty() {
                Err(format!("管理员授权后安装仍未成功（退出代码 {}）。安装包已保留，可以重试。", exit_code))
            } else {
                Err(format!("管理员授权后安装仍未成功：\n{}\n安装包已保留。", detail.trim()))
            }
        }
    }
}

#[cfg(windows)]
fn wait_for_installed_app() -> Result<String, String> {
    let mut last_detection_error = None;
    for _ in 0..12 {
        match detect_installed_status() {
            AppInstallStatus::Installed(version) => return Ok(version),
            AppInstallStatus::NotInstalled => {}
            AppInstallStatus::DetectionFailed(error) => last_detection_error = Some(error),
        }
        thread::sleep(Duration::from_millis(900));
    }

    if let Some(error) = last_detection_error {
        Err(format!(
            "安装命令已执行，但 Windows 暂时无法确认应用是否已注册。请重新检测；安装包已保留。\n{}",
            error
        ))
    } else {
        Err("安装命令已执行，但当前 Windows 用户下仍未检测到 Codex。安装包已保留，可以重试。".into())
    }
}

#[cfg(windows)]
fn install_official_app(tx: &Sender<Message>) -> Result<String, String> {
    let info = detect_system()?;
    if !info.supported {
        return Err(format!(
            "当前设备暂不支持：{} / {}。",
            info.windows, info.architecture
        ));
    }

    match &info.app_status {
        AppInstallStatus::Installed(version) => {
            return Ok(format!("检测到官方应用已安装，版本 {}。无需重新下载。", version));
        }
        AppInstallStatus::NotInstalled => {}
        AppInstallStatus::DetectionFailed(error) => {
            return Err(format!(
                "无法确认 Codex 是否已安装，因此没有开始下载。请先重新检测。\n{}",
                error
            ));
        }
    }

    let (package, metadata) = package_cache_paths()?;
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(600))
        .user_agent(concat!("CodexDesktopInstaller/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| format!("无法初始化下载连接：{}", e))?;

    let cache_is_current = package.exists()
        && cached_package_is_current(&client, &package, &metadata);

    if cache_is_current {
        validate_msix(&package, false)
            .map_err(|e| format!("本地缓存结构异常：{}。请重新下载。", e))?;
        let _ = tx.send(Message::UsingCachedPackage);
    } else {
        // Re-check immediately before a large download. If Codex was installed
        // after startup, stop here instead of downloading another copy.
        match detect_installed_status() {
            AppInstallStatus::Installed(version) => {
                return Ok(format!("检测到官方应用已安装，版本 {}。无需重新下载。", version));
            }
            AppInstallStatus::NotInstalled => {}
            AppInstallStatus::DetectionFailed(error) => {
                return Err(format!(
                    "下载前无法确认 Codex 是否已安装，因此没有开始下载。\n{}",
                    error
                ));
            }
        }

        let partial = package.with_extension("msix.part");
        let _ = fs::remove_file(&partial);

        let mut response = client
            .get(PACKAGE_URL)
            .send()
            .map_err(|e| format!("连接 OpenAI 官方下载源失败（persistent.oaistatic.com）：{}。请检查网络或代理设置。", e))?;

        if !response.status().is_success() {
            return Err(format!("OpenAI 官方下载源返回 HTTP {}。", response.status()));
        }

        let total = response.content_length();
        let etag = response
            .headers()
            .get("etag")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_string();
        let last_modified = response
            .headers()
            .get("last-modified")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_string();

        let mut file = File::create(&partial)
            .map_err(|e| format!("无法创建临时安装包：{}", e))?;
        let mut downloaded = 0_u64;
        let mut buffer = [0_u8; 64 * 1024];

        loop {
            let count = response
                .read(&mut buffer)
                .map_err(|e| format!("下载中断：{}。临时文件不会作为有效缓存使用。", e))?;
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

        let _ = tx.send(Message::VerifyingPackage);

        if let Some(expected) = total {
            if downloaded != expected {
                let _ = fs::remove_file(&partial);
                return Err(format!(
                    "下载大小不匹配：预期 {}，实际 {}。请重新尝试。",
                    format_bytes(expected),
                    format_bytes(downloaded)
                ));
            }
        }

        if let Err(error) = validate_msix(&partial, true) {
            let _ = fs::remove_file(&partial);
            return Err(format!("下载文件未通过 MSIX 完整性检查：{}。请重新下载。", error));
        }
        let sha256 = sha256_file(&partial)?;

        let backup = package.with_extension("msix.backup");
        let _ = fs::remove_file(&backup);
        let had_previous_cache = package.exists();
        if had_previous_cache {
            fs::rename(&package, &backup)
                .map_err(|e| format!("无法暂存旧安装包缓存：{}", e))?;
        }

        if let Err(error) = fs::rename(&partial, &package) {
            if had_previous_cache {
                let _ = fs::rename(&backup, &package);
            }
            return Err(format!("无法保存已验证的安装包缓存：{}", error));
        }
        if had_previous_cache {
            let _ = fs::remove_file(&backup);
        }

        let metadata_text = format!(
            "etag={}\nlast-modified={}\nsha256={}\n",
            etag, last_modified, sha256
        );
        fs::write(&metadata, metadata_text)
            .map_err(|e| format!("安装包已下载，但无法保存缓存校验信息：{}", e))?;
    }

    // Final fail-safe check: the app may have been installed while the
    // cache was checked or the package was downloading.
    match detect_installed_status() {
        AppInstallStatus::Installed(version) => {
            return Ok(format!("检测到官方应用已安装，版本 {}。无需重复安装。", version));
        }
        AppInstallStatus::NotInstalled => {}
        AppInstallStatus::DetectionFailed(error) => {
            return Err(format!(
                "安装前无法再次确认 Codex 是否已安装，因此没有执行安装。安装包已保留。\n{}",
                error
            ));
        }
    }

    let _ = tx.send(Message::Installing);
    let script = r#"
$ErrorActionPreference = 'Stop'
$path = Join-Path $env:LOCALAPPDATA 'CodexDesktopInstaller\ChatGPT-x64.msix'
try {
    Add-AppxPackage -Path $path -ErrorAction Stop
    [Console]::Out.Write('INSTALL_OK')
    exit 0
} catch {
    $hr = '0x{0:X8}' -f $_.Exception.HResult
    [Console]::Error.WriteLine('HRESULT=' + $hr)
    [Console]::Error.WriteLine($_.Exception.ToString())
    exit 1
}
"#;

    match powershell(script) {
        Ok(_) => {}
        Err(error) if is_admin_required_error(&error) => {
            let _ = tx.send(Message::RequestingAdmin);
            install_with_elevation(&package)?;
            let _ = tx.send(Message::Installing);
        }
        Err(error) => return Err(error),
    }

    let version = wait_for_installed_app()?;
    Ok(format!(
        "官方桌面应用已安装，版本 {}。安装包已保存在本地，下次可直接复用。",
        version
    ))
}


#[cfg(not(windows))]
fn install_official_app(_tx: &Sender<Message>) -> Result<String, String> {
    Err("此安装器仅支持 Windows。".into())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_installed_app_version() {
        match parse_app_status_output("INSTALLED|26.1209.5187.0\r\n").unwrap() {
            AppInstallStatus::Installed(version) => assert_eq!(version, "26.1209.5187.0"),
            _ => panic!("expected Installed"),
        }
    }

    #[test]
    fn parses_confirmed_not_installed() {
        assert!(matches!(
            parse_app_status_output("NOT_INSTALLED\n").unwrap(),
            AppInstallStatus::NotInstalled
        ));
    }

    #[test]
    fn rejects_empty_or_unknown_detection_output() {
        assert!(parse_app_status_output("").is_err());
        assert!(parse_app_status_output("PowerShell error").is_err());
        assert!(parse_app_status_output("INSTALLED|").is_err());
    }

    #[test]
    fn requests_elevation_only_for_packaged_service_privilege_error() {
        assert!(is_admin_required_error("HRESULT=0x80073D28"));
        assert!(is_admin_required_error("ERROR_PACKAGED_SERVICE_REQUIRES_ADMIN_PRIVILEGES"));
        assert!(!is_admin_required_error("HRESULT=0x80070005"));
        assert!(!is_admin_required_error("network timeout"));
    }
}

