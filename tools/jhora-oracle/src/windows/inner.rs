//! The inner process. It runs on the private desktop, next to JHora.

use std::fs;
use std::path::Path;
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::{Duration, Instant};

use windows_sys::Win32::UI::WindowsAndMessaging::WM_CLOSE;

use super::win::{self, Window};
use super::{BatchRequest, BatchResult, CHARTS_DIR, ChartResult, OUT_DIR, REQUEST_FILE, RESULT_FILE, recent_files};

const COPY_BASIC: u32 = 32982;
const COPY_COMPLETE: u32 = 32983;

const LOAD_TIMEOUT: Duration = Duration::from_secs(30);
const DIALOG_TIMEOUT: Duration = Duration::from_secs(60);
const CLIPBOARD_TIMEOUT: Duration = Duration::from_secs(20);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(20);

/// Runs the batch in `work`. Returns the exit code.
pub fn run(work: &Path) -> i32 {
    let mut result = BatchResult::default();
    let outcome = run_batch(work, &mut result);
    if let Err(reason) = outcome {
        result.error = Some(reason);
    }
    let code = if result.error.is_some() { 1 } else { 0 };
    if write_result(work, &result).is_ok() { code } else { 2 }
}

fn write_result(work: &Path, result: &BatchResult) -> Result<(), String> {
    let bytes = serde_json::to_vec(result).map_err(|e| e.to_string())?;
    fs::write(work.join(RESULT_FILE), bytes).map_err(|e| e.to_string())
}

