use super::*;
use serde_json::json;
use std::os::unix::process::ExitStatusExt;
use tungstenite::protocol::Role;

fn paper(value: Value) -> Paper {
    serde_json::from_value(value).unwrap()
}

fn candidate() -> Candidate {
    Candidate {
        task: Task::Review,
        event_id: "review:paper-1:pending".into(),
        id: "paper-1".into(),
    }
}

#[test]
fn http_is_opt_in_and_cannot_change_an_acknowledgement() {
    let watch = ["--state-dir", "/private/watch", "--task", "proof"];
    let parse = |args: &[&str]| Config::parse(args.iter().map(|arg| (*arg).to_owned()));
    assert!(parse(&[&watch[..], &["--http", "--once"]].concat()).is_ok());
    assert!(parse(&["--state-dir", "/private/watch", "--ack", "e", "--http"]).is_err());
}

#[test]
fn session_only_sends_an_optional_family_and_staging_is_public_proof_only() {
    let parse = |extra: &[&str]| {
        Config::parse(
            ["--state-dir", "/private/watch", "--task", "proof"]
                .into_iter()
                .chain(extra.iter().copied())
                .map(str::to_owned),
        )
    };
    assert!(parse(&["--session"]).is_ok());
    assert!(parse(&["--session", "--staging", "--family", "gpt"]).is_ok());
    for options in [
        vec!["--session", "--family", "private-model-id"],
        vec!["--session", "--once"],
        vec!["--session", "--http"],
        vec!["--session", "--staging", "--nyxid-subject", "private"],
        vec!["--session", "--staging", "--task", "review"],
        vec!["--family", "gpt"],
        vec!["--staging"],
    ] {
        assert!(parse(&options).is_err(), "{options:?}");
    }
}

fn feed(frames: impl IntoIterator<Item = Message>) -> WebSocket<io::Cursor<Vec<u8>>> {
    let mut server = WebSocket::from_raw_socket(io::Cursor::new(Vec::new()), Role::Server, None);
    for frame in frames {
        server.send(frame).unwrap();
    }
    let mut wire = server.into_inner();
    wire.set_position(0);
    WebSocket::from_raw_socket(wire, Role::Client, None)
}

fn snapshot(papers: Value, problems: Value) -> Message {
    Message::text(json!({"type":"research", "papers":papers, "problems":problems}).to_string())
}

fn proof_watch() -> Config {
    Config::parse(["--state-dir", "/private/watch", "--task", "proof"].map(str::to_owned)).unwrap()
}

fn output(data: Value) -> io::Result<Output> {
    Ok(Output {
        status: std::process::ExitStatus::from_raw(0),
        stdout: serde_json::to_vec(&data).unwrap(),
        stderr: Vec::new(),
    })
}

#[test]
fn waits_on_the_same_socket_for_an_unseen_proof_without_any_external_read() {
    let mut history = History::default();
    history.seen.insert("proof:L4H-1".into());
    let frame = |id| {
        snapshot(
            json!([{"id":"private-review-not-selected", "status":"pending"}]),
            json!([{"problemId":id,"status":"unproved"}]),
        )
    };
    let frames = [
        frame("L4H-1"),
        frame("L4H-1"),
        Message::Ping(vec![1].into()),
        frame("L4H-2"),
    ];
    let event = wait_for_event(
        &proof_watch(),
        &history,
        || Ok(feed(frames)),
        &mut |_| panic!("unexpected command"),
        Instant::now,
    )
    .unwrap()
    .unwrap();
    assert_eq!(event.event_id, "proof:L4H-2");
}

#[test]
fn once_uses_the_first_complete_snapshot_even_if_empty() {
    let config = Config {
        once: true,
        ..proof_watch()
    };
    let frames = [
        Message::Ping(Default::default()),
        snapshot(json!([]), json!([])),
    ];
    assert_eq!(
        wait_for_event(
            &config,
            &History::default(),
            || Ok(feed(frames)),
            &mut |_| panic!("unexpected command"),
            Instant::now
        )
        .unwrap(),
        None
    );
}

