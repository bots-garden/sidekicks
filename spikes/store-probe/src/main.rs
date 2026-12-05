//! `store-probe <command> <backend> <dir>`: measurements for issue #20.
//!
//! * `bench`        write 100k messages, read them back, search, size on disk, reopen time;
//! * `latency`      one durable commit per turn (two messages): the cost of "written at the end
//!                  of the turn", with the median and the worst case;
//! * `crash`        kill the writing process (SIGKILL) at random moments, 20 times, and check that
//!                  every acknowledged message is there after reopening;
//! * `lock`         what a second process gets when another one holds the database;
//! * `writer`, `hold`  the children of `crash` and `lock`.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use store_probe::{Message, OpenError, Store, data};

const CHANNELS: usize = 10;

fn channel_id(i: usize) -> String {
    ulid::Ulid::from_parts(1_700_000_000_000 + i as u64, 7).to_string()
}

fn dir_size(path: &Path) -> u64 {
    let mut total = 0;
    if let Ok(entries) = std::fs::read_dir(path) {
        for e in entries.flatten() {
            let p = e.path();
            match e.metadata() {
                Ok(m) if m.is_dir() => total += dir_size(&p),
                Ok(m) => total += m.len(),
                Err(_) => {}
            }
        }
    }
    total
}

fn mib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

fn percentile(sorted: &[Duration], p: f64) -> Duration {
    sorted[((sorted.len() as f64 - 1.0) * p) as usize]
}

fn bench<S: Store>(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
    let t = Instant::now();
    let mut store = S::open(dir).expect("open");
    let open_new = t.elapsed();
    store.put_value("schema", "1").unwrap();

    // 100k messages, 10 channels, batches of 100 messages of one channel, one durable commit each.
    let mut rng = data::Rng(0x9E3779B97F4A7C15);
    let mut ids_mid = String::new();
    let mut raw_bytes = 0usize;
    let t = Instant::now();
    let total = 100_000usize;
    let mut written = 0usize;
    let mut ts = 1_700_000_000_000u64;
    let mut batch_no = 0usize;
    while written < total {
        let channel = channel_id(batch_no % CHANNELS);
        let mut batch = Vec::with_capacity(100);
        for _ in 0..100 {
            ts += 1;
            let m = data::message(&mut rng, ts);
            raw_bytes += m.text.len();
            batch.push(m);
        }
        if batch_no == (total / 100) / 2 {
            ids_mid = batch[0].id.clone();
        }
        store.append(&channel, &batch, true).unwrap();
        written += batch.len();
        batch_no += 1;
    }
    store.sync().unwrap();
    let write_time = t.elapsed();

    let busiest = channel_id(0);
    let t = Instant::now();
    for _ in 0..200 {
        assert_eq!(store.last(&busiest, 50).unwrap().len(), 50);
    }
    let last50 = t.elapsed() / 200;
    // `ids_mid` belongs to channel `(total/100/2) % CHANNELS`.
    let mid_channel = channel_id(((total / 100) / 2) % CHANNELS);
    let t = Instant::now();
    for _ in 0..200 {
        assert_eq!(store.after(&mid_channel, &ids_mid, 100).unwrap().len(), 100);
    }
    let after100 = t.elapsed() / 200;
    let t = Instant::now();
    let count = store.count(&busiest).unwrap();
    let count_time = t.elapsed();
    let t = Instant::now();
    let rare = store.search("zzzzzz", 100).unwrap();
    let search_none = t.elapsed();
    let t = Instant::now();
    let common = store.search("sandbox policy", 100).unwrap();
    let search_common = t.elapsed();
    assert_eq!(store.get_value("schema").unwrap().as_deref(), Some("1"));
    drop(store);
    let size = dir_size(dir);

    let t = Instant::now();
    let store = S::open(dir).expect("reopen");
    let reopen = t.elapsed();
    assert_eq!(store.count(&busiest).unwrap(), count);
    drop(store);

    println!("| {} | {:.0} ms | {:.2} s ({:.0} msg/s) | {:.1} MiB (text {:.1} MiB) | {:.0} µs | {:.0} µs | {:.1} ms ({} msgs) | {:.0} ms (0 of {}) | {:.0} ms ({} found) | {:.0} ms |",
        S::NAME,
        open_new.as_secs_f64() * 1e3,
        write_time.as_secs_f64(), total as f64 / write_time.as_secs_f64(),
        mib(size), mib(raw_bytes as u64),
        last50.as_secs_f64() * 1e6, after100.as_secs_f64() * 1e6,
        count_time.as_secs_f64() * 1e3, count,
        search_none.as_secs_f64() * 1e3, total,
        search_common.as_secs_f64() * 1e3, common,
        reopen.as_secs_f64() * 1e3,
    );
    let _ = rare;
}

