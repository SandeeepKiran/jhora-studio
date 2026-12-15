//! The window frame of Jhora Studio (desktop and mobile). It only connects the engine to the screens (`AGENTS.md` §4).
//! No astrology rule is in this crate.

use std::path::{Path, PathBuf};

use jhora_engine::chart::{Settings, calculate};
use jhora_engine::ephemeris::Ephemeris;
use jhora_engine::screens::{self, Screens};
use serde::Serialize;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

/// What the start page shows.
#[derive(Serialize)]
struct AppInfo {
    version: &'static str,
    /// Plain text for the user if the ephemeris files are missing. `None` = all is ready.
    problem: Option<String>,
    /// Test options (for pictures and checks): `--open-sample`, `--tab=<basics|dasas>`, `--dasa-period=<1-9>`.
    open_sample_at_start: bool,
    start_tab: Option<String>,
    dasa_period: Option<usize>,
}

fn option(name: &str) -> Option<String> {
    std::env::args().find_map(|a| a.strip_prefix(&format!("--{name}=")).map(str::to_string))
}

/// A generated (fake) chart. Never a real person.
fn sample_chart() -> jhd::BirthData {
    let mut birth = jhd::BirthData::new(1993, 7, 15, 9.0 + 30.0 / 60.0 + 45.0 / 3600.0);
    birth.zone_hours_east = 5.5;
    birth.longitude_east = 77.0 + 35.0 / 60.0 + 30.0 / 3600.0;
    birth.latitude_north = 12.0 + 58.0 / 60.0 + 15.0 / 3600.0;
    birth.city = "TestCityA".into();
    birth.country = "TestLand".into();
    birth
}

/// The folder with the Swiss Ephemeris files. Order: the variable `JHORA_STUDIO_EPHE`, the app's resources,
/// the folder `ephe` of the repo (development builds run from `target\debug`).
fn ephemeris_folder(app: &tauri::AppHandle) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(path) = std::env::var("JHORA_STUDIO_EPHE") {
        candidates.push(PathBuf::from(path));
    }
    if let Ok(resources) = app.path().resource_dir() {
        candidates.push(resources.join("ephe"));
    }
    if let Some(repo) = std::env::current_exe().ok().as_deref().and_then(Path::parent).and_then(Path::parent).and_then(Path::parent) {
        candidates.push(repo.join("ephe"));
    }
    candidates.into_iter().find(|folder| folder.join("sepl_18.se1").is_file())
}

fn ephemeris(app: &tauri::AppHandle) -> Result<Ephemeris, String> {
    let folder = ephemeris_folder(app).ok_or_else(|| {
        "The planet data files (Swiss Ephemeris) were not found. Install Jhora Studio again, or run tools/fetch-ephemeris.ps1.".to_string()
    })?;
    Ephemeris::new(folder).map_err(|e| e.to_string())
}

fn screens_for(app: &tauri::AppHandle, birth: &jhd::BirthData) -> Result<Screens, String> {
    let ephemeris = ephemeris(app)?;
    let chart = calculate(&ephemeris, birth, &Settings::default()).map_err(|e| e.to_string())?;
    screens::build(&ephemeris, &chart).map_err(|e| e.to_string())
}

#[tauri::command]
fn app_info(app: tauri::AppHandle) -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        problem: ephemeris(&app).err(),
        open_sample_at_start: std::env::args().any(|a| a == "--open-sample"),
        start_tab: option("tab"),
        dasa_period: option("dasa-period").and_then(|n| n.parse::<usize>().ok()).filter(|n| (1..=9).contains(n)),
    }
}

#[tauri::command]
fn open_sample(app: tauri::AppHandle) -> Result<Screens, String> {
    screens_for(&app, &sample_chart())
}

/// Asks the user for a `.jhd` file and calculates it. `Ok(None)` = the user cancelled.
#[tauri::command]
async fn open_chart_file(app: tauri::AppHandle) -> Result<Option<Screens>, String> {
    let Some(picked) = app.dialog().file().add_filter("JHora chart", &["jhd"]).blocking_pick_file() else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|_| "The chosen file is not a file on this computer.".to_string())?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("The chart file could not be read: {e}"))?;
    let birth = jhd::parse(&text).map_err(|e| format!("The chart file is not in the JHora format ({e})."))?;
    screens_for(&app, &birth).map(Some)
}

/// Starts the app. The desktop `main` calls it; on Android and iOS, Tauri calls it.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![app_info, open_sample, open_chart_file])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        // A raw error dialog must never reach the user.
        eprintln!("Jhora Studio could not start: {error}");
        std::process::exit(1);
    }
}
