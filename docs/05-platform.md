# 05 · 平台相关实现（facet-platform）

所有平台差异都在 `facet-platform` 的 trait 后面。其它 crate 只用 trait。未实现的平台返回 `PlatformError::Unsupported`，**不得 panic**，这样 Windows 先行时 macOS/Linux 也能编译通过（CI 三平台都要编译）。

```rust
pub trait Platform: Send + Sync {
    fn register_as_browser(&self, launcher: &Path) -> Result<()>;
    fn unregister_as_browser(&self) -> Result<()>;
    fn default_browser_status(&self) -> Result<DefaultBrowserStatus>; // IsFacet | Other(String) | Unknown
    fn open_default_browser_settings(&self) -> Result<()>;
    fn browser_processes(&self, exe_names: &[&str]) -> Result<Vec<ProcInfo>>; // pid, exe, cmdline
    fn request_close(&self, pid: u32) -> Result<()>;
    fn network_fingerprint(&self) -> Result<u64>;
    fn tun_interfaces(&self) -> Result<Vec<String>>;
    fn chrome_proxy_policy(&self, browser: BrowserKind) -> Result<Option<String>>;
    fn create_shortcut(&self, spec: &ShortcutSpec) -> Result<PathBuf>;
    fn set_autostart(&self, on: bool) -> Result<()>;
    fn system_timezone(&self) -> Result<String>; // IANA 名
}
// 密码：直接用 keyring crate，跨平台，不进 trait。
```

## Windows（P0）

### 注册为浏览器（免管理员，全部写 HKCU）
```
HKCU\Software\Clients\StartMenuInternet\Facet
    (默认) = "Facet"
    \Capabilities
        ApplicationName = "Facet"
        ApplicationDescription = "按身份打开链接"
        ApplicationIcon = "<facet.exe>,0"
        \URLAssociations   http = "FacetURL"   https = "FacetURL"
        \FileAssociations  .htm = "FacetHTML"  .html = "FacetHTML"   (P2)
        \StartMenu         StartMenuInternet = "Facet"
    \DefaultIcon  (默认) = "<facet.exe>,0"
    \shell\open\command  (默认) = "\"<facet.exe>\""
HKCU\Software\RegisteredApplications
    Facet = "Software\Clients\StartMenuInternet\Facet\Capabilities"
HKCU\Software\Classes\FacetURL
    (默认) = "Facet URL"   URL Protocol = ""
    \DefaultIcon (默认) = "<facet.exe>,0"
    \shell\open\command (默认) = "\"<facet-open.exe>\" \"%1\""
```
写完调用 `SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, null, null)`。

- **设为默认**：Windows 有 UserChoice 哈希保护，**程序不得写 UserChoice**。调用 `ms-settings:defaultapps?registeredAppUser=Facet` 打开设置页（Win11 直接跳到 Facet 页面，Win10 打开默认应用页），由用户点击。
- **检测默认**：读 `HKCU\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice\ProgId`，等于 `FacetURL` 即是。
- **卸载**时删除以上键。

### facet-open 在 Windows 上
- 子系统 `windows`（无控制台窗口）。
- 采集：`GetKeyState(VK_SHIFT/VK_MENU)`、`GetForegroundWindow` → `GetWindowThreadProcessId` → `QueryFullProcessImageNameW` 取 exe 文件名、`GetCursorPos`。
- 发送前调用 `AllowSetForegroundWindow(ASFW_ANY)`，否则常驻进程弹出的选择器拿不到焦点。
- 常驻进程未运行：启动 `facet.exe --background` 后重试连接，每 100ms 一次，最多 3s；仍失败 → `MessageBoxW` 提示并把 URL 复制到剪贴板。