fn run_batch(work: &Path, result: &mut BatchResult) -> Result<(), String> {
    let request: BatchRequest = fs::read(work.join(REQUEST_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .ok_or("The hidden process could not read its request.")?;
    let saved_list = recent_files::snapshot().map_err(|e| format!("JHora's recent-file list could not be read: {e}"))?;

    for id in &request.ids {
        let started = Instant::now();
        let error = export_one(&request.jhora_exe, work, id).err();
        result.charts.push(ChartResult { id: id.clone(), error, ms: elapsed_ms(started) });
        write_result(work, result)?;
    }

    // JHora writes the list when it closes, and every JHora is closed now.
    recent_files::restore(&saved_list).map_err(|e| format!("JHora's recent-file list could not be put back: {e}"))
}

fn export_one(jhora_exe: &Path, work: &Path, id: &str) -> Result<(), String> {
    let file_name = format!("{id}.jhd");
    let jhora_dir = jhora_exe.parent().ok_or("The JHora path has no folder.")?;
    let child = Command::new(jhora_exe)
        .arg(work.join(CHARTS_DIR).join(&file_name))
        .current_dir(jhora_dir)
        .spawn()
        .map_err(|e| format!("JHora could not start: {e}"))?;
    let mut jhora = Jhora { child, main: None };

    let outcome = (|| {
        let main = jhora.wait_for_chart(&file_name)?;
        jhora.main = Some(main);
        // A dialog that is open after the load (for example an update prompt) is unknown. Never click it.
        sleep(Duration::from_millis(300));
        if let Some(dialog) = win::dialogs_of(jhora.pid()).first() {
            return Err(unknown_dialog(*dialog));
        }
        let basic = jhora.copy(main, COPY_BASIC)?;
        let complete = jhora.copy(main, COPY_COMPLETE)?;
        let out = work.join(OUT_DIR);
        fs::write(out.join(format!("{id}.basic.txt")), basic).map_err(|e| e.to_string())?;
        fs::write(out.join(format!("{id}.complete.txt")), complete).map_err(|e| e.to_string())?;
        Ok(())
    })();

    jhora.close(outcome.is_err());
    outcome
}

/// One JHora process that this inner process started.
struct Jhora {
    child: Child,
    main: Option<Window>,
}

impl Jhora {
    fn pid(&self) -> u32 {
        self.child.id()
    }

    fn check_running(&mut self) -> Result<(), String> {
        match self.child.try_wait() {
            Ok(None) => Ok(()),
            _ => Err("JHora stopped unexpectedly.".into()),
        }
    }

    /// Waits until the caption shows the chart file name. Before that, the chart is not loaded.
    /// A dialog during the load (for example an error message about the chart) stops the wait.
    fn wait_for_chart(&mut self, file_name: &str) -> Result<Window, String> {
        let deadline = Instant::now() + LOAD_TIMEOUT;
        while Instant::now() < deadline {
            self.check_running()?;
            let windows = win::top_windows_of(self.pid());
            if let Some(main) = windows.iter().find(|w| w.class_name().starts_with("Afx:") && w.caption().ends_with(file_name)) {
                return Ok(*main);
            }
            if let Some(dialog) = windows.iter().find(|w| w.class_name() == "#32770") {
                // Give the dialog time to build its controls, so the error text is complete.
                sleep(Duration::from_millis(500));
                return Err(unknown_dialog(*dialog));
            }
            sleep(POLL);
        }
        Err(format!("JHora did not load the chart in {} seconds.", LOAD_TIMEOUT.as_secs()))
    }

    /// Sends a copy command, closes JHora's "Successfully Copied!" box, and reads the private clipboard.
    fn copy(&mut self, main: Window, command: u32) -> Result<String, String> {
        let before = win::clipboard_sequence();
        if !main.post_command(command) {
            return Err("JHora did not accept the copy command.".into());
        }
        let dialog = self.wait_for_dialog()?;
        let caption = dialog.caption();
        let text = dialog.all_text();
        if caption != "Successfully Copied!" && !text.contains("Copied chart calculations") {
            return Err(unknown_dialog(dialog));
        }
        // The only button of this box has control ID 2 (IDCANCEL), not IDOK. Use the ID that is there.
        let button = wait_for_button(dialog).ok_or("JHora's copy message has no button.")?;
        close_dialog(dialog, button.control_id() as u32)?;
        read_export(before)
    }

    fn wait_for_dialog(&mut self) -> Result<Window, String> {
        let deadline = Instant::now() + DIALOG_TIMEOUT;
        while Instant::now() < deadline {
            self.check_running()?;
            if let Some(dialog) = win::dialogs_of(self.pid()).into_iter().next() {
                return Ok(dialog);
            }
            sleep(POLL);
        }
        Err(format!("JHora showed no message in {} seconds after the copy command.", DIALOG_TIMEOUT.as_secs()))
    }

    /// Closes JHora. After an error, a modal dialog can block the close, so stop JHora at once.
    fn close(&mut self, after_error: bool) {
        if !after_error {
            if let Some(main) = self.main.filter(|m| m.exists()) {
                main.post(WM_CLOSE);
            }
            let deadline = Instant::now() + CLOSE_TIMEOUT;
            while Instant::now() < deadline {
                if !matches!(self.child.try_wait(), Ok(None)) {
                    return;
                }
                sleep(POLL);
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A new dialog is not ready at once: its controls come some milliseconds after the window.
/// Measured: the button was missing in 2 of 20 charts when the tool looked only once.
fn wait_for_button(dialog: Window) -> Option<Window> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline && dialog.exists() {
        if let Some(button) = dialog.children().into_iter().find(|c| c.class_name() == "Button") {
            return Some(button);
        }
        sleep(POLL);
    }
    None
}

/// A message that comes before the dialog is ready can be lost. So send it again until the dialog closes.
fn close_dialog(dialog: Window, button_id: u32) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while dialog.exists() && Instant::now() < deadline {
        dialog.post_command(button_id);
        let retry = Instant::now() + Duration::from_millis(300);
        while dialog.exists() && Instant::now() < retry {
            sleep(Duration::from_millis(10));
        }
    }
    if dialog.exists() { Err("JHora's copy message did not close.".into()) } else { Ok(()) }
}

/// Waits for a new clipboard text that is a JHora export.
fn read_export(sequence_before: u32) -> Result<String, String> {
    let deadline = Instant::now() + CLIPBOARD_TIMEOUT;
    while Instant::now() < deadline {
        if win::clipboard_sequence() != sequence_before
            && let Some(text) = win::read_clipboard_text()
            && text.contains("Ayanamsa:")
            && text.contains("Sidereal Time:")
        {
            return Ok(text);
        }
        sleep(POLL);
    }
    Err("The clipboard did not get a JHora export. Another program can have written to it.".into())
}

fn unknown_dialog(dialog: Window) -> String {
    format!("JHora showed a message that the tool does not know. Title: \"{}\". Text: \"{}\".", dialog.caption(), dialog.all_text())
}

fn elapsed_ms(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_millis()).unwrap_or(u64::MAX)
}
