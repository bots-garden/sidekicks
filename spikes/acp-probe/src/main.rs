//! `acp-probe <agent command…>` runs `initialize`, `session/new` and one prompt against a real
//! ACP agent (set `PROMPT` to change the text, and `ACP_CWD` to name the folder sent in
//! `session/new`: for an agent in an `sbx` sandbox, its workspace) and prints what came back.

use acp_probe::{Scenario, run};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let command = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if command.is_empty() {
        eprintln!("usage: acp-probe <agent command…>   (PROMPT=\"…\" to change the prompt)");
        std::process::exit(2);
    }
    let prompt =
        std::env::var("PROMPT").unwrap_or_else(|_| "Say hello in one short sentence.".into());
    match run(&command, Scenario::Smoke(prompt)).await {
        Ok(report) => println!("{report:#?}\n--- answer ---\n{}", report.text()),
        Err(e) => {
            eprintln!("failed: {e}");
            std::process::exit(1);
        }
    }
}