### 其它
- 进程命令行：`sysinfo` 在 Windows 上可读命令行；读不到（权限）→ 状态视为 `unknown`，不视为 ok。
- 关闭窗口：`EnumWindows` 找 pid 所属可见顶层窗口，`PostMessageW(WM_CLOSE)`。
- TUN：`GetAdaptersAddresses`，描述或名称包含 `Wintun`、`Meta`、`Mihomo`、`Clash`、`sing-box`、`TAP-Windows` 的已连接网卡。
- 企业策略：`HKLM` 和 `HKCU` 下 `SOFTWARE\Policies\Google\Chrome`（Edge：`SOFTWARE\Policies\Microsoft\Edge`）的 `ProxyMode`、`ProxyServer`、`ProxySettings`、`ProxyPacUrl`。
- 快捷方式：用 `windows` crate 的 `IShellLinkW` + `IPersistFile`。
- 自启动：`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Facet = "<facet.exe>" --background`。
- 时区：`GetDynamicTimeZoneInformation` 转 IANA（用 `windows` 的 `Windows.Globalization.Calendar().GetTimeZone()` 或 `iana-time-zone` crate）。
- 安装：Tauri NSIS，`installMode = "currentUser"`。**只在 GitHub Actions 的 windows-latest 上构建**，不在 Linux 用 wine。

## macOS（P1）

- Info.plist：`CFBundleURLTypes` 声明 `http`、`https`（Tauri `bundle.macOS` 配置 + 自定义 plist 片段放在 `packaging/macos/`）。
- 接收 URL：Tauri 2 `RunEvent::Opened { urls }`。不需要 facet-open。
- 来源软件：需要拦截 `kAEGetURL` Apple Event 读 `keySenderPIDAttr` → `NSRunningApplication` 取 bundle id。Tauri 不直接暴露，需用 `objc2` 在启动早期注册 `NSAppleEventManager` handler（P1 任务单独做，失败则来源为空，不影响功能）。
- 修饰键：`NSEvent.modifierFlags`（类方法，读当前状态）。
- 设为默认：`NSWorkspace.setDefaultApplication(at:toOpenURLsWithScheme:completionHandler:)`（macOS 12+），系统会弹确认框；对 http 和 https 各调一次。
- 检测默认：`NSWorkspace.urlForApplication(toOpen: URL("https://"))`。
- 关闭实例：先发 `SIGTERM`；P2 改 Apple Event quit。
- TUN：`getifaddrs` 中 `utun*` 很常见（系统也用），只在 Clash/mihomo 进程存在且出现新的 `utun` 时提示 → 精度有限，体检级别只给 info。
- 企业策略：`/Library/Managed Preferences/com.google.Chrome.plist`、`.../<user>/com.google.Chrome.plist`。
- 自启动：`SMAppService.mainApp.register()`（macOS 13+）。
- 发布：需要 Apple Developer 账号签名 + 公证（每年 99 美元），否则用户要右键打开。

## Linux（P1）

- `.desktop`：`~/.local/share/applications/facet.desktop`
  ```
  [Desktop Entry]
  Type=Application
  Name=Facet
  Exec=/path/to/facet-open %u
  MimeType=x-scheme-handler/http;x-scheme-handler/https;text/html;
  Icon=facet
  NoDisplay=false
  Categories=Network;WebBrowser;
  ```
  然后 `update-desktop-database ~/.local/share/applications`（存在则调用）。
- 设为默认：`xdg-settings set default-web-browser facet.desktop`；检测：`xdg-settings get default-web-browser`。
- 来源软件：拿不到，留空。
- 光标位置：X11 用 `XQueryPointer`；Wayland 拿不到 → 居中。
- 修饰键：X11 `XQueryKeymap`；Wayland 拿不到 → Shift 功能不可用（设置页说明）。
- 网络变化：`if-addrs` 轮询（同通用实现）。
- 企业策略：`/etc/opt/chrome/policies/managed/*.json`、`/etc/chromium/policies/managed/*.json`。
- 自启动：`~/.config/autostart/facet.desktop`。
- 包：AppImage + deb。
