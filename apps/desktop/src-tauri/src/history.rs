// Provenance: OpenAI Codex (GPT-6, runtime model ID unavailable), last edited 2026-12-04 17:23 IST.
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::drawing::DrawingReport;
use crate::sqlite::{Database, Param};

const PAGE_SIZE: usize = 12;

pub(crate) struct History {
    path: PathBuf,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum SavedWork {
    Calculation { request: Value, response: Value },
    Drawing { report: DrawingReport, csv: String },
}

#[derive(Serialize)]
struct HistoryEntry {
    id: String,
    kind: String,
    title: String,
    detail: String,
    recorded_at: String,
}

#[derive(Serialize)]
pub(crate) struct HistoryPage {
    entries: Vec<HistoryEntry>,
    next: Option<String>,
}

impl History {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn connect(&self) -> Result<Database, String> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create the history folder: {error}"))?;
        }
        let db = Database::open(&self.path)?;
        if schema_version(&db)? == 0 {
            db.execute("BEGIN IMMEDIATE", &[])?;
            if schema_version(&db)? == 0 {
                db.execute(
                    "CREATE TABLE work_history (
                        id INTEGER PRIMARY KEY,
                        kind TEXT NOT NULL CHECK (kind IN ('calculation', 'drawing')),
                        title TEXT NOT NULL,
                        detail TEXT NOT NULL,
                        recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
                        payload TEXT NOT NULL
                    )",
                    &[],
                )?;
                db.execute("PRAGMA user_version = 1", &[])?;
            }
            db.execute("COMMIT", &[])?;
        }
        Ok(db)
    }

    pub(crate) fn record(&self, title: &str, detail: &str, work: SavedWork) -> Result<(), String> {
        let kind = match &work {
            SavedWork::Calculation { .. } => "calculation",
            SavedWork::Drawing { .. } => "drawing",
        };
        let payload = serde_json::to_string(&work).map_err(|error| error.to_string())?;
        self.connect()?.execute(
            "INSERT INTO work_history (kind, title, detail, payload) VALUES (?1, ?2, ?3, ?4)",
            &[
                Param::Text(kind),
                Param::Text(title),
                Param::Text(detail),
                Param::Text(&payload),
            ],
        )
    }

    pub(crate) fn list(
        &self,
        before: Option<&str>,
        drawings_only: bool,
    ) -> Result<HistoryPage, String> {
        let before = before.map(parse_id).transpose()?.unwrap_or(0);
        let db = self.connect()?;
        let mut query = db.prepare(
            "SELECT id, kind, title, detail, recorded_at FROM work_history
             WHERE (?1 = 0 OR id < ?1) AND (?2 = 0 OR kind = 'drawing')
             ORDER BY id DESC LIMIT ?3",
            &[
                Param::Integer(before),
                Param::Integer(i64::from(drawings_only)),
                Param::Integer((PAGE_SIZE + 1) as i64),
            ],
        )?;
        let mut entries = Vec::new();
        while entries.len() < PAGE_SIZE && query.next()? {
            entries.push(HistoryEntry {
                id: query.integer(0).to_string(),
                kind: query.text(1)?,
                title: query.text(2)?,
                detail: query.text(3)?,
                recorded_at: query.text(4)?,
            });
        }
        let next = if entries.len() == PAGE_SIZE && query.next()? {
            entries.last().map(|entry| entry.id.clone())
        } else {
            None
        };
        Ok(HistoryPage { entries, next })
    }

    pub(crate) fn get(&self, id: &str) -> Result<SavedWork, String> {
        let db = self.connect()?;
        let mut query = db.prepare(
            "SELECT payload FROM work_history WHERE id = ?1",
            &[Param::Integer(parse_id(id)?)],
        )?;
        if !query.next()? {
            return Err("This history entry could not be found.".to_owned());
        }
        serde_json::from_str(&query.text(0)?)
            .map_err(|error| format!("Could not read saved work: {error}"))
    }
}

fn schema_version(db: &Database) -> Result<i64, String> {
    let mut query = db.prepare("PRAGMA user_version", &[])?;
    if query.next()? {
        let version = query.integer(0);
        if matches!(version, 0 | 1) {
            return Ok(version);
        }
    }
    Err("The history database schema is unsupported.".to_owned())
}

