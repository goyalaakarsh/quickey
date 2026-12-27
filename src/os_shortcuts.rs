pub struct OsShortcut {
    pub keys: &'static str,
    pub category: &'static str,
    pub description: &'static str,
}

pub const OS_CATEGORIES: &[&str] = &[
    "All",
    "System",
    "Windows & Snap",
    "Screenshots",
    "Editing",
    "Explorer",
    "Browser & Dev",
];

pub const WINDOWS_SHORTCUTS: &[OsShortcut] = &[
    // System
    OsShortcut { keys: "Win+I", category: "System", description: "Open Windows Settings" },
    OsShortcut { keys: "Win+X", category: "System", description: "Open Quick Link menu (Terminal, Device Manager, Disk)" },
    OsShortcut { keys: "Win+L", category: "System", description: "Lock PC or switch accounts" },
    OsShortcut { keys: "Win+D", category: "System", description: "Show or hide desktop" },
    OsShortcut { keys: "Win+E", category: "System", description: "Open File Explorer" },
    OsShortcut { keys: "Win+R", category: "System", description: "Open Run dialog" },
    OsShortcut { keys: "Win+S", category: "System", description: "Open Windows Search" },
    OsShortcut { keys: "Win+V", category: "System", description: "Open Clipboard history" },
    OsShortcut { keys: "Win+.", category: "System", description: "Open Emoji, GIF & symbol picker" },
    OsShortcut { keys: "Win+N", category: "System", description: "Open Notification Center & Calendar" },
    OsShortcut { keys: "Win+A", category: "System", description: "Open Quick Settings (Wi-Fi, Bluetooth, Volume)" },
    OsShortcut { keys: "Win+P", category: "System", description: "Choose display projection mode" },
    OsShortcut { keys: "Win+K", category: "System", description: "Open Cast / wireless displays" },
    OsShortcut { keys: "Win+Pause", category: "System", description: "Open System About settings" },
    OsShortcut { keys: "Ctrl+Shift+Esc", category: "System", description: "Open Task Manager directly" },
    OsShortcut { keys: "Win+Ctrl+Shift+B", category: "System", description: "Restart graphics driver (fixes frozen screen)" },
    OsShortcut { keys: "Win+1..9", category: "System", description: "Open or focus pinned taskbar app 1 to 9" },
    OsShortcut { keys: "Alt+F4", category: "System", description: "Close active window (or Shut Down on desktop)" },
    // Windows & Snap
    OsShortcut { keys: "Win+Left", category: "Windows & Snap", description: "Snap window to left half" },
    OsShortcut { keys: "Win+Right", category: "Windows & Snap", description: "Snap window to right half" },
    OsShortcut { keys: "Win+Up", category: "Windows & Snap", description: "Maximize active window" },
    OsShortcut { keys: "Win+Down", category: "Windows & Snap", description: "Restore or minimize active window" },
    OsShortcut { keys: "Win+Z", category: "Windows & Snap", description: "Open Windows 11 Snap Layouts picker" },
    OsShortcut { keys: "Win+Shift+Left", category: "Windows & Snap", description: "Move window to left monitor" },
    OsShortcut { keys: "Win+Shift+Right", category: "Windows & Snap", description: "Move window to right monitor" },
    OsShortcut { keys: "Win+Shift+Up", category: "Windows & Snap", description: "Stretch window vertically to full height" },
    OsShortcut { keys: "Win+Home", category: "Windows & Snap", description: "Minimize all except active window" },
    OsShortcut { keys: "Alt+Tab", category: "Windows & Snap", description: "Switch between open windows" },
    OsShortcut { keys: "Win+Tab", category: "Windows & Snap", description: "Open Task View & virtual desktops" },
    OsShortcut { keys: "Win+Ctrl+D", category: "Windows & Snap", description: "Create a new virtual desktop" },
    OsShortcut { keys: "Win+Ctrl+Left", category: "Windows & Snap", description: "Switch to previous virtual desktop" },
    OsShortcut { keys: "Win+Ctrl+Right", category: "Windows & Snap", description: "Switch to next virtual desktop" },
    OsShortcut { keys: "Win+Ctrl+F4", category: "Windows & Snap", description: "Close current virtual desktop" },
    OsShortcut { keys: "Win+M", category: "Windows & Snap", description: "Minimize all windows" },
    OsShortcut { keys: "Win+Shift+M", category: "Windows & Snap", description: "Restore minimized windows" },
    // Screenshots
    OsShortcut { keys: "Win+Shift+S", category: "Screenshots", description: "Snipping Tool region screenshot" },
    OsShortcut { keys: "Win+PrtSc", category: "Screenshots", description: "Save full-screen screenshot to Pictures" },
    OsShortcut { keys: "Alt+PrtSc", category: "Screenshots", description: "Copy active window screenshot to clipboard" },
    OsShortcut { keys: "Win+G", category: "Screenshots", description: "Open Xbox Game Bar overlay" },
    OsShortcut { keys: "Win+Alt+R", category: "Screenshots", description: "Start or stop screen recording" },
    OsShortcut { keys: "Win+Alt+G", category: "Screenshots", description: "Record last 30 seconds clip" },
    // Editing
    OsShortcut { keys: "Ctrl+C", category: "Editing", description: "Copy selection" },
    OsShortcut { keys: "Ctrl+X", category: "Editing", description: "Cut selection" },
    OsShortcut { keys: "Ctrl+V", category: "Editing", description: "Paste from clipboard" },
    OsShortcut { keys: "Ctrl+Shift+V", category: "Editing", description: "Paste as plain text" },
    OsShortcut { keys: "Ctrl+Z", category: "Editing", description: "Undo last action" },
    OsShortcut { keys: "Ctrl+Y", category: "Editing", description: "Redo last undone action" },
    OsShortcut { keys: "Ctrl+A", category: "Editing", description: "Select all" },
    OsShortcut { keys: "Ctrl+Backspace", category: "Editing", description: "Delete previous word" },
    OsShortcut { keys: "Ctrl+Delete", category: "Editing", description: "Delete next word" },
    OsShortcut { keys: "Ctrl+Left", category: "Editing", description: "Jump cursor one word left" },
    OsShortcut { keys: "Ctrl+Right", category: "Editing", description: "Jump cursor one word right" },
    OsShortcut { keys: "Ctrl+Home", category: "Editing", description: "Jump to start of document" },
    OsShortcut { keys: "Ctrl+End", category: "Editing", description: "Jump to end of document" },
    OsShortcut { keys: "F2", category: "Editing", description: "Rename selected file or symbol" },
    // Explorer
    OsShortcut { keys: "Ctrl+Shift+N", category: "Explorer", description: "Create new folder" },
    OsShortcut { keys: "Alt+Up", category: "Explorer", description: "Go up one folder level" },
    OsShortcut { keys: "Alt+Left", category: "Explorer", description: "Navigate back" },
    OsShortcut { keys: "Alt+Right", category: "Explorer", description: "Navigate forward" },
    OsShortcut { keys: "Alt+Enter", category: "Explorer", description: "Open Properties for selected item" },
    OsShortcut { keys: "Ctrl+L", category: "Explorer", description: "Focus Explorer address bar" },
    OsShortcut { keys: "Shift+Delete", category: "Explorer", description: "Permanently delete (skip Recycle Bin)" },
    OsShortcut { keys: "Ctrl+Shift+E", category: "Explorer", description: "Expand folder tree to current folder" },
    OsShortcut { keys: "F5", category: "Explorer", description: "Refresh current folder" },
    OsShortcut { keys: "Ctrl+W", category: "Explorer", description: "Close active Explorer tab" },
    OsShortcut { keys: "Ctrl+T", category: "Explorer", description: "Open new Explorer tab" },
    // Browser & Dev
    OsShortcut { keys: "Ctrl+T", category: "Browser & Dev", description: "Open new browser tab" },
    OsShortcut { keys: "Ctrl+W", category: "Browser & Dev", description: "Close current tab" },
    OsShortcut { keys: "Ctrl+Shift+T", category: "Browser & Dev", description: "Reopen last closed tab" },
    OsShortcut { keys: "Ctrl+Tab", category: "Browser & Dev", description: "Switch to next tab" },
    OsShortcut { keys: "Ctrl+Shift+Tab", category: "Browser & Dev", description: "Switch to previous tab" },
    OsShortcut { keys: "Ctrl+L", category: "Browser & Dev", description: "Focus URL address bar" },
    OsShortcut { keys: "Ctrl+Shift+I", category: "Browser & Dev", description: "Open Developer Tools" },
    OsShortcut { keys: "Ctrl+F5", category: "Browser & Dev", description: "Hard reload page (bypass cache)" },
    OsShortcut { keys: "Ctrl+Shift+N", category: "Browser & Dev", description: "Open Incognito / Private window" },
    OsShortcut { keys: "F11", category: "Browser & Dev", description: "Toggle fullscreen mode" },
];

pub fn find_os_conflict(label: &str) -> Option<&'static OsShortcut> {
    let target = label.trim().to_lowercase();
    WINDOWS_SHORTCUTS
        .iter()
        .find(|s| s.keys.to_lowercase() == target)
}
