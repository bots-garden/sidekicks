//! The five checks of issue #19, against the fake agent (`src/bin/fake_agent.rs`).

use acp_probe::{Scenario, run};

const FAKE: &str = env!("CARGO_BIN_EXE_fake_agent");

#[tokio::test(flavor = "current_thread")]
async fn drives_the_whole_v1_lifecycle() {
    let report = run(FAKE, Scenario::Full)
        .await
        .expect("the scenario completes");
    eprintln!("{report:#?}");

    // initialize: v1, agent identity.
    assert_eq!(report.protocol_version, 1);
    assert_eq!(report.agent_name.as_deref(), Some("fake-agent"));

    // session/prompt with streaming; the unknown update kind did not break the turn.
    assert!(
        report.text().starts_with("Hello world"),
        "got {:?}",
        report.text()
    );
    assert_eq!(report.stop_reason.as_deref(), Some("EndTurn"));

    // session/request_permission.
    assert_eq!(report.permissions, vec!["bash: ls", "wait"]);
    assert!(report.text().contains("permission: Selected"));

    // Extension methods, both directions.
    assert_eq!(report.tool_calls, vec!["list_channels"]);
    assert_eq!(report.ping_ok, Some(true));

    // A turn ending with a JSON-RPC error is an error value, not a crash.
    assert!(report.error_turn.is_some());

    // session/cancel.
    assert_eq!(report.cancel_stop_reason.as_deref(), Some("Cancelled"));

    // Typed elicitation (a form), answered by the client.
    assert_eq!(report.elicitations, vec!["Your name?"]);
    assert!(
        report.text().contains("elicitation: Accept"),
        "{}",
        report.text()
    );

    // A request for a method nobody handles is answered with an error, not ignored.
    assert!(
        report.text().contains("Method not found"),
        "{}",
        report.text()
    );

    // `session/cancel` got through while a permission request was still open.
    let order = |name| report.events.iter().position(|e| *e == name).unwrap();
    assert!(
        order("turn-ended") < order("permission-answered"),
        "{:?}",
        report.events
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_v1_client_refuses_an_agent_answering_another_version() {
    // Checked against a hand-written agent (not the crate's agent side, which normalises).
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/odd_agent.py");
    let run_with = async |version: u16| {
        run(
            &format!("python3 {script} {version}"),
            Scenario::Smoke("hi".into()),
        )
        .await
    };

    let ok = run_with(1).await.expect("version 1 works");
    assert_eq!((ok.protocol_version, ok.text().as_str()), (1, "odd hello"));

    for version in [0_u16, 2, 3] {
        let error = run_with(version)
            .await
            .expect_err("another version is refused")
            .to_string();
        eprintln!("agent answered {version}: {error}");
        assert!(error.contains("ACP protocol version"), "{error}");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn we_can_start_the_process_ourselves_with_a_working_directory() {
    use agent_client_protocol::ByteStreams;
    use async_process::{Command, Stdio};

    let dir = std::env::temp_dir().join("acp-probe-cwd");
    std::fs::create_dir_all(&dir).unwrap();
    let mut child = Command::new(FAKE)
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let transport = ByteStreams::new(child.stdin.take().unwrap(), child.stdout.take().unwrap());
    let report = acp_probe::run_on(transport, Scenario::Cwd).await.unwrap();
    assert_eq!(
        std::fs::canonicalize(report.text()).unwrap(),
        std::fs::canonicalize(&dir).unwrap()
    );
}