fn latency<S: Store>(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
    let mut store = S::open(dir).expect("open");
    let mut rng = data::Rng(42);
    let channel = channel_id(0);
    let mut times = Vec::new();
    let mut ts = 1_700_000_000_000u64;
    for _ in 0..2000 {
        ts += 1;
        let pair = [data::message(&mut rng, ts), data::message(&mut rng, ts + 1)];
        let t = Instant::now();
        store.append(&channel, &pair, true).unwrap();
        times.push(t.elapsed());
    }
    times.sort();
    println!(
        "| {} | {:.2} ms | {:.2} ms | {:.2} ms | {:.2} ms |",
        S::NAME,
        percentile(&times, 0.5).as_secs_f64() * 1e3,
        percentile(&times, 0.95).as_secs_f64() * 1e3,
        percentile(&times, 0.99).as_secs_f64() * 1e3,
        times.last().unwrap().as_secs_f64() * 1e3,
    );
}

/// The child of `crash`: one durable commit per turn, then the ids on the ack file.
fn writer<S: Store>(dir: &Path, ack: &Path, seed: u64) {
    let mut store = S::open(dir).expect("open");
    let mut ack = std::fs::OpenOptions::new().create(true).append(true).open(ack).unwrap();
    let mut rng = data::Rng(seed);
    let channel = channel_id(0);
    let mut ts = 1_700_000_000_000u64 + seed * 1_000_000;
    loop {
        ts += 2;
        let pair = [data::message(&mut rng, ts), data::message(&mut rng, ts + 1)];
        store.append(&channel, &pair, true).unwrap();
        writeln!(ack, "{} {}", pair[0].id, pair[1].id).unwrap();
    }
}

fn all_ids<S: Store>(store: &S, channel: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut after = String::new();
    loop {
        let chunk: Vec<Message> = store.after(channel, &after, 5000).unwrap();
        if chunk.is_empty() {
            return ids;
        }
        after = chunk.last().unwrap().id.clone();
        ids.extend(chunk.into_iter().map(|m| m.id));
    }
}

fn crash<S: Store>(dir: &Path, backend: &str) {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).unwrap();
    let ack_path = dir.join("acked.txt");
    let data_dir = dir.join("db");
    let exe = std::env::current_exe().unwrap();
    let rounds = 20;
    let mut acked_total = 0usize;
    let mut missing_total = 0usize;
    let mut worst_reopen = Duration::ZERO;
    let mut rng = data::Rng(2024);
    let mut failures = Vec::new();
    for round in 0..rounds {
        let mut child = Command::new(&exe)
            .args(["writer", backend, data_dir.to_str().unwrap(), ack_path.to_str().unwrap(), &(round + 1).to_string()])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(80 + rng.next() % 500));
        child.kill().unwrap(); // SIGKILL
        child.wait().unwrap();

        let t = Instant::now();
        let store = match S::open(&data_dir) {
            Ok(s) => s,
            Err(e) => {
                failures.push(format!("round {round}: reopen failed: {e}"));
                break;
            }
        };
        worst_reopen = worst_reopen.max(t.elapsed());
        let present: std::collections::HashSet<String> = all_ids(&store, &channel_id(0)).into_iter().collect();
        let acked = std::fs::read_to_string(&ack_path).unwrap();
        let mut acked_ids = 0;
        let mut missing = 0;
        // Only complete lines count: the kill can cut the last write of the ack file.
        for line in acked.lines().filter(|l| l.len() == 53) {
            for id in line.split(' ') {
                acked_ids += 1;
                if !present.contains(id) {
                    missing += 1;
                }
            }
        }
        acked_total = acked_ids;
        missing_total = missing;
        if missing > 0 {
            failures.push(format!("round {round}: {missing} acknowledged messages missing"));
            break;
        }
    }
    println!(
        "| {} | {} | {} | {} | {:.0} ms | {} |",
        S::NAME,
        rounds,
        acked_total,
        missing_total,
        worst_reopen.as_secs_f64() * 1e3,
        if failures.is_empty() { "none".to_string() } else { failures.join("; ") }
    );
}

