# Quickey

Fast, zero-idle-CPU global hotkey and Windows shortcut manager built in Rust with native Win32 `RegisterHotKey`, `egui`, and `glow`.

## Highlights

- **Zero-latency OS kernel hotkeys**: Uses Win32 `RegisterHotKey` on a dedicated `GetMessageW` thread (`0%` idle CPU, deterministic sub-millisecond trigger latency, never silently dropped like hung hooks).
- **Focus-or-Launch apps**: Brings an already-running app straight to front via `EnumWindows` + `SetForegroundWindow`, or launches it via `ShellExecuteW` with zero `cmd.exe` overhead.
- **6 action types**: Launch/Focus App, Open Website/URL, Open Folder/File, Run PowerShell Command (silent `CREATE_NO_WINDOW` or visible), Paste Text Snippet (clipboard + `SendInput`), and System Actions (Lock PC, Mute, Volume, Media controls, Task Manager, Settings, Empty Recycle Bin, Show Desktop).
- **Built-in Windows OS shortcuts reference**: Searchable database of 76 Windows 10/11 shortcuts across 6 categories with live overlap detection against your custom Quickey hotkeys.
- **Interactive shortcut recorder**: Press any key combination directly in the editor modal with instant conflict checking.
- **Native system tray & Windows startup**: Toggle Launch at Windows startup (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), pause/resume all hotkeys, reload, and persist window geometry, maximize state, and zoom (`Ctrl +/-/0/Wheel`).
- **Offline typography**: Bundled `Instrument Sans` and `Geist Mono` fonts with a minimal emerald dark theme.

## Build from Source

```powershell
cargo test
cargo build --release
```

The release binary is output to `target/release/quickey.exe`.
