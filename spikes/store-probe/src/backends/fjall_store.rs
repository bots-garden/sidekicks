use crate::{Message, OpenError, Result, Store, channel_prefix, matches, msg_key, prefix_end};
use fjall::{Database, Keyspace, KeyspaceCreateOptions, PersistMode};

pub struct FjallStore {
    db: Database,
    kv: Keyspace,
}

impl Store for FjallStore {
    const NAME: &'static str = "fjall";

    fn open(dir: &std::path::Path) -> std::result::Result<Self, OpenError> {
        let db = match Database::builder(dir.join("history.fjall")).open() {
            Ok(db) => db,
            Err(e) => {
                let text = format!("{e:?}");
                return Err(if text.contains("Locked") { OpenError::Locked(text) } else { OpenError::Other(text) });
            }
        };
        let kv = db
            .keyspace("kv", KeyspaceCreateOptions::default)
            .map_err(|e| OpenError::Other(e.to_string()))?;
        Ok(Self { db, kv })
    }

    fn append(&mut self, channel: &str, messages: &[Message], durable: bool) -> Result<()> {
        let mut batch = self.db.batch();
        for m in messages {
            batch.insert(&self.kv, msg_key(channel, &m.id), serde_json::to_vec(m)?);
        }
        batch.commit()?;
        if durable {
            self.db.persist(PersistMode::SyncAll)?;
        }
        Ok(())
    }

    fn last(&self, channel: &str, n: usize) -> Result<Vec<Message>> {
        let lo = channel_prefix(channel);
        let hi = prefix_end(&lo);
        let mut out = Vec::with_capacity(n);
        for guard in self.kv.range(lo..hi).rev().take(n) {
            let v = guard.value()?;
            out.push(serde_json::from_slice(&v)?);
        }
        out.reverse();
        Ok(out)
    }

    fn after(&self, channel: &str, after_id: &str, limit: usize) -> Result<Vec<Message>> {
        let mut lo = msg_key(channel, after_id);
        lo.push(0);
        let hi = prefix_end(&channel_prefix(channel));
        let mut out = Vec::new();
        for guard in self.kv.range(lo..hi).take(limit) {
            out.push(serde_json::from_slice(&guard.value()?)?);
        }
        Ok(out)
    }

    fn count(&self, channel: &str) -> Result<usize> {
        let lo = channel_prefix(channel);
        let hi = prefix_end(&lo);
        let mut n = 0;
        for guard in self.kv.range(lo..hi) {
            guard.key()?;
            n += 1;
        }
        Ok(n)
    }

    fn search(&self, needle: &str, limit: usize) -> Result<usize> {
        let needle = needle.to_lowercase();
        let mut found = 0;
        for guard in self.kv.range(b"msg/".to_vec()..b"msg0".to_vec()) {
            let m: Message = serde_json::from_slice(&guard.value()?)?;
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
        self.kv.insert(format!("value/{key}"), value)?;
        Ok(())
    }

    fn get_value(&self, key: &str) -> Result<Option<String>> {
        Ok(self.kv.get(format!("value/{key}"))?.map(|v| String::from_utf8_lossy(&v).into_owned()))
    }

    fn sync(&mut self) -> Result<()> {
        self.db.persist(PersistMode::SyncAll)?;
        Ok(())
    }
}
