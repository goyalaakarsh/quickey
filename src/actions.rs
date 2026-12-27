use crate::config::{ActionKind, SystemActionKind};
use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn silent_cmd(prog: &str) -> Command {
    let mut c = Command::new(prog);
    #[cfg(windows)]
    c.creation_flags(CREATE_NO_WINDOW);
    c
}

pub fn execute_action(action: ActionKind) {
    // Ultra-fast synchronous path (<5 µs, zero thread spawn!) for instant system/media keys
    if let ActionKind::SystemAction { ref kind } = action {
        if !matches!(
            kind,
            SystemActionKind::TaskManager
                | SystemActionKind::WindowsSettings
                | SystemActionKind::EmptyRecycleBin
        ) {
            run_system_action(kind.clone());
            return;
        }
    }

    std::thread::spawn(move || match action {
        ActionKind::LaunchApp {
            path,
            args,
            focus_existing,
        } => {
            if focus_existing && try_focus_by_exe(&path) {
                return;
            }
            shell_open(&path, if args.is_empty() { None } else { Some(&args) });
        }
        ActionKind::OpenUrl { url } => {
            let target = if url.starts_with("http://") || url.starts_with("https://") {
                url
            } else {
                format!("https://{url}")
            };
            shell_open(&target, None);
        }
        ActionKind::OpenFolder { path } => {
            shell_open(&path, None);
        }
        ActionKind::RunCommand { command, hidden } => {
            if hidden {
                let _ = silent_cmd("powershell")
                    .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &command])
                    .spawn();
            } else {
                let _ = Command::new("powershell")
                    .args(["-NoProfile", "-NoExit", "-Command", &command])
                    .spawn();
            }
        }
        ActionKind::PasteSnippet { text } => {
            paste_text(&text);
        }
        ActionKind::SystemAction { kind } => {
            run_system_action(kind);
        }
    });
}

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn shell_open(target: &str, args: Option<&str>) {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let verb = to_wide("open");
    let file = to_wide(target);
    let params = args.map(to_wide);
    unsafe {
        let _ = ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            params
                .as_ref()
                .map(|p| PCWSTR(p.as_ptr()))
                .unwrap_or(PCWSTR::null()),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(not(windows))]
fn shell_open(_target: &str, _args: Option<&str>) {}

#[cfg(windows)]
fn try_focus_by_exe(exe_path: &str) -> bool {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetForegroundWindow,
        ShowWindow, SW_RESTORE,
    };
    use windows::core::BOOL;

    let needle = Path::new(exe_path)
        .file_name()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if needle.is_empty() {
        return false;
    }

    struct Ctx {
        needle: String,
        found: Option<HWND>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            if !IsWindowVisible(hwnd).as_bool() {
                return BOOL(1);
            }
            let ctx = &mut *(lparam.0 as *mut Ctx);
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == 0 {
                return BOOL(1);
            }
            if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                let mut buf = [0u16; 512];
                let mut len = buf.len() as u32;
                let ok = QueryFullProcessImageNameW(
                    handle,
                    PROCESS_NAME_FORMAT(0),
                    PWSTR(buf.as_mut_ptr()),
                    &mut len,
                )
                .is_ok();
                let _ = CloseHandle(handle);
                if ok && len > 0 {
                    let full = String::from_utf16_lossy(&buf[..len as usize]);
                    let fname = Path::new(&full)
                        .file_name()
                        .map(|s| s.to_string_lossy().to_lowercase())
                        .unwrap_or_default();
                    if fname == ctx.needle {
                        ctx.found = Some(hwnd);
                        return BOOL(0);
                    }
                }
            }
            BOOL(1)
        }
    }

    let mut ctx = Ctx {
        needle,
        found: None,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut ctx as *mut Ctx as isize));
        if let Some(hwnd) = ctx.found {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            let _ = SetForegroundWindow(hwnd);
            return true;
        }
    }
    false
}

#[cfg(not(windows))]
fn try_focus_by_exe(_exe_path: &str) -> bool {
    false
}

#[cfg(windows)]
fn send_vk(vk: u16) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY,
    };
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    ..Default::default()
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    dwFlags: KEYEVENTF_KEYUP,
                    ..Default::default()
                },
            },
        },
    ];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(windows)]
