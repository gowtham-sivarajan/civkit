use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use crate::plan::{Plan, preview};
use civkit_drawing::{Analysis, AnalysisOptions, Limits, analyze_dxf};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const SAMPLE_NAME: &str = "f3_units_mismatch.dxf";
const SAMPLE_DXF: &[u8] = include_bytes!("../../../../tests/fixtures/dxf/f3_units_mismatch.dxf");
const SITE_NAME: &str = "f1_site_plan_m.dxf";
const SITE_DXF: &[u8] = include_bytes!("../../../../tests/fixtures/dxf/f1_site_plan_m.dxf");

#[derive(Default)]
pub(crate) struct DrawingSession(Mutex<CurrentReport>);

#[derive(Default)]
struct CurrentReport {
    revision: u64,
    schedule: Option<Schedule>,
    source: Option<PathBuf>,
    last_export: Option<PathBuf>,
}

enum Schedule {
    Current(Box<Analysis>),
    Saved(String),
}

#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct DrawingReport {
    pub(crate) id: String,
    pub(crate) source_name: String,
    pub(crate) source_path: String,
    report: Value,
    #[serde(default)]
    pub(crate) plan: Option<Plan>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) history_warning: Option<String>,
}

impl DrawingSession {
    fn current(&self) -> Result<MutexGuard<'_, CurrentReport>, String> {
        self.0
            .lock()
            .map_err(|_| "The current drawing report is unavailable.".to_owned())
    }

    pub(crate) fn begin_analysis(&self) -> Result<u64, String> {
        let mut current = self.current()?;
        current.revision += 1;
        current.schedule = None;
        current.source = None;
        current.last_export = None;
        Ok(current.revision)
    }

    pub(crate) fn analyze_sample(
        &self,
        revision: u64,
        site_plan: bool,
    ) -> Result<DrawingReport, String> {
        let (name, bytes) = if site_plan {
            (SITE_NAME, SITE_DXF)
        } else {
            (SAMPLE_NAME, SAMPLE_DXF)
        };
        self.analyze_bytes(
            revision,
            bytes,
            name.to_owned(),
            format!("Bundled sample / {name}"),
        )
    }

    pub(crate) fn analyze_file(
        &self,
        revision: u64,
        path: String,
    ) -> Result<DrawingReport, String> {
        let file =
            File::open(&path).map_err(|error| format!("Could not open \"{path}\": {error}"))?;
        let max_read = Limits::default().max_input_bytes.saturating_add(1) as u64;
        let mut bytes = Vec::new();
        file.take(max_read)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("Could not read \"{path}\": {error}"))?;
        let source_name = Path::new(&path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Selected DXF")
            .to_owned();
        self.analyze_bytes(revision, &bytes, source_name, path)
    }

    fn analyze_bytes(
        &self,
        revision: u64,
        bytes: &[u8],
        source_name: String,
        source_path: String,
    ) -> Result<DrawingReport, String> {
        let analysis = analyze_dxf(bytes, &AnalysisOptions::default())
            .map_err(|error| format!("DXF analysis failed: {error}"))?;
        let json = analysis
            .to_json()
            .map_err(|error| format!("Could not serialize the drawing report: {error}"))?;
        let report = serde_json::from_str(&json)
            .map_err(|error| format!("The engine returned an invalid report: {error}"))?;
        let plan = preview(analysis.drawing());

        let mut current = self.current()?;
        if current.revision != revision {
            return Err("A newer drawing analysis replaced this request.".to_owned());
        }
        current.schedule = Some(Schedule::Current(Box::new(analysis)));
        current.source = source_file(&source_path);

        Ok(DrawingReport {
            id: revision.to_string(),
            source_name,
            source_path,
            report,
            plan: Some(plan),
            history_warning: None,
        })
    }

    pub(crate) fn restore(
        &self,
        mut report: DrawingReport,
        csv: String,
    ) -> Result<DrawingReport, String> {
        let mut current = self.current()?;
        current.revision += 1;
        report.id = current.revision.to_string();
        current.schedule = Some(Schedule::Saved(csv));
        current.source = source_file(&report.source_path);
        current.last_export = None;
        Ok(report)
    }

    pub(crate) fn source_path(&self, report_id: &str) -> Result<PathBuf, String> {
        let current = self.current()?;
        if report_id.parse::<u64>().ok() != Some(current.revision) {
            return Err(
                "The drawing report changed. Open the source from the current report.".to_owned(),
            );
        }
        current
            .source
            .clone()
            .ok_or_else(|| "This drawing does not have a local source file.".to_owned())
    }

    pub(crate) fn schedule_csv(&self, report_id: &str) -> Result<String, String> {
        let current = self.current()?;
        if report_id.parse::<u64>().ok() != Some(current.revision) {
            return Err(
                "The drawing report changed. Export again from the current report.".to_owned(),
            );
        }
        match &current.schedule {
            Some(Schedule::Current(analysis)) => analysis
                .to_csv()
                .map_err(|error| format!("Could not generate the CSV schedule: {error}")),
            Some(Schedule::Saved(csv)) => Ok(csv.clone()),
            None => Err("Analyze a drawing before exporting a schedule.".to_owned()),
        }
    }

    pub(crate) fn remember_export(&self, report_id: &str, path: &Path) -> Result<(), String> {
        let mut current = self.current()?;
        if report_id.parse::<u64>().ok() == Some(current.revision) {
            current.last_export = Some(path.to_path_buf());
        }
        Ok(())
    }

    pub(crate) fn last_export(&self, report_id: &str) -> Result<PathBuf, String> {
        let current = self.current()?;
        if report_id.parse::<u64>().ok() != Some(current.revision) {
            return Err(
                "The drawing changed. Export a schedule from the current report.".to_owned(),
            );
        }
        current
            .last_export
            .clone()
            .ok_or_else(|| "Export a CSV schedule before opening it.".to_owned())
    }

    pub(crate) fn export_csv(&self, path: &Path, report_id: &str) -> Result<(), String> {
        validate_csv_path(path)?;
        let csv = self.schedule_csv(report_id)?;
        File::create(path)
            .and_then(|mut file| {
                file.write_all(csv.as_bytes())?;
                file.sync_all()
            })
            .map_err(|error| format!("Could not write \"{}\": {error}", path.display()))
    }

    pub(crate) fn export_at_path(&self, path: &Path, report_id: &str) -> Result<(), String> {
        validate_csv_path(path)?;
        let csv = self.schedule_csv(report_id)?;
        write_new_csv(path, csv.as_bytes()).map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => {
                "A file already exists there. Choose a different name.".to_owned()
            }
            _ => format!("Could not save \"{}\": {error}", path.display()),
        })
    }

    pub(crate) fn export_to_folder(
        &self,
        folder: &Path,
        suggested_name: &str,
        report_id: &str,
    ) -> Result<PathBuf, String> {
        let csv = self.schedule_csv(report_id)?;
        fs::create_dir_all(folder)
            .map_err(|error| format!("Could not create the CivKit exports folder: {error}"))?;
        let stem = Path::new(suggested_name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .filter(|stem| !stem.is_empty() && !stem.contains(['/', '\\', ':']))
            .unwrap_or("drawing");
        for index in 0..1000 {
            let name = if index == 0 {
                format!("{stem}.csv")
            } else {
                format!("{stem} ({index}).csv")
            };
            let path = folder.join(name);
            match write_new_csv(&path, csv.as_bytes()) {
                Ok(()) => return Ok(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => {
                    return Err(format!("Could not create \"{}\": {error}", path.display()));
                }
            }
        }
        Err("Too many schedules use this name in the CivKit exports folder.".to_owned())
    }
}

fn validate_csv_path(path: &Path) -> Result<(), String> {
    if path.is_absolute()
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| !name.contains(':'))
    {
        Ok(())
    } else {
        Err("Enter the full path to a file ending in .csv.".to_owned())
    }
}

fn source_file(path: &str) -> Option<PathBuf> {
    let path = Path::new(path);
    (path.is_absolute()
        && path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("dxf")))
    .then(|| path.to_path_buf())
}

fn write_new_csv(path: &Path, csv: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    if let Err(error) = file.write_all(csv).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_current_drawings_latest_export_can_be_opened() {
        let session = DrawingSession::default();
        let first = session
            .begin_analysis()
            .expect("initial revision should be created")
            .to_string();
        let original = std::env::temp_dir().join("original.csv");
        let newest = std::env::temp_dir().join("newest.csv");

        assert!(session.last_export(&first).is_err());
        session
            .remember_export(&first, &original)
            .expect("original export path should record");
        session
            .remember_export(&first, &newest)
            .expect("newer export path should replace original");
        assert_eq!(
            session
                .last_export(&first)
                .expect("latest export should be returned"),
            newest
        );

        let next = session
            .begin_analysis()
            .expect("second revision should be created")
            .to_string();
        session
            .remember_export(&first, &original)
            .expect("stale revision export write should not fail");
        assert!(session.last_export(&first).is_err());
        assert!(session.last_export(&next).is_err());
    }
}
