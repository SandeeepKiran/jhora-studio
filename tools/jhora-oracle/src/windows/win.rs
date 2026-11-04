//! Small, safe wrappers around the Windows calls that drive JHora.
//! Each function works on the desktop and the window station of the calling thread.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;

use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, GetClipboardData, GetClipboardSequenceNumber, OpenClipboard,
};
use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GetClassNameW, GetDlgCtrlID, GetWindowTextW, GetWindowThreadProcessId,
    IsWindow, PostMessageW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_COMMAND, WM_GETTEXT,
};
use windows_sys::core::BOOL;

const CF_UNICODETEXT: u32 = 13;

/// A window handle. It is only a number: the window can close at any time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window(pub HWND);

impl Window {
    pub fn class_name(self) -> String {
        let mut buffer = [0u16; 256];
        // SAFETY: the buffer is valid for its length.
        let length = unsafe { GetClassNameW(self.0, buffer.as_mut_ptr(), buffer.len() as i32) };
        String::from_utf16_lossy(&buffer[..length.max(0) as usize])
    }

    /// The caption of a top-level window.
    pub fn caption(self) -> String {
        let mut buffer = [0u16; 512];
        // SAFETY: the buffer is valid for its length.
        let length = unsafe { GetWindowTextW(self.0, buffer.as_mut_ptr(), buffer.len() as i32) };
        String::from_utf16_lossy(&buffer[..length.max(0) as usize])
    }

    /// The text of a control. `WM_GETTEXT` works across processes; `GetWindowText` does not.
    pub fn control_text(self) -> String {
        let mut buffer = vec![0u16; 4096];
        let mut copied: usize = 0;
        // SAFETY: the buffer is valid for its length, and the system copies the text across processes.
        let ok = unsafe {
            SendMessageTimeoutW(
                self.0,
                WM_GETTEXT,
                buffer.len(),
                buffer.as_mut_ptr() as LPARAM,
                SMTO_ABORTIFHUNG,
                2000,
                &mut copied,
            )
        };
        if ok == 0 {
            return String::new();
        }
        String::from_utf16_lossy(&buffer[..copied.min(buffer.len())])
    }

    pub fn process_id(self) -> u32 {
        let mut pid = 0u32;
        // SAFETY: the out pointer is valid.
        unsafe { GetWindowThreadProcessId(self.0, &mut pid) };
        pid
    }

    pub fn control_id(self) -> i32 {
        // SAFETY: a closed window gives 0.
        unsafe { GetDlgCtrlID(self.0) }
    }

    pub fn exists(self) -> bool {
        // SAFETY: any handle value is allowed.
        unsafe { IsWindow(self.0) != 0 }
    }

    /// Sends a menu command or a button command. Returns at once.
    pub fn post_command(self, id: u32) -> bool {
        // SAFETY: any handle value is allowed.
        unsafe { PostMessageW(self.0, WM_COMMAND, id as usize, 0) != 0 }
    }

    pub fn post(self, message: u32) -> bool {
        // SAFETY: any handle value is allowed.
        unsafe { PostMessageW(self.0, message, 0, 0) != 0 }
    }

    pub fn children(self) -> Vec<Window> {
        let mut found: Vec<Window> = Vec::new();
        // SAFETY: the callback receives a pointer to `found`, which lives until the call returns.
        unsafe { EnumChildWindows(self.0, Some(collect), &mut found as *mut Vec<Window> as LPARAM) };
        found
    }

    /// The text of all controls, joined with " | ". For log lines and error messages.
    pub fn all_text(self) -> String {
        self.children()
            .into_iter()
            .map(Window::control_text)
            .filter(|t| !t.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` is the pointer to the Vec that the caller gave.
    let found = unsafe { &mut *(lparam as *mut Vec<Window>) };
    found.push(Window(hwnd));
    1
}

/// All top-level windows of one process on the desktop of this thread.
/// Do not filter on "visible": on a private desktop no JHora window is visible.
pub fn top_windows_of(pid: u32) -> Vec<Window> {
    let mut found: Vec<Window> = Vec::new();
    // SAFETY: the callback receives a pointer to `found`, which lives until the call returns.
    unsafe { EnumWindows(Some(collect), &mut found as *mut Vec<Window> as LPARAM) };
    found.retain(|w| w.process_id() == pid);
    found
}

/// The dialog windows (class `#32770`) of one process.
pub fn dialogs_of(pid: u32) -> Vec<Window> {
    top_windows_of(pid).into_iter().filter(|w| w.class_name() == "#32770").collect()
}

/// The clipboard sequence number of the window station of this process.
pub fn clipboard_sequence() -> u32 {
    // SAFETY: no arguments.
    unsafe { GetClipboardSequenceNumber() }
}

/// Reads the text on the clipboard of this window station. `None` if the clipboard is busy or has no text.
pub fn read_clipboard_text() -> Option<String> {
    // SAFETY: the clipboard is opened and closed in this function; the memory is locked while it is read.
    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return None;
        }
        let text = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT);
            if handle.is_null() {
                return None;
            }
            let data = GlobalLock(handle) as *const u16;
            if data.is_null() {
                return None;
            }
            let mut length = 0usize;
            while *data.add(length) != 0 {
                length += 1;
            }
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(data, length));
            GlobalUnlock(handle);
            Some(text)
        })();
        CloseClipboard();
        text
    }
}

/// A NUL-terminated UTF-16 copy of a string, for Windows calls.
pub fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain(std::iter::once(0)).collect()
}