fn send_combo(modifier: u16, vk: u16) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY,
    };
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(modifier),
                    ..Default::default()
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    ..Default::default()
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    dwFlags: KEYEVENTF_KEYUP,
                    ..Default::default()
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(modifier),
                    dwFlags: KEYEVENTF_KEYUP,
                    ..Default::default()
                },
            },
        },
    ];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(windows)]
fn paste_text(text: &str) {
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

    let wide = to_wide(text);
    let byte_len = wide.len() * 2;
    unsafe {
        if OpenClipboard(None).is_ok() {
            let _ = EmptyClipboard();
            if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, byte_len) {
                let ptr = GlobalLock(hmem) as *mut u16;
                if !ptr.is_null() {
                    std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
                    let _ = GlobalUnlock(hmem);
                    let _ = SetClipboardData(13 /* CF_UNICODETEXT */, Some(HANDLE(hmem.0)));
                }
            }
            let _ = CloseClipboard();
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(40));
    send_combo(0x11 /* VK_CONTROL */, 0x56 /* V */);
}

#[cfg(not(windows))]
fn paste_text(_text: &str) {}

#[cfg(windows)]
fn run_system_action(kind: SystemActionKind) {
    use windows::Win32::System::Shutdown::LockWorkStation;
    use windows::Win32::UI::Shell::{SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI};

    unsafe {
        match kind {
            SystemActionKind::LockScreen => {
                let _ = LockWorkStation();
            }
            SystemActionKind::MuteToggle => send_vk(0xAD),
            SystemActionKind::VolumeDown => send_vk(0xAE),
            SystemActionKind::VolumeUp => send_vk(0xAF),
            SystemActionKind::MediaNext => send_vk(0xB0),
            SystemActionKind::MediaPrev => send_vk(0xB1),
            SystemActionKind::MediaPlayPause => send_vk(0xB3),
            SystemActionKind::TaskManager => shell_open("taskmgr.exe", None),
            SystemActionKind::WindowsSettings => shell_open("ms-settings:", None),
            SystemActionKind::EmptyRecycleBin => {
                let _ = SHEmptyRecycleBinW(None, None, SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI);
            }
            SystemActionKind::OpenEmojiPicker => send_combo(0x5B /* VK_LWIN */, 0xBE /* . */),
            SystemActionKind::ShowDesktop => send_combo(0x5B /* VK_LWIN */, 0x44 /* D */),
            SystemActionKind::CloseWindow => {
                use windows::Win32::Foundation::{LPARAM, WPARAM};
                use windows::Win32::UI::WindowsAndMessaging::{
                    GetClassNameW, GetForegroundWindow, GetShellWindow, PostMessageW, WM_CLOSE,
                };
                let hwnd = GetForegroundWindow();
                if !hwnd.is_invalid() && hwnd != GetShellWindow() {
                    let mut cls = [0u16; 64];
                    let len = GetClassNameW(hwnd, &mut cls);
                    let name = if len > 0 {
                        String::from_utf16_lossy(&cls[..len as usize])
                    } else {
                        String::new()
                    };
                    if name != "Shell_TrayWnd" && name != "Progman" && name != "WorkerW" {
                        let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                }
            }
        }
    }
}

#[cfg(not(windows))]
fn run_system_action(_kind: SystemActionKind) {}

#[cfg(windows)]
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_SET_VALUE, REG_SZ,
    };

    let subkey = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let value_name = to_wide("Quickey");
    let mut hkey = HKEY::default();
    unsafe {
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        );
        if status.is_err() {
            return Err("Could not open Windows Run registry key".into());
        }
        let result = if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .into_owned();
            let quoted = format!("\"{exe}\"");
            let data = to_wide(&quoted);
            let bytes = std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2);
            RegSetValueExW(hkey, PCWSTR(value_name.as_ptr()), Some(0), REG_SZ, Some(bytes))
                .ok()
                .map_err(|e| e.to_string())
        } else {
            let _ = RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr()));
            Ok(())
        };
        let _ = RegCloseKey(hkey);
        result
    }
}

#[cfg(not(windows))]
pub fn set_autostart(_enabled: bool) -> Result<(), String> {
    Ok(())
}
