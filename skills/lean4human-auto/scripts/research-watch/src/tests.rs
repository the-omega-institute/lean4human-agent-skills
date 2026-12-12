use super::*;
use serde_json::json;
use std::os::unix::process::ExitStatusExt;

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
fn identifier_and_option_boundaries() {
    for b in 0..=u8::MAX {
        assert_eq!(policy::id_byte(b), b.is_ascii_alphanumeric() || b == b'-');
    }
    assert!(valid_id(&"A-9z".repeat(40)));
    for bad in ["", "abc_", "../", "é", &"a".repeat(161)] {
        assert!(!valid_id(bad));
    }
    let parse = |extra: &[&str]| {
        Config::parse(
            ["--state-dir", "/state"]
                .iter()
                .chain(extra)
                .map(|s| s.to_string()),
        )
    };
    assert!(parse(&["--ack", "event"]).is_ok());
    assert!(parse(&["--ack", "event", "--once"]).is_err());
    assert!(parse(&["--task", "review", "--nyxid-service", "s"]).is_err());
    assert!(parse(&["--task", "proof"]).is_ok());
}

#[test]
fn proof_queue_requires_an_open_problem_and_a_valid_prefixed_id() {
    let rows = proofs(&mut |_| {
        Ok(Output {
            status: std::process::ExitStatus::from_raw(0),
            stdout: serde_json::to_vec(&json!({"problems":[
                {"problemId":"L4H-a","status":"proved"},
                {"problemId":"L4H-b","status":"unproved"},
                {"problemId":"bad","status":"unproved"},
                {"problemId":"L4H-c/d","status":"unproved"}
            ]}))
            .unwrap(),
            stderr: vec![],
        })
    })
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].event_id, "proof:L4H-b");
}

#[test]
fn public_review_excludes_own_and_reviewed_versions() {
    let public = ["mine", "done", "new-paper", "invalid/id"]
        .into_iter()
        .map(|id| paper(json!({"id": id, "status": "pending"})))
        .collect();
    let private = vec![
        paper(json!({"id": "mine", "status": "pending", "submission": {}})),
        paper(json!({"id": "done", "status": "pending", "review": {}})),
    ];
    let tasks = paper_candidates(public, private);
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].id, "new-paper");
}

#[test]
fn active_assignment_holds_review_dispatch() {
    let public = vec![paper(json!({"id": "new", "status": "pending"}))];
    let activity = vec![paper(
        json!({"id": "current", "status": "pending", "assignment": {}}),
    )];
    assert!(paper_candidates(public, activity).is_empty());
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
