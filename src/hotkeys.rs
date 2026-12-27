use crate::actions::execute_action;
use crate::config::{ActionKind, HotkeyEntry};
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Debug, Clone)]
pub enum HotkeyCommand {
    Sync(Vec<HotkeyEntry>, bool /* paused */),
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum HotkeyEvent {
    Triggered(u32),
    Statuses(HashMap<u32, Result<(), String>>),
}

pub struct HotkeyEngine {
    tx: Sender<HotkeyCommand>,
    pub rx: Receiver<HotkeyEvent>,
    thread_id: u32,
}

impl HotkeyEngine {
    pub fn start(initial: Vec<HotkeyEntry>, paused: bool) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<HotkeyCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<HotkeyEvent>();
        let (tid_tx, tid_rx) = mpsc::channel::<u32>();

        thread::spawn(move || {
            #[cfg(windows)]
            run_win32_loop(cmd_rx, evt_tx, tid_tx, initial, paused);
            #[cfg(not(windows))]
            {
                let _ = tid_tx.send(0);
                let _ = cmd_rx;
                let _ = evt_tx;
                let _ = initial;
                let _ = paused;
            }
        });

        let thread_id = tid_rx.recv().unwrap_or(0);
        Self {
            tx: cmd_tx,
            rx: evt_rx,
            thread_id,
        }
    }

    pub fn sync(&self, entries: Vec<HotkeyEntry>, paused: bool) {
        let _ = self.tx.send(HotkeyCommand::Sync(entries, paused));
        self.wake();
    }

    fn wake(&self) {
        #[cfg(windows)]
        if self.thread_id != 0 {
            unsafe {
                use windows::Win32::Foundation::{LPARAM, WPARAM};
                use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP};
                let _ = PostThreadMessageW(self.thread_id, WM_APP + 1, WPARAM(0), LPARAM(0));
            }
        }
    }
}

impl Drop for HotkeyEngine {
    fn drop(&mut self) {
        let _ = self.tx.send(HotkeyCommand::Shutdown);
        self.wake();
    }
}

#[cfg(windows)]
fn run_win32_loop(
    cmd_rx: Receiver<HotkeyCommand>,
    evt_tx: Sender<HotkeyEvent>,
    tid_tx: Sender<u32>,
    initial: Vec<HotkeyEntry>,
    paused: bool,
) {
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_NOREPEAT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetMessageW, PeekMessageW, MSG, PM_NOREMOVE, WM_APP, WM_HOTKEY,
    };

    unsafe {
        // Ensure the thread message queue exists BEFORE sending thread_id back.
        let mut init_msg = MSG::default();
        let _ = PeekMessageW(&mut init_msg, None, 0, 0, PM_NOREMOVE);
        let tid = GetCurrentThreadId();
        let _ = tid_tx.send(tid);

        let mut registered_ids: Vec<u32> = Vec::new();
        let mut actions_map: HashMap<u32, ActionKind> = HashMap::new();

        let apply = |reg_ids: &mut Vec<u32>,
                     acts: &mut HashMap<u32, ActionKind>,
                     entries: &[HotkeyEntry],
                     is_paused: bool| {
            for id in reg_ids.drain(..) {
                let _ = UnregisterHotKey(None, id as i32);
            }
            acts.clear();
            let mut statuses: HashMap<u32, Result<(), String>> = HashMap::new();
            for entry in entries {
                if is_paused || !entry.enabled {
                    continue;
                }
                let mods = HOT_KEY_MODIFIERS(entry.modifiers) | MOD_NOREPEAT;
                match RegisterHotKey(None, entry.id as i32, mods, entry.vk) {
                    Ok(()) => {
                        reg_ids.push(entry.id);
                        acts.insert(entry.id, entry.action.clone());
                        statuses.insert(entry.id, Ok(()));
                    }
                    Err(e) => {
                        statuses.insert(
                            entry.id,
                            Err(format!("In use by OS/app ({})", e.message())),
                        );
                    }
                }
            }
            let _ = evt_tx.send(HotkeyEvent::Statuses(statuses));
        };

        apply(&mut registered_ids, &mut actions_map, &initial, paused);

        let mut msg = MSG::default();
        loop {
            let ret = GetMessageW(&mut msg, None, 0, 0);
            if ret.0 <= 0 {
                break;
            }
            if msg.message == WM_HOTKEY {
                let id = msg.wParam.0 as u32;
                // DIRECT SUB-MILLISECOND DISPATCH: never waits for the egui UI frame loop!
                if let Some(action) = actions_map.get(&id) {
                    execute_action(action.clone());
                }
                let _ = evt_tx.send(HotkeyEvent::Triggered(id));
            } else if msg.message == WM_APP + 1 {
                while let Ok(cmd) = cmd_rx.try_recv() {
                    match cmd {
                        HotkeyCommand::Sync(entries, is_paused) => {
                            apply(&mut registered_ids, &mut actions_map, &entries, is_paused);
                        }
                        HotkeyCommand::Shutdown => {
                            for id in registered_ids.drain(..) {
                                let _ = UnregisterHotKey(None, id as i32);
                            }
                            return;
                        }
                    }
                }
            }
        }

        for id in registered_ids.drain(..) {
            let _ = UnregisterHotKey(None, id as i32);
        }
    }
}
