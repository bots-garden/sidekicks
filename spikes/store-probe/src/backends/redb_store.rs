use crate::{Message, OpenError, Result, Store, channel_prefix, matches, msg_key, prefix_end};
use redb::{Database, Durability, ReadableDatabase, ReadableTable, TableDefinition};

const KV: TableDefinition<&[u8], &[u8]> = TableDefinition::new("kv");

pub struct RedbStore {
    db: Database,
}

impl Store for RedbStore {
    const NAME: &'static str = "redb";

    fn open(dir: &std::path::Path) -> std::result::Result<Self, OpenError> {
        std::fs::create_dir_all(dir).map_err(|e| OpenError::Other(e.to_string()))?;
        match Database::create(dir.join("history.redb")) {
            Ok(db) => {
                let tx = db.begin_write().map_err(|e| OpenError::Other(e.to_string()))?;
                tx.open_table(KV).map_err(|e| OpenError::Other(e.to_string()))?;
                tx.commit().map_err(|e| OpenError::Other(e.to_string()))?;
                Ok(Self { db })
            }
            Err(redb::DatabaseError::DatabaseAlreadyOpen) => Err(OpenError::Locked("DatabaseAlreadyOpen".into())),
            Err(e) => Err(OpenError::Other(e.to_string())),
        }
    }

    fn append(&mut self, channel: &str, messages: &[Message], durable: bool) -> Result<()> {
        let mut tx = self.db.begin_write()?;
        tx.set_durability(if durable { Durability::Immediate } else { Durability::None })?;
        {
            let mut table = tx.open_table(KV)?;
            for m in messages {
                let value = serde_json::to_vec(m)?;
                table.insert(msg_key(channel, &m.id).as_slice(), value.as_slice())?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn last(&self, channel: &str, n: usize) -> Result<Vec<Message>> {
        let lo = channel_prefix(channel);
        let hi = prefix_end(&lo);
        let tx = self.db.begin_read()?;
        let table = tx.open_table(KV)?;
        let mut out = Vec::with_capacity(n);
        for item in table.range(lo.as_slice()..hi.as_slice())?.rev().take(n) {
            let (_, v) = item?;
            out.push(serde_json::from_slice(v.value())?);
        }
        out.reverse();
        Ok(out)
    }

    fn after(&self, channel: &str, after_id: &str, limit: usize) -> Result<Vec<Message>> {
        let mut lo = msg_key(channel, after_id);
        lo.push(0); // just after the key
        let hi = prefix_end(&channel_prefix(channel));
        let tx = self.db.begin_read()?;
        let table = tx.open_table(KV)?;
        let mut out = Vec::new();
        for item in table.range(lo.as_slice()..hi.as_slice())?.take(limit) {
            let (_, v) = item?;
            out.push(serde_json::from_slice(v.value())?);
        }
        Ok(out)
    }

    fn count(&self, channel: &str) -> Result<usize> {
        let lo = channel_prefix(channel);
        let hi = prefix_end(&lo);
        let tx = self.db.begin_read()?;
        let table = tx.open_table(KV)?;
        Ok(table.range(lo.as_slice()..hi.as_slice())?.count())
    }

    fn search(&self, needle: &str, limit: usize) -> Result<usize> {
        let needle = needle.to_lowercase();
        let lo = b"msg/".to_vec();
        let hi = b"msg0".to_vec();
        let tx = self.db.begin_read()?;
        let table = tx.open_table(KV)?;
        let mut found = 0;
        for item in table.range(lo.as_slice()..hi.as_slice())? {
            let (_, v) = item?;
            let m: Message = serde_json::from_slice(v.value())?;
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
        let tx = self.db.begin_write()?;
        {
            let mut table = tx.open_table(KV)?;
            table.insert(format!("value/{key}").as_bytes(), value.as_bytes())?;
        }
        tx.commit()?;
        Ok(())
    }

    fn get_value(&self, key: &str) -> Result<Option<String>> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(KV)?;
        Ok(table
            .get(format!("value/{key}").as_bytes())?
            .map(|v| String::from_utf8_lossy(v.value()).into_owned()))
    }

    fn sync(&mut self) -> Result<()> {
        // A last durable commit makes the earlier non-durable ones durable.
        let tx = self.db.begin_write()?;
        tx.commit()?;
        Ok(())
    }
}