fn parse_id(id: &str) -> Result<i64, String> {
    id.parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| "Invalid history entry.".to_owned())
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    use serde_json::json;

    use super::*;
    use crate::drawing::DrawingSession;

    struct TestPath(PathBuf);

    impl TestPath {
        fn new(label: &str) -> Self {
            let time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("valid clock")
                .as_nanos();
            Self(std::env::temp_dir().join(format!(
                "civkit-history-{}-{time}-{label}.sqlite3",
                std::process::id()
            )))
        }

        fn history(&self) -> History {
            History::new(self.0.clone())
        }
    }

    impl Drop for TestPath {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    #[test]
    fn history_persists_and_pages_without_overlap() -> Result<(), String> {
        let path = TestPath::new("paging");
        for index in 0..13 {
            path.history().record(
                "Calculation 'with quotes'; SELECT",
                "quantities.earthwork.average_end_area",
                SavedWork::Calculation {
                    request: json!({"case": index}),
                    response: json!({"value": index}),
                },
            )?;
        }

        let fresh_connection = path.history();
        let first = fresh_connection.list(None, false)?;
        assert_eq!(first.entries.len(), 12);
        assert_eq!(first.entries[0].id, "13");
        let cursor = first.next.expect("another page");
        let last = fresh_connection.list(Some(&cursor), false)?;
        assert_eq!(last.entries.len(), 1);
        assert_eq!(last.entries[0].id, "1");
        assert!(last.next.is_none());
        assert!(fresh_connection.list(None, true)?.entries.is_empty());
        assert_eq!(first.entries[0].title, "Calculation 'with quotes'; SELECT");
        match fresh_connection.get("13")? {
            SavedWork::Calculation { request, response } => {
                assert_eq!(request, json!({"case": 12}));
                assert_eq!(response, json!({"value": 12}));
            }
            SavedWork::Drawing { .. } => panic!("wanted a calculation"),
        }
        assert!(fresh_connection.get("999").is_err());
        assert!(
            fs::read(&path.0)
                .map_err(|error| error.to_string())?
                .starts_with(b"SQLite format 3\0")
        );
        Ok(())
    }

    #[test]
    fn a_restored_drawing_has_the_original_csv_and_a_fresh_export_id() -> Result<(), String> {
        let path = TestPath::new("drawing");
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/dxf/f3_units_mismatch.dxf");
        let original = DrawingSession::default();
        let report =
            original.analyze_file(original.begin_analysis()?, fixture.display().to_string())?;
        let expected = original.schedule_csv(&report.id)?;
        path.history().record(
            &report.source_name,
            &report.source_path,
            SavedWork::Drawing {
                report: report.clone(),
                csv: expected.clone(),
            },
        )?;

        let restarted = DrawingSession::default();
        let prior_report = restarted.analyze_sample(restarted.begin_analysis()?, true)?;
        let SavedWork::Drawing { report, csv } = path.history().get("1")? else {
            panic!("wanted a drawing");
        };
        let restored = restarted.restore(report, csv)?;
        assert!(
            restored
                .plan
                .as_ref()
                .is_some_and(|plan| !plan.layers.is_empty())
        );
        assert_ne!(prior_report.id, restored.id);
        assert!(restarted.schedule_csv(&prior_report.id).is_err());
        assert_eq!(restarted.schedule_csv(&restored.id)?, expected);
        let destination = TestPath(path.0.with_extension("csv"));
        restarted.export_csv(&destination.0, &restored.id)?;
        assert_eq!(
            fs::read(&destination.0).map_err(|error| error.to_string())?,
            expected.as_bytes()
        );
        path.history().record(
            "Calculation after the drawing",
            "quantities.earthwork.average_end_area",
            SavedWork::Calculation {
                request: json!({}),
                response: json!({}),
            },
        )?;
        let drawings = path.history().list(None, true)?;
        assert_eq!(drawings.entries.len(), 1);
        assert_eq!(drawings.entries[0].id, "1");
        Ok(())
    }
}
