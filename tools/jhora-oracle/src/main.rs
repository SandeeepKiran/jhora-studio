//! `jhora-oracle`: makes the answer key for Jhora Studio.
//!
//! Commands:
//!   jhora-oracle generate --dir <set folder> --prefix <p> --count <n> (--seed <number> | --secret-seed)
//!   jhora-oracle export   --dir <set folder> --jhora <jhora.exe> [--batch <n>] [--limit <n>] [--retry-failures]
//!   jhora-oracle probe    --chart <file.jhd> --jhora <jhora.exe> --out <folder>
//!
//! A set folder has `charts\` (the `.jhd` files), `exports\` (JHora's text, line 1 replaced with
//! `<chart path>`), `manifest.json`, `failures.json` and a copy of the `jhora.ini` that made the exports.
//!
//! ⚠️ A hold-out set (`--secret-seed`) is for the final check only. This tool prints only counts for it.
//! Never open its files when you fix bugs. Why: a fixer who sees the hold-out set can overfit it.
//! ⚠️ Use only generated (fake) charts. Keep every set folder outside the repo.

mod generate;
mod rng;
#[cfg(windows)]
mod windows;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Manifest {
    generator_version: u32,
    prefix: String,
    count: usize,
    /// True for a hold-out set. Then the tool prints only counts.
    holdout: bool,
    /// ⚠️ For a hold-out set this is the secret seed. Never print it.
    seed: u64,
}

fn main() -> ExitCode {
    #[cfg(windows)]
    if let Some(code) = windows::run_inner_if_requested() {
        return ExitCode::from(u8::try_from(code).unwrap_or(1));
    }
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("Error: {message}");
            ExitCode::FAILURE
        }
    }
}

struct Args {
    values: BTreeMap<String, String>,
    flags: Vec<String>,
}

impl Args {
    fn parse(items: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut values = BTreeMap::new();
        let mut flags = Vec::new();
        let mut items = items.peekable();
        while let Some(item) = items.next() {
            let Some(name) = item.strip_prefix("--") else {
                return Err(format!("unexpected argument \"{item}\""));
            };
            match items.peek() {
                Some(next) if !next.starts_with("--") => {
                    values.insert(name.to_string(), items.next().unwrap_or_default());
                }
                _ => flags.push(name.to_string()),
            }
        }
        Ok(Self { values, flags })
    }

    fn required(&self, name: &str) -> Result<&str, String> {
        self.values.get(name).map(String::as_str).ok_or_else(|| format!("--{name} is missing"))
    }

    fn number(&self, name: &str) -> Result<Option<u64>, String> {
        self.values.get(name).map(|v| v.parse::<u64>().map_err(|_| format!("--{name} must be a whole number"))).transpose()
    }

    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }
}

fn run() -> Result<(), String> {
    let mut all = std::env::args().skip(1);
    let command = all.next().ok_or("Give a command: generate, export or probe. Read the top of main.rs.")?;
    let args = Args::parse(all)?;
    match command.as_str() {
        "generate" => generate_set(&args),
        "export" => export_set(&args),
        "probe" => probe(&args),
        other => Err(format!("unknown command \"{other}\"")),
    }
}

fn generate_set(args: &Args) -> Result<(), String> {
    let dir = PathBuf::from(args.required("dir")?);
    let prefix = args.required("prefix")?.to_string();
    let count = args.number("count")?.ok_or("--count is missing")? as usize;
    let holdout = args.flag("secret-seed");
    let seed = match (args.number("seed")?, holdout) {
        (Some(seed), false) => seed,
        (None, true) => rng::secret_seed(),
        _ => return Err("give exactly one of --seed <number> or --secret-seed".into()),
    };
    let charts_dir = dir.join("charts");
    if charts_dir.exists() {
        return Err(format!("\"{}\" already has charts. A set is never made again over itself.", dir.display()));
    }
    fs::create_dir_all(&charts_dir).map_err(|e| e.to_string())?;
    for chart in generate::generate(seed, count, &prefix) {
        fs::write(charts_dir.join(format!("{}.jhd", chart.id)), jhd::write(&chart.data)).map_err(|e| e.to_string())?;
    }
    let manifest = Manifest { generator_version: generate::GENERATOR_VERSION, prefix, count, holdout, seed };
    write_json(&dir.join("manifest.json"), &manifest)?;
    if holdout {
        println!("Made a hold-out set of {count} charts. The seed is secret and is not printed.");
    } else {
        println!("Made {count} charts with seed {seed}.");
    }
    Ok(())
}