#[test]
fn default_recovers_from_transport_failures_and_http_skips_the_socket() {
    for (http, frames) in [
        (true, None),
        (false, None),
        (false, Some(vec![])),
        (false, Some(vec![Message::text("invalid")])),
        (
            false,
            Some(vec![Message::text(r#"{"type":"unavailable"}"#)]),
        ),
        (
            false,
            Some(vec![Message::text(r#"{"type":"research","papers":[]}"#)]),
        ),
        (
            false,
            Some(vec![snapshot(json!([]), json!([])), Message::Close(None)]),
        ),
    ] {
        let config = Config {
            http,
            ..proof_watch()
        };
        let mut calls = 0;
        let candidate = wait_for_event(
            &config,
            &History::default(),
            || {
                assert!(!http);
                Ok(feed(
                    frames
                        .ok_or(io::ErrorKind::TimedOut)
                        .map_err(io::Error::from)?,
                ))
            },
            &mut |command| {
                calls += 1;
                assert_eq!(command.get_program(), "curl");
                assert_eq!(
                    command.get_args().last().unwrap(),
                    "https://lean4human.org/api/v1/problems?status=unproved&limit=50"
                );
                output(json!({"problems":[{"problemId":"L4H-3", "status":"unproved"}]}))
            },
            Instant::now,
        )
        .unwrap()
        .unwrap();
        assert_eq!(calls, 1);
        assert_eq!(candidate.event_id, "proof:L4H-3");
    }
}

fn review_watch() -> Config {
    Config {
        tasks: BTreeSet::from([Task::Review]),
        service: Some("service-1".into()),
        subject: Some("subject-1".into()),
        ..Config::default()
    }
}

#[test]
fn rechecks_personal_activity_on_heartbeat_without_a_public_change() {
    let public = snapshot(json!([{"id":"paper-1","status":"pending"}]), json!([]));
    let frames = [public.clone(), public, Message::Ping(Default::default())];
    let start = Instant::now();
    let mut ticks = [
        start,
        start,
        start + INTERVAL - Duration::from_secs(1),
        start + INTERVAL,
    ]
    .into_iter();
    let mut expected = [
        (
            "api/v1/me",
            json!({"serviceId":"service-1","subject":"subject-1"}),
        ),
        (
            "api/v1/account/agent-activity",
            json!({"papers":[{"id":"active","status":"pending","assignment":{}}]}),
        ),
        (
            "api/v1/me",
            json!({"serviceId":"service-1","subject":"subject-1"}),
        ),
        ("api/v1/account/agent-activity", json!({"papers":[]})),
    ]
    .into_iter();
    let event = wait_for_event(
        &review_watch(),
        &History::default(),
        || Ok(feed(frames)),
        &mut |command| {
            let (path, response) = expected.next().unwrap();
            assert_eq!(command.get_program(), "nyxid");
            assert_eq!(command.get_args().nth(3).unwrap(), path);
            output(response)
        },
        || ticks.next().unwrap(),
    )
    .unwrap();
    assert_eq!(event, Some(candidate()));
    assert!(expected.next().is_none());
}

#[test]
fn wrong_account_is_not_a_transport_failure() {
    let config = Config {
        once: true,
        ..review_watch()
    };
    let frame = snapshot(json!([{"id":"paper-1","status":"pending"}]), json!([]));
    let mut calls = 0;
    let error = wait_for_event(
        &config,
        &History::default(),
        || Ok(feed([frame])),
        &mut |command| {
            calls += 1;
            assert_eq!(command.get_program(), "nyxid");
            output(json!({"serviceId":"service-1", "subject":"other-user"}))
        },
        Instant::now,
    )
    .unwrap_err();
    assert_eq!(calls, 1);
    assert!(error.to_string().contains("comparison"));
}

#[test]
fn public_review_excludes_own_and_reviewed_versions() {
    let public = ["mine", "done", "new-paper", "invalid/id"]
        .into_iter()
        .map(|id| paper(json!({"id": id, "status": "pending"})))
        .collect::<Vec<_>>();
    let private = vec![
        paper(json!({"id": "mine", "status": "pending", "submission": {}})),
        paper(json!({"id": "done", "status": "pending", "review": {}})),
    ];
    let tasks = paper_candidates(&public, private);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].id, "new-paper");
}

#[test]
fn active_assignment_holds_review_dispatch() {
    let public = vec![paper(json!({"id": "new", "status": "pending"}))];
    let activity = vec![paper(
        json!({"id": "current", "status": "pending", "assignment": {}}),
    )];
    assert!(paper_candidates(&public, activity).is_empty());
}

#[test]
fn cursor_walk_preserves_empty_and_repeated_cursor_semantics() {
    let mut visited = Vec::new();
    let rows = papers(|cursor| {
        visited.push(cursor.map(str::to_owned));
        Ok(match cursor {
            None => json!({"papers": [], "nextCursor": "page-2"}),
            Some("page-2") => json!({"papers": [{"id": "new", "status": "pending"}]}),
            _ => unreachable!(),
        })
    })
    .unwrap();
    assert_eq!(visited, [None, Some("page-2".into())]);
    assert_eq!(rows[0].id, "new");
    let error = papers(|_| Ok(json!({"papers": [], "nextCursor": "again"}))).unwrap_err();
    assert!(error.to_string().contains("repeated"));
}

#[test]
fn production_review_reads_only_on_the_verified_route() {
    let config = Config::parse(
        [
            "--task",
            "review",
            "--state-dir",
            "/watch-state",
            "--nyxid-slug",
            "lean4human-personal-review",
            "--nyxid-service",
            "service-1",
            "--nyxid-subject",
            "subject-1",
        ]
        .map(str::to_owned),
    )
    .unwrap();
    let mut expected = [
        (
            "nyxid",
            "api/v1/me",
            json!({"serviceId": "service-1", "subject": "subject-1"}),
        ),
        (
            "nyxid",
            "api/v1/account/agent-activity",
            json!({"papers": []}),
        ),
        (
            "curl",
            "https://lean4human.org/api/v1/papers?status=adjudicating",
            json!({"papers": []}),
        ),
        (
            "curl",
            "https://lean4human.org/api/v1/papers?status=pending",
            json!({"papers": [{"id": "paper-1", "status": "pending"}]}),
        ),
    ]
    .into_iter();
    let events = review(&config, &mut |command| {
        let (program, path, response) = expected.next().unwrap();
        assert_eq!(command.get_program(), program);
        let args: Vec<_> = command.get_args().collect();
        if program == "nyxid" {
            assert_eq!(
                args,
                [
                    "proxy",
                    "request",
                    "lean4human-personal-review",
                    path,
                    "--method",
                    "GET",
                    "--via-service",
                    "service-1",
                    "--output",
                    "json"
                ],
            );
        } else {
            assert_eq!(
                args,
                [
                    "--disable",
                    "--fail",
                    "--silent",
                    "--show-error",
                    "--max-time",
                    "20",
                    "--proto",
                    "=https",
                    path
                ],
            );
        }
        Ok(Output {
            status: std::process::ExitStatus::from_raw(0),
            stdout: serde_json::to_vec(&response).unwrap(),
            stderr: Vec::new(),
        })
    })
    .unwrap();
    assert!(expected.next().is_none());
    assert_eq!(events, [candidate()]);

    let mut calls = 0;
    let error = review(&config, &mut |_| {
        calls += 1;
        Ok(Output {
            status: std::process::ExitStatus::from_raw(0),
            stdout: br#"{"serviceId":"other","subject":"subject-1"}"#.to_vec(),
            stderr: Vec::new(),
        })
    })
    .unwrap_err();
    assert_eq!(calls, 1);
    assert!(error.to_string().contains("comparison"));
}

#[test]
fn a_failed_read_preserves_its_exit_and_keeps_response_bytes_private() {
    let error = proofs(&mut |_| {
        Ok(Output {
            status: std::process::ExitStatus::from_raw(28 << 8),
            stdout: br#"{"problems":[]}"#.to_vec(),
            stderr: b"private diagnostics".to_vec(),
        })
    })
    .unwrap_err()
    .to_string();
    assert!(error.contains("public Lean4Human read"));
    assert!(error.contains("28"));
    assert!(!error.contains("private diagnostics"));
}

#[test]
fn finds_only_new_events_of_the_requested_kind() {
    let cfg = Config {
        tasks: BTreeSet::from([Task::Review]),
        ..Config::default()
    };
    let event = candidate();
    let fetch = |_: &Config, task: Task| {
        assert_eq!(task, Task::Review);
        Ok(vec![event.clone()])
    };
    let mut history = History::default();
    assert_eq!(
        find_event(&cfg, &history, fetch).unwrap(),
        Some(event.clone())
    );
    history.seen.insert(event.event_id.clone());
    assert_eq!(find_event(&cfg, &history, fetch).unwrap(), None);
}

#[test]
fn persists_the_event_until_its_exact_acknowledgment() {
    let dir = env::temp_dir().join(format!("lean4human-watch-{}-ack", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let event = candidate();
    let mut history = History {
        pending: Some(event.clone()),
        ..History::default()
    };
    save(&dir, &history).unwrap();
    let read = || {
        serde_json::from_reader::<_, History>(File::open(dir.join("events.json")).unwrap()).unwrap()
    };
    assert!(acknowledge(&dir, &mut history, "wrong").is_err());
    assert_eq!(read().pending, Some(event.clone()));
    acknowledge(&dir, &mut history, &event.event_id).unwrap();
    assert!(read().pending.is_none());
    assert!(read().seen.contains(&event.event_id));
    acknowledge(&dir, &mut history, &event.event_id).unwrap();
    fs::remove_file(dir.join("events.json")).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn session_socket() -> (
    WebSocket<std::os::unix::net::UnixStream>,
    WebSocket<std::os::unix::net::UnixStream>,
) {
    let (client, server) = std::os::unix::net::UnixStream::pair().unwrap();
    client.set_nonblocking(true).unwrap();
    server
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    (
        WebSocket::from_raw_socket(client, Role::Client, None),
        WebSocket::from_raw_socket(server, Role::Server, None),
    )
}

#[test]
fn session_keeps_work_alive_across_reconnect_and_acknowledges_the_exact_event() {
    use std::os::fd::AsRawFd;
    use std::os::unix::net::UnixStream;
    let dir = env::temp_dir().join(format!(
        "lean4human-watch-{}-continuous",
        std::process::id()
    ));
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let config = Config {
        session: true,
        state: dir.clone(),
        family: Some("claude".to_owned()),
        ..proof_watch()
    };
    let (input, mut control) = UnixStream::pair().unwrap();
    let (one, mut first) = session_socket();
    let (two, mut second) = session_socket();
    let frame = |id| {
        Message::text(
            json!({
                "type":"research", "presenceVersion":1, "papers":[],
                "problems":[{"problemId":id,"status":"unproved"}]
            })
            .to_string(),
        )
    };
    let read = |server: &mut WebSocket<UnixStream>| -> Value {
        serde_json::from_str(server.read().unwrap().to_text().unwrap()).unwrap()
    };
    let snapshot = || -> History {
        serde_json::from_reader(File::open(dir.join("events.json")).unwrap()).unwrap()
    };
    let mut out = Vec::new();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let mut session =
                session::Session::new(&config, History::default(), input, &mut out).unwrap();
            for (socket, stopped) in [(one, false), (two, true)] {
                let fd = socket.get_ref().as_raw_fd();
                assert_eq!(
                    session
                        .connected(socket, fd, &mut |_| panic!("external call"))
                        .unwrap(),
                    stopped
                );
            }
        });
        first.send(frame("L4H-1")).unwrap();
        let mut report = read(&mut first);
        let id = report["session"].as_str().unwrap();
        assert_eq!(id.len(), 36);
        assert_eq!(&id[14..15], "4");
        assert!(matches!(&id[19..20], "8" | "9" | "a" | "b"));
        assert_eq!(
            report,
            json!({"type":"presence", "state":"waiting","family":"claude","session":id})
        );
        report["state"] = json!("working");
        assert_eq!(read(&mut first), report);
        assert_eq!(snapshot().pending.unwrap().id, "L4H-1");
        first.send(Message::Ping(vec![3].into())).unwrap();
        assert_eq!(first.read().unwrap(), Message::Pong(vec![3].into()));
        first.close(None).unwrap();
        second.send(frame("L4H-2")).unwrap();
        assert_eq!(read(&mut second), report);
        control.write_all(b"ack proof:L4H-1\n").unwrap();
        report["state"] = json!("waiting");
        assert_eq!(read(&mut second), report);
        report["state"] = json!("working");
        assert_eq!(read(&mut second), report);
        control.write_all(b"ack proof:L4H-1\nstop\n").unwrap();
        assert!(matches!(second.read().unwrap(), Message::Close(_)));
        worker.join().unwrap();
    });
    let persisted = snapshot();
    assert!(persisted.seen.contains("proof:L4H-1"));
    assert_eq!(persisted.pending.as_ref().unwrap().id, "L4H-2");
    let events = String::from_utf8(out).unwrap();
    let mut lines = events.lines();
    let mut replay = Vec::new();
    session::Session::new(&config, persisted, io::stdin(), &mut replay).unwrap();
    assert!(lines.next().unwrap().contains("proof:L4H-1"));
    assert_eq!(
        lines.next().unwrap(),
        String::from_utf8(replay).unwrap().trim()
    );
    assert_eq!(lines.next(), None);
    fs::remove_file(dir.join("events.json")).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn legacy_snapshots_receive_no_presence_and_eof_releases_the_socket() {
    use std::os::fd::AsRawFd;
    let config = proof_watch();
    let (input, control) = std::os::unix::net::UnixStream::pair().unwrap();
    drop(control);
    let mut session =
        session::Session::new(&config, History::default(), input, Vec::new()).unwrap();
    let (socket, mut server) = session_socket();
    server.send(snapshot(json!([]), json!([]))).unwrap();
    let fd = socket.get_ref().as_raw_fd();
    assert!(session
        .connected(socket, fd, &mut |_| panic!("external call"))
        .unwrap());
    assert!(matches!(server.read().unwrap(), Message::Close(_)));
}
