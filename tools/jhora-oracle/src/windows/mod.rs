//! Exports many charts through a hidden JHora, in a private window station.
//!
//! How it works:
//! 1. [`export_batch`] makes a private window station (own clipboard) and a desktop in it.
//! 2. It starts this program again on that desktop, with [`INNER_FLAG`] ("the inner process").
//!    Why: window messages do not go between desktops, so the code that drives JHora must run there.
//! 3. The inner process opens each chart in a new JHora, sends the two copy commands, reads the
//!    private clipboard, and closes JHora. It writes the texts and `result.json` into the work folder.
//! 4. A job object holds the inner process and every JHora. If this tool stops, Windows stops them too.

mod inner;
mod recent_files;
mod station;
mod win;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The command-line flag that starts the inner process.
pub const INNER_FLAG: &str = "--jhora-oracle-inner";

const REQUEST_FILE: &str = "request.json";
const RESULT_FILE: &str = "result.json";
const CHARTS_DIR: &str = "charts";
const OUT_DIR: &str = "out";

/// The longest time for one chart (load, two exports, close). Measured normal time: about 6 s.
const TIME_PER_CHART: Duration = Duration::from_secs(90);

#[derive(Debug, Serialize, Deserialize)]
struct BatchRequest {
    jhora_exe: PathBuf,
    ids: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct BatchResult {
    /// An error that stopped the whole batch.
    error: Option<String>,
    charts: Vec<ChartResult>,
}

/// The result for one chart.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartResult {
    pub id: String,
    /// `None` = both exports are in the work folder.
    pub error: Option<String>,
    pub ms: u64,
}

/// The two exports of one chart, exactly as JHora gave them (line 1 included).
pub struct Exports {
    pub basic: String,
    pub complete: String,
}

/// Call this at the start of `main`. If this process is an inner process, this runs the JHora work
/// and returns the exit code. Otherwise it returns `None`.
pub fn run_inner_if_requested() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    if args.next()? != INNER_FLAG {
        return None;
    }
    let work = PathBuf::from(args.next()?);
    Some(inner::run(&work))
}

/// Exports the charts (`id`, `.jhd` path) in one hidden session. Calls `on_chart` once for each chart.
/// Returns an error only if the session could not run at all.
pub fn export_batch(
    jhora_exe: &Path,
    charts: &[(String, PathBuf)],
    work_root: &Path,
    mut on_chart: impl FnMut(&ChartResult, Option<Exports>),
) -> Result<(), String> {
    if !jhora_exe.is_file() {
        return Err(format!("JHora was not found at \"{}\".", jhora_exe.display()));
    }
    let work = work_root.join(format!("batch-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(work.join(CHARTS_DIR)).map_err(|e| e.to_string())?;
    fs::create_dir_all(work.join(OUT_DIR)).map_err(|e| e.to_string())?;

    let outcome = (|| {
        for (id, path) in charts {
            fs::copy(path, work.join(CHARTS_DIR).join(format!("{id}.jhd"))).map_err(|e| e.to_string())?;
        }
        let request = BatchRequest { jhora_exe: jhora_exe.to_path_buf(), ids: charts.iter().map(|(id, _)| id.clone()).collect() };
        fs::write(work.join(REQUEST_FILE), serde_json::to_vec(&request).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;

        let program = std::env::current_exe().map_err(|e| e.to_string())?;
        let station = station::PrivateStation::create()?;
        let inner = station.spawn(&program, &[INNER_FLAG, &work.to_string_lossy()], &work)?;
        let limit = TIME_PER_CHART * u32::try_from(charts.len()).unwrap_or(u32::MAX).max(1);
        let finished = inner.wait(limit);
        if !finished {
            inner.stop_all();
        }
        drop(inner);
        drop(station);

        // The inner process writes `result.json` after each chart. So a timeout keeps the charts that are done.
        let result: BatchResult = fs::read(work.join(RESULT_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        for chart in &result.charts {
            let exports = if chart.error.is_none() {
                let read = |kind: &str| fs::read_to_string(work.join(OUT_DIR).join(format!("{}.{kind}.txt", chart.id)));
                match (read("basic"), read("complete")) {
                    (Ok(basic), Ok(complete)) => Some(Exports { basic, complete }),
                    _ => None,
                }
            } else {
                None
            };
            on_chart(chart, exports);
        }
        if let Some(error) = result.error {
            return Err(error);
        }
        if !finished {
            return Err(format!("The hidden JHora session did not finish in {} seconds.", limit.as_secs()));
        }
        Ok(())
    })();
    // The work folder holds copies of the charts. Delete it also after an error.
    let _ = fs::remove_dir_all(&work);
    outcome
}

/// Replaces line 1 of an export (the path of the `.jhd` file) with `<chart path>`.
/// Why: the path can contain the Windows user name.
pub fn redact_path_line(export: &str) -> String {
    match export.split_once('\n') {
        Some((_, rest)) => format!("<chart path>\r\n{rest}"),
        None => "<chart path>".to_string(),
    }
}