fn read_manifest(dir: &Path) -> Result<Manifest, String> {
    let bytes = fs::read(dir.join("manifest.json")).map_err(|e| format!("manifest.json: {e}"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("manifest.json: {e}"))
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The `jhora.ini` of a JHora program folder: `<folder>\jhcore\jhora.ini`, next to `bin\`.
fn jhora_ini_of(jhora_exe: &Path) -> Result<PathBuf, String> {
    jhora_exe
        .parent()
        .and_then(Path::parent)
        .map(|app| app.join("jhcore").join("jhora.ini"))
        .ok_or_else(|| "the JHora path has no program folder".to_string())
}

/// The settings without `JHoraDirectory`. Why: JHora writes its own folder into that key at every start.
fn settings_without_directory(ini: &str) -> Vec<&str> {
    ini.lines().filter(|l| !l.starts_with("JHoraDirectory=")).collect()
}

/// Makes sure that the JHora program is frozen, and that all exports of a set come from the same settings.
fn check_settings(jhora_exe: &Path, dir: &Path) -> Result<(), String> {
    let ini_path = jhora_ini_of(jhora_exe)?;
    let ini = fs::read_to_string(&ini_path).map_err(|e| format!("{}: {e}", ini_path.display()))?;
    if !ini.lines().any(|l| l.trim() == "AutoUpdateOn=0") {
        return Err("this JHora is not frozen: its jhora.ini does not have AutoUpdateOn=0. Use the frozen copy.".into());
    }
    let saved_path = dir.join("jhora.ini");
    match fs::read_to_string(&saved_path) {
        Ok(saved) if settings_without_directory(&saved) != settings_without_directory(&ini) => Err(
            "JHora's settings are not the same as the settings of the first exports of this set. Use a new set.".into(),
        ),
        Ok(_) => Ok(()),
        Err(_) => fs::write(&saved_path, &ini).map_err(|e| e.to_string()),
    }
}

#[cfg(not(windows))]
fn export_set(_: &Args) -> Result<(), String> {
    Err("JHora runs only on Windows".into())
}

#[cfg(not(windows))]
fn probe(_: &Args) -> Result<(), String> {
    Err("JHora runs only on Windows".into())
}

#[cfg(windows)]
fn export_set(args: &Args) -> Result<(), String> {
    let dir = PathBuf::from(args.required("dir")?);
    let jhora = PathBuf::from(args.required("jhora")?);
    let batch_size = args.number("batch")?.unwrap_or(20).max(1) as usize;
    let limit = args.number("limit")?.map(|n| n as usize);
    let manifest = read_manifest(&dir)?;
    check_settings(&jhora, &dir)?;

    let exports_dir = dir.join("exports");
    fs::create_dir_all(&exports_dir).map_err(|e| e.to_string())?;
    let failures_path = dir.join("failures.json");
    let mut failures: BTreeMap<String, String> =
        fs::read(&failures_path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    if args.flag("retry-failures") {
        failures.clear();
    }

    let mut pending: Vec<(String, PathBuf)> = Vec::new();
    let mut entries: Vec<PathBuf> = fs::read_dir(dir.join("charts"))
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "jhd"))
        .collect();
    entries.sort();
    for path in entries {
        let id = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        if !exports_dir.join(format!("{id}.complete.txt")).exists() && !failures.contains_key(&id) {
            pending.push((id, path));
        }
    }
    if let Some(limit) = limit {
        pending.truncate(limit);
    }
    let total = pending.len();
    println!("{total} charts to export ({} already done or failed).", manifest.count.saturating_sub(total));

    let work_root = std::env::temp_dir().join("jhora-oracle-work");
    let started = std::time::Instant::now();
    let mut done = 0usize;
    for batch in pending.chunks(batch_size) {
        let mut write_error: Option<String> = None;
        let outcome = windows::export_batch(&jhora, batch, &work_root, |chart, exports| match (&chart.error, exports) {
            (None, Some(exports)) => {
                let write = |kind: &str, text: &str| {
                    fs::write(exports_dir.join(format!("{}.{kind}.txt", chart.id)), windows::redact_path_line(text))
                };
                if let Err(e) = write("basic", &exports.basic).and_then(|()| write("complete", &exports.complete)) {
                    write_error = Some(e.to_string());
                }
                done += 1;
            }
            (error, _) => {
                let reason = error.clone().unwrap_or_else(|| "the exports were not found".into());
                if !manifest.holdout {
                    println!("  {}: FAILED: {reason}", chart.id);
                }
                failures.insert(chart.id.clone(), reason);
                done += 1;
            }
        });
        write_json(&failures_path, &failures)?;
        if let Some(error) = write_error {
            return Err(format!("an export could not be saved: {error}"));
        }
        let seconds = started.elapsed().as_secs_f64();
        println!(
            "{done}/{total} done, {} failed in this set, {:.1} s per chart, about {:.0} min left.",
            failures.len(),
            seconds / done.max(1) as f64,
            seconds / done.max(1) as f64 * (total - done) as f64 / 60.0
        );
        outcome?;
    }
    println!("Finished.");
    Ok(())
}

/// Exports one chart. For measurements of JHora's behaviour (for example how it reads a year before 1 AD).
#[cfg(windows)]
fn probe(args: &Args) -> Result<(), String> {
    let chart = PathBuf::from(args.required("chart")?);
    let jhora = PathBuf::from(args.required("jhora")?);
    let out = PathBuf::from(args.required("out")?);
    jhora_ini_of(&jhora)?;
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let id = chart.file_stem().map(|s| s.to_string_lossy().to_string()).ok_or("the chart has no file name")?;
    let work_root = std::env::temp_dir().join("jhora-oracle-work");
    let mut saved = false;
    windows::export_batch(&jhora, &[(id.clone(), chart)], &work_root, |result, exports| {
        if let Some(error) = &result.error {
            println!("{}: FAILED: {error}", result.id);
        }
        if let Some(exports) = exports {
            let _ = fs::write(out.join(format!("{id}.basic.txt")), windows::redact_path_line(&exports.basic));
            let _ = fs::write(out.join(format!("{id}.complete.txt")), windows::redact_path_line(&exports.complete));
            saved = true;
            println!("{}: saved in {} ms", result.id, result.ms);
        }
    })?;
    if saved { Ok(()) } else { Err("no export was saved".into()) }
}
