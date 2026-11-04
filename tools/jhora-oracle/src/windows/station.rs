//! The private window station, its desktop, and the inner process in a job object.
//!
//! Why: each window station has its own clipboard. JHora's copy command then writes to a clipboard
//! that the person who uses this computer never sees.

use std::ffi::c_void;
use std::mem;
use std::path::Path;
use std::ptr;
use std::time::Duration;

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
    TerminateJobObject,
};
use windows_sys::Win32::System::StationsAndDesktops::{
    CloseDesktop, CloseWindowStation, CreateDesktopW, CreateWindowStationW, GetProcessWindowStation,
    GetUserObjectInformationW, HDESK, HWINSTA, SetProcessWindowStation, UOI_NAME,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, CreateProcessW, PROCESS_INFORMATION, ResumeThread, STARTUPINFOW,
    WaitForSingleObject,
};

use super::win::wide;

const WINSTA_ALL_ACCESS: u32 = 0x37F;
const GENERIC_ALL: u32 = 0x1000_0000;

/// A window station that is not the user's. It has its own clipboard.
///
/// ⚠️ Windows gives the same unnamed window station to every caller in this logon session.
/// Other programs can use it too. So the inner process still checks that each capture is a JHora export.
pub struct PrivateStation {
    station: HWINSTA,
    desktop: HDESK,
    /// `<station name>\<desktop name>`, for `STARTUPINFO.lpDesktop`.
    desktop_path: String,
}

impl PrivateStation {
    pub fn create() -> Result<Self, String> {
        // SAFETY: plain Win32 calls; every handle is checked and closed by `Drop`.
        unsafe {
            // A named window station needs rights that a normal user does not have (error 5).
            let station = CreateWindowStationW(ptr::null(), 0, WINSTA_ALL_ACCESS, ptr::null());
            if station.is_null() {
                return Err(format!("CreateWindowStation failed (Win32 error {})", GetLastError()));
            }
            let station_name = object_name(station as HANDLE);
            let desktop_name = format!("JhoraStudioOracle-{}", std::process::id());

            // CreateDesktop makes the desktop in the CURRENT window station of the process.
            // So switch for the shortest possible time, then switch back.
            let original = GetProcessWindowStation();
            if SetProcessWindowStation(station) == 0 {
                let code = GetLastError();
                CloseWindowStation(station);
                return Err(format!("SetProcessWindowStation failed (Win32 error {code})"));
            }
            let desktop_wide = wide(&desktop_name);
            let desktop = CreateDesktopW(desktop_wide.as_ptr(), ptr::null(), ptr::null(), 0, GENERIC_ALL, ptr::null());
            let desktop_error = GetLastError();
            SetProcessWindowStation(original);
            if desktop.is_null() {
                CloseWindowStation(station);
                return Err(format!("CreateDesktop failed (Win32 error {desktop_error})"));
            }
            Ok(Self { station, desktop, desktop_path: format!("{station_name}\\{desktop_name}") })
        }
    }

    /// Starts `program` with `args` on the private desktop, inside a new job object.
    pub fn spawn(&self, program: &Path, args: &[&str], current_dir: &Path) -> Result<InnerProcess, String> {
        let mut command_line = quote(&program.to_string_lossy());
        for arg in args {
            command_line.push(' ');
            command_line.push_str(&quote(arg));
        }
        let mut command_line = wide(&command_line);
        let mut desktop = wide(&self.desktop_path);
        let current_dir = wide(current_dir);

        // SAFETY: plain Win32 calls; every handle is checked and owned by `InnerProcess`.
        unsafe {
            let job = CreateJobObjectW(ptr::null(), ptr::null());
            if job.is_null() {
                return Err(format!("CreateJobObject failed (Win32 error {})", GetLastError()));
            }
            // If this tool stops for any reason, Windows closes the job handle and stops JHora too.
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &limits as *const _ as *const c_void,
                mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );

            let mut startup: STARTUPINFOW = mem::zeroed();
            startup.cb = mem::size_of::<STARTUPINFOW>() as u32;
            startup.lpDesktop = desktop.as_mut_ptr();
            let mut info: PROCESS_INFORMATION = mem::zeroed();
            // Start suspended, so the process is in the job before it can start JHora.
            let ok = CreateProcessW(
                ptr::null(),
                command_line.as_mut_ptr(),
                ptr::null(),
                ptr::null(),
                0,
                CREATE_NO_WINDOW | CREATE_SUSPENDED,
                ptr::null(),
                current_dir.as_ptr(),
                &startup,
                &mut info,
            );
            if ok == 0 {
                let code = GetLastError();
                CloseHandle(job);
                return Err(format!("CreateProcess failed (Win32 error {code})"));
            }
            let process = InnerProcess { job, process: info.hProcess };
            if AssignProcessToJobObject(job, info.hProcess) == 0 {
                let code = GetLastError();
                process.stop_all();
                CloseHandle(info.hThread);
                return Err(format!("AssignProcessToJobObject failed (Win32 error {code})"));
            }
            ResumeThread(info.hThread);
            CloseHandle(info.hThread);
            Ok(process)
        }
    }
}

impl Drop for PrivateStation {
    fn drop(&mut self) {
        // SAFETY: both handles are valid and owned by this value.
        unsafe {
            CloseDesktop(self.desktop);
            CloseWindowStation(self.station);
        }
    }
}

/// The inner process and its job. Dropping it stops every process in the job.
pub struct InnerProcess {
    job: HANDLE,
    process: HANDLE,
}

impl InnerProcess {
    /// Waits until the inner process stops. Returns false after the timeout.
    pub fn wait(&self, timeout: Duration) -> bool {
        let ms = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX);
        // SAFETY: the handle is valid and owned by this value.
        unsafe { WaitForSingleObject(self.process, ms) == WAIT_OBJECT_0 }
    }

    /// Stops the inner process and every JHora that it started.
    pub fn stop_all(&self) {
        // SAFETY: the handle is valid and owned by this value.
        unsafe { TerminateJobObject(self.job, 1) };
    }
}

impl Drop for InnerProcess {
    fn drop(&mut self) {
        // SAFETY: both handles are valid and owned by this value. Closing the job stops what is left in it.
        unsafe {
            CloseHandle(self.process);
            CloseHandle(self.job);
        }
    }
}

fn object_name(handle: HANDLE) -> String {
    let mut buffer = [0u16; 256];
    let mut needed = 0u32;
    // SAFETY: the buffer is valid for its size in bytes.
    unsafe {
        GetUserObjectInformationW(
            handle,
            UOI_NAME,
            buffer.as_mut_ptr() as *mut c_void,
            (buffer.len() * 2) as u32,
            &mut needed,
        )
    };
    let length = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..length])
}

/// Puts quotes around one command-line argument. A path must not end with a backslash.
fn quote(arg: &str) -> String {
    format!("\"{}\"", arg.trim_end_matches('\\'))
}
