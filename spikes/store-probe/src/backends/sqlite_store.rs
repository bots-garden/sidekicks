use crate::{Message, OpenError, Result, Store, matches};
use rusqlite::{Connection, ErrorCode, params};

pub struct SqliteStore {
    conn: Connection,
}

impl Store for SqliteStore {
    const NAME: &'static str = "sqlite";

    fn open(dir: &std::path::Path) -> std::result::Result<Self, OpenError> {
        std::fs::create_dir_all(dir).map_err(|e| OpenError::Other(e.to_string()))?;
        let conn = Connection::open(dir.join("history.sqlite3")).map_err(|e| OpenError::Other(e.to_string()))?;
        // No waiting: an application that cannot take the database falls back at once.
        conn.busy_timeout(std::time::Duration::from_millis(0)).map_err(|e| OpenError::Other(e.to_string()))?;
        let init = (|| -> rusqlite::Result<()> {
            // Only effective before the first table is created (a new database).
            let size = std::env::var("STORE_PROBE_SQLITE_PAGE_SIZE").unwrap_or_else(|_| "8192".into());
            {
                conn.pragma_update(None, "page_size", size)?;
            }
            conn.pragma_update(None, "journal_mode", "WAL")?;
            conn.pragma_update(None, "synchronous", "FULL")?;
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS msg (
                     channel TEXT NOT NULL, id TEXT NOT NULL, body BLOB NOT NULL,
                     PRIMARY KEY (channel, id)) WITHOUT ROWID;
                 CREATE TABLE IF NOT EXISTS value (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;",
            )
        })();
        match init {
            Ok(()) => Ok(Self { conn }),
            Err(rusqlite::Error::SqliteFailure(e, m)) if matches!(e.code, ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => {
                Err(OpenError::Locked(format!("{e}: {m:?}")))
            }
            Err(e) => Err(OpenError::Other(e.to_string())),
        }
    }

    fn append(&mut self, channel: &str, messages: &[Message], durable: bool) -> Result<()> {
        self.conn.pragma_update(None, "synchronous", if durable { "FULL" } else { "OFF" })?;
        let tx = self.conn.transaction()?;
        {
            let mut stmt = tx.prepare_cached("INSERT INTO msg (channel, id, body) VALUES (?1, ?2, ?3)")?;
            for m in messages {
                stmt.execute(params![channel, m.id, serde_json::to_vec(m)?])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn last(&self, channel: &str, n: usize) -> Result<Vec<Message>> {
        let mut stmt = self.conn.prepare_cached("SELECT body FROM msg WHERE channel = ?1 ORDER BY id DESC LIMIT ?2")?;
        let rows = stmt.query_map(params![channel, n as i64], |r| r.get::<_, Vec<u8>>(0))?;
        let mut out = Vec::with_capacity(n);
        for body in rows {
            out.push(serde_json::from_slice(&body?)?);
        }
        out.reverse();
        Ok(out)
    }

    fn after(&self, channel: &str, after_id: &str, limit: usize) -> Result<Vec<Message>> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT body FROM msg WHERE channel = ?1 AND id > ?2 ORDER BY id LIMIT ?3")?;
        let rows = stmt.query_map(params![channel, after_id, limit as i64], |r| r.get::<_, Vec<u8>>(0))?;
        let mut out = Vec::new();
        for body in rows {
            out.push(serde_json::from_slice(&body?)?);
        }
        Ok(out)
    }

    fn count(&self, channel: &str) -> Result<usize> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM msg WHERE channel = ?1", params![channel], |r| r.get::<_, i64>(0))? as usize)
    }

    fn search(&self, needle: &str, limit: usize) -> Result<usize> {
        let needle = needle.to_lowercase();
        let mut stmt = self.conn.prepare_cached("SELECT body FROM msg")?;
        let mut rows = stmt.query([])?;
        let mut found = 0;
        while let Some(row) = rows.next()? {
            let m: Message = serde_json::from_slice(&row.get::<_, Vec<u8>>(0)?)?;
            if matches(&m.text, &needle) {
                found += 1;
                if found >= limit {
                    break;
                }
            }
        }
        Ok(found)
    }

    fn put_value(&mut self, key: &str, value: &str) -> Result<()> {
        self.conn
            .execute("INSERT INTO value (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2", params![key, value])?;
        Ok(())
    }

    fn get_value(&self, key: &str) -> Result<Option<String>> {
        match self.conn.query_row("SELECT value FROM value WHERE key = ?1", params![key], |r| r.get::<_, String>(0)) {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn sync(&mut self) -> Result<()> {
        self.conn.pragma_update(None, "synchronous", "FULL")?;
        // A durable no-op commit flushes the WAL written without sync.
        self.conn.execute_batch("BEGIN IMMEDIATE; COMMIT;")?;
        self.conn.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |_| Ok(()))?;
        Ok(())
    }
}
