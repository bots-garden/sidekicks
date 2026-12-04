use yaml_probe::edit::{AgentEntry, append_agent};
fn main() {
    let file = std::env::args().nth(1).unwrap();
    let content = std::fs::read_to_string(&file).unwrap();
    let entry = AgentEntry {
        name: "antigravity".into(),
        title: Some("Antigravity 🚀".into()),
        icon: Some("🚀".into()),
        command: "sbx".into(),
        args: vec![
            "exec".into(),
            "-i".into(),
            "antigravity".into(),
            "agy".into(),
            "acp".into(),
        ],
        sandbox: Some("antigravity".into()),
    };
    match append_agent(&content, &entry) {
        Ok(out) => print!("{out}"),
        Err(e) => eprintln!("ERROR: {e}"),
    }
}