fn hold<S: Store>(dir: &Path) {
    let _store = S::open(dir).expect("holder open");
    println!("ready");
    std::io::stdout().flush().unwrap();
    std::thread::sleep(Duration::from_secs(30));
}

fn lock<S: Store>(dir: &Path, backend: &str) {
    let _ = std::fs::remove_dir_all(dir);
    {
        let mut s = S::open(dir).unwrap();
        s.put_value("schema", "1").unwrap();
    }
    let exe = std::env::current_exe().unwrap();
    let mut holder = Command::new(&exe)
        .args(["hold", backend, dir.to_str().unwrap()])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(holder.stdout.as_mut().unwrap()).read_line(&mut line).unwrap();
    assert_eq!(line.trim(), "ready");
    let t = Instant::now();
    let second = S::open(dir);
    let took = t.elapsed();
    let outcome = match &second {
        Ok(_) => "opened (shared access)".to_string(),
        Err(OpenError::Locked(m)) => format!("refused as locked: `{}`", m.chars().take(60).collect::<String>()),
        Err(OpenError::Other(m)) => format!("refused, not recognised as a lock: `{}`", m.chars().take(80).collect::<String>()),
    };
    drop(second);
    holder.kill().unwrap();
    holder.wait().unwrap();
    let t = Instant::now();
    let after = S::open(dir);
    let after_text = match after {
        Ok(s) => format!("reopens in {:.0} ms, value kept: {}", t.elapsed().as_secs_f64() * 1e3, s.get_value("schema").unwrap().is_some()),
        Err(e) => format!("does not reopen: {e}"),
    };
    println!("| {} | {} | {:.0} ms | {} |", S::NAME, outcome, took.as_secs_f64() * 1e3, after_text);
}

macro_rules! dispatch {
    ($backend:expr, $f:ident ( $($arg:expr),* )) => {
        match $backend {
            #[cfg(feature = "redb")]
            "redb" => $f::<store_probe::backends::redb_store::RedbStore>($($arg),*),
            #[cfg(feature = "fjall")]
            "fjall" => $f::<store_probe::backends::fjall_store::FjallStore>($($arg),*),
            #[cfg(feature = "sqlite")]
            "sqlite" => $f::<store_probe::backends::sqlite_store::SqliteStore>($($arg),*),
            other => panic!("backend `{other}` unknown or not compiled in"),
        }
    };
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, backend, dir) = (args.get(0).map(String::as_str), args.get(1).map(String::as_str), args.get(2));
    let (Some(cmd), Some(backend), Some(dir)) = (cmd, backend, dir) else {
        eprintln!("usage: store-probe <bench|latency|crash|lock> <redb|fjall|sqlite> <dir>");
        std::process::exit(2);
    };
    let dir = PathBuf::from(dir);
    match cmd {
        "bench" => dispatch!(backend, bench(&dir)),
        "latency" => dispatch!(backend, latency(&dir)),
        "crash" => dispatch!(backend, crash(&dir, backend)),
        "lock" => dispatch!(backend, lock(&dir, backend)),
        "hold" => dispatch!(backend, hold(&dir)),
        "writer" => {
            let ack = PathBuf::from(&args[3]);
            let seed: u64 = args[4].parse().unwrap();
            dispatch!(backend, writer(&dir, &ack, seed))
        }
        other => panic!("unknown command {other}"),
    }
}
