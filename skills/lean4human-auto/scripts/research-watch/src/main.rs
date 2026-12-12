mod policy;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const ORIGIN: &str = "https://lean4human.org";
const INTERVAL: Duration = Duration::from_secs(600);

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Task {
    Review,
    Proof,
}

impl Task {
    // verus-boundary 848bba47a53996182484498e40ccf3a7045027bdbba016b5b3ccf7c37ea1ac1e Dispatch the selected CLI operation to its network adapter.
    fn fetch(
        self,
        config: &Config,
        execute: &mut impl FnMut(&mut Command) -> io::Result<Output>,
    ) -> Result<Vec<Candidate>> {
        match self {
            Self::Review => review(config, execute),
            Self::Proof => proofs(execute),
        }
    }
}

#[derive(Debug, Default)]
struct Config {
    tasks: BTreeSet<Task>,
    state: PathBuf,
    slug: Option<String>,
    service: Option<String>,
    subject: Option<String>,
    once: bool,
    ack: Option<String>,
}

impl Config {
    // verus-boundary 9fd044cbc7352b4ccc6e5fe35531dc1166577f3fa5ac1720bff4463ead593992 Decode CLI arguments and report invalid option combinations to the caller.
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut config = Self::default();
        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| format!("{flag} requires a value"))
            };
            match flag.as_str() {
                "--task" => {
                    let task = match value()?.as_str() {
                        "review" => Task::Review,
                        "proof" => Task::Proof,
                        other => return Err(format!("unknown task {other}").into()),
                    };
                    config.tasks.insert(task);
                }
                "--state-dir" => config.state = value()?.into(),
                "--nyxid-slug" => {
                    let slug = value()?;
                    if !valid_id(&slug) || slug.starts_with('-') {
                        return Err("--nyxid-slug requires a valid service slug".into());
                    }
                    config.slug = Some(slug);
                }
                "--nyxid-service" => config.service = Some(value()?),
                "--nyxid-subject" => config.subject = Some(value()?),
                "--once" => config.once = true,
                "--ack" => config.ack = Some(value()?),
                _ => return Err(format!("unknown option {flag}").into()),
            }
        }
        if !config.state.is_absolute() {
            return Err("--state-dir requires an absolute path".into());
        }
        if config.ack.is_some() {
            if !policy::ack_only(
                !config.tasks.is_empty(),
                config.once,
                config.slug.is_some(),
                config.service.is_some(),
                config.subject.is_some(),
            ) {
                return Err("--ack is used with --state-dir alone".into());
            }
        } else {
            if config.tasks.is_empty() {
                return Err("select one or more --task values".into());
            }
            if config.tasks.contains(&Task::Review)
                && !config.service.as_deref().is_some_and(valid_id)
            {
                return Err("review requires a valid --nyxid-service ID".into());
            }
            if config.tasks.contains(&Task::Review)
                && !config.subject.as_deref().is_some_and(|id| !id.is_empty())
            {
                return Err("review requires --nyxid-subject".into());
            }
        }
        Ok(config)
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PaperPage {
    papers: Vec<Paper>,
    next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Paper {
    id: String,
    status: String,
    #[serde(default)]
    assignment: Option<Value>,
    #[serde(default)]
    review: Option<Value>,
    #[serde(default)]
    submission: Option<Value>,
}

#[derive(Deserialize)]
struct ProofPage {
    problems: Vec<Problem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Problem {
    problem_id: String,
    status: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
struct Candidate {
    task: Task,
    event_id: String,
    id: String,
}

#[derive(Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
struct History {
    pending: Option<Candidate>,
    seen: BTreeSet<String>,
}

// verus-boundary cc7a72623c7996f4691825f3273777e698ddbecc653cbe342e3567b9c0083d7d Translate public and account API rows into review events using the eligibility policy.
fn paper_candidates(public: Vec<Paper>, activity: Vec<Paper>) -> Vec<Candidate> {
    // The site issues at most one independent assignment to this account.
    // The client handling it owns the original claim receipt and report.
    if activity.iter().any(|paper| paper.assignment.is_some()) {
        return Vec::new();
    }
    let visited: BTreeSet<_> = activity
        .into_iter()
        .filter(|paper| paper.submission.is_some() || paper.review.is_some())
        .map(|paper| paper.id)
        .collect();
    public
        .into_iter()
        .filter(|p| {
            policy::review_candidate(
                valid_id(&p.id),
                p.status == "pending",
                p.status == "adjudicating",
                visited.contains(&p.id),
            )
        })
        .map(|p| Candidate {
            task: Task::Review,
            event_id: format!("review:{}:{}", p.id, p.status),
            id: p.id,
        })
        .collect()
}

// verus-boundary d3326159f41971ce975f144896e6dd00def83c06e0fec7c9c738855711a5c536 Decode identifier bytes and pass length and alphabet facts to the policy.
fn valid_id(id: &str) -> bool {
    policy::valid_id(id.len(), id.bytes().take(160).all(policy::id_byte))
}

// verus-boundary f00b1f85c61d6efd295df33a7ce026d8c61a559a95a35b02761e359f4bb450fe Build a public HTTPS request and invoke curl.
fn public_json(
    path: &str,
    execute: &mut impl FnMut(&mut Command) -> io::Result<Output>,
) -> Result<Value> {
    let url = format!("{ORIGIN}{path}");
    read_json(
        Command::new("curl").args([
            "--disable",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "20",
            "--proto",
            "=https",
            &url,
        ]),
        "public Lean4Human read",
        execute,
    )
}

// verus-boundary e270672e2902fac27192b9fe10c50c4fabd15204e3a9d44a8a7cdc87f15843f8 Forward the account request through the user's configured proxy.
fn personal_json(
    config: &Config,
    path: &str,
    execute: &mut impl FnMut(&mut Command) -> io::Result<Output>,
) -> Result<Value> {
    let service = config.service.as_deref().ok_or("missing NyxID service")?;
    read_json(
        Command::new("nyxid")
            .env("NYXID_NO_UPDATE_CHECK", "1")
            .args([
                "proxy",
                "request",
                config.slug.as_deref().unwrap_or("lean4human"),
                path,
                "--method",
                "GET",
                "--via-service",
                service,
                "--output",
                "json",
            ]),
        "personal Lean4Human read",
        execute,
    )
}

// verus-boundary 837e8524d552bf9ec4feed2cd7ffe71e79c95e831b5ec9f57286e0beeb192215 Read a subprocess exit status and decode its JSON stdout.
fn read_json(
    command: &mut Command,
    operation: &str,
    execute: &mut impl FnMut(&mut Command) -> io::Result<Output>,
) -> Result<Value> {
    let out = execute(command.stdin(Stdio::null())).map_err(|error| {
        format!(
            "{operation}: could not run {:?}: {error}",
            command.get_program()
        )
    })?;
    if !out.status.success() {
        return Err(format!("{operation} failed with {}", out.status).into());
    }
    serde_json::from_slice(&out.stdout)
        .map_err(|error| format!("{operation}: invalid JSON: {error}").into())
}

// verus-boundary a3fbaad9c0bb5b78962a19e018bb8ff348bdbccc69f19eb1a0395c0b53370975 Traverse API pages and reject malformed or repeated cursors.
fn papers(mut fetch: impl FnMut(Option<&str>) -> Result<Value>) -> Result<Vec<Paper>> {
    let mut rows = Vec::new();
    let mut used = BTreeSet::new();
    let mut cursor = None;
    loop {
        let page: PaperPage = serde_json::from_value(fetch(cursor.as_deref())?)?;
        rows.extend(page.papers);
        match page.next_cursor {
            Some(next) if valid_id(&next) && used.insert(next.clone()) => cursor = Some(next),
            Some(_) => return Err("invalid or repeated paper cursor".into()),
            None => return Ok(rows),
        }
    }
}

// verus-boundary c84b1abb566b7609b080993acdea4e05919a1fd8a69ef36488f77deef7fc6f26 Read the account identity and paper lists over the verified service route.
fn review(
    config: &Config,
    execute: &mut impl FnMut(&mut Command) -> io::Result<Output>,
) -> Result<Vec<Candidate>> {
    let identity = personal_json(config, "api/v1/me", execute)?;
    if !policy::verified_route(
        identity["subject"].as_str() == config.subject.as_deref(),
        identity["serviceId"].as_str() == config.service.as_deref(),
    ) {
        return Err("existing NyxID connection failed subject or service ID comparison".into());
    }
    let activity = papers(|before| {
        let mut path = "api/v1/account/agent-activity".to_owned();
        if let Some(before) = before {
            path.push_str(&format!("?before={before}"));
        }
        personal_json(config, &path, execute)
    })?;
    let mut available = Vec::new();
    for status in ["adjudicating", "pending"] {
        available.extend(papers(|before| {
            let mut path = format!("/api/v1/papers?status={status}");
            if let Some(before) = before {
                path.push_str(&format!("&before={before}"));
            }
            public_json(&path, execute)
        })?);
    }
    Ok(paper_candidates(available, activity))
}

// verus-boundary 21f610a6ac049f74b9d89c1f79e141346116c91f6736032d651b02dce4f00216 Translate the public problems response into eligible proof events.
fn proofs(execute: &mut impl FnMut(&mut Command) -> io::Result<Output>) -> Result<Vec<Candidate>> {
    let latest: ProofPage = serde_json::from_value(public_json(
        "/api/v1/problems?status=unproved&limit=50",
        execute,
    )?)?;
    Ok(latest
        .problems
        .into_iter()
        .filter(|p| {
            policy::proof_candidate(
                p.status == "unproved",
                p.problem_id.starts_with("L4H-"),
                valid_id(&p.problem_id),
            )
        })
        .map(|p| Candidate {
            task: Task::Proof,
            event_id: format!("proof:{}", p.problem_id),
            id: p.problem_id,
        })
        .collect())
}

// verus-boundary 8b15fa7f3460ee064e8dcc078ccd2f0fcec0eb8963780e08c926ee8480d29b5e Open a state file with private creation permissions.
fn private_file(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
}

// verus-boundary 55568bb34e75834e3b92f777dbb81131cdbb94f5d631cb166b0eab331ebc37ad Write, sync and atomically rename the serialized history.
fn save(dir: &Path, history: &History) -> Result<()> {
    let path = dir.join("events.json.next");
    let mut file = private_file(&path)?;
    file.set_len(0)?;
    serde_json::to_writer(&mut file, history)?;
    file.write_all(b"\n")?;
    file.sync_all()?;
    fs::rename(path, dir.join("events.json"))?;
    Ok(())
}

// verus-boundary 51312347749976a82bd7d96c8ad8ad6af52abbc85daa8f7d8bfa7ae12050232c Read task queues and emit network errors while applying dispatch policy.
fn find_event(
    config: &Config,
    history: &History,
    mut fetch: impl FnMut(&Config, Task) -> Result<Vec<Candidate>>,
) -> Result<Option<Candidate>> {
    let mut failure = None;
    for &task in &config.tasks {
        match fetch(config, task) {
            Ok(items) => {
                if let Some(event) = items.into_iter().find(|event| {
                    policy::should_dispatch(
                        config.tasks.contains(&event.task),
                        history.seen.contains(&event.event_id),
                    )
                }) {
                    return Ok(Some(event));
                }
            }
            Err(error) => {
                let reason = format!("{task:?} read failed: {error}");
                eprintln!("{reason}");
                failure = Some(reason);
            }
        }
    }
    match failure {
        Some(error) => Err(error.into()),
        None => Ok(None),
    }
}

// verus-boundary a1089d5e8ad8da5dbc95657b1bfc0b01ffe1d30fd8567fc206d98228aa3a71c8 Write one JSON event to stdout and flush it.
fn emit(event: &Candidate) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, event)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}

// verus-boundary 1f5d881d201cbdd19dd192cc4cd2db82672e810b4e0281f32b83d5905d37d8f2 Apply the acknowledgment decision to persistent event history.
fn acknowledge(dir: &Path, history: &mut History, event_id: &str) -> Result<()> {
    let pending = history
        .pending
        .as_ref()
        .map(|event| event.event_id.as_str());
    match policy::acknowledgment(history.seen.contains(event_id), pending == Some(event_id)) {
        policy::Ack::AlreadySeen => return Ok(()),
        policy::Ack::Reject => return Err("event ID does not match the pending event".into()),
        policy::Ack::Record => {}
    }
    history.seen.insert(event_id.to_owned());
    history.pending = None;
    save(dir, history)
}

// verus-boundary 7cce27eeade62b9333485b611e40920d47b10166b34a4cb77187ccb000ab93d4 Lock and read the state directory, then drive timed network reads and durable delivery.
fn run(config: &Config) -> Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&config.state)?;
    let lock = private_file(&config.state.join("coordinator.lock"))?;
    lock.try_lock()
        .map_err(|error| format!("state directory already in use: {error}"))?;
    let file = config.state.join("events.json");
    let mut history = match File::open(file) {
        Ok(file) => serde_json::from_reader(file)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => History::default(),
        Err(error) => return Err(error.into()),
    };
    if let Some(event_id) = &config.ack {
        return acknowledge(&config.state, &mut history, event_id);
    }
    if let Some(event) = &history.pending {
        if !config.tasks.contains(&event.task) {
            return Err("state directory has an event for a different task selection".into());
        }
        return emit(event);
    }
    loop {
        let started = Instant::now();
        match find_event(config, &history, |config, task| {
            task.fetch(config, &mut Command::output)
        }) {
            Ok(Some(event)) => {
                history.pending = Some(event.clone());
                save(&config.state, &history)?;
                return emit(&event);
            }
            Ok(None) if config.once => return Ok(()),
            Err(error) if config.once => return Err(error),
            Ok(None) | Err(_) => {}
        }
        thread::sleep(INTERVAL.saturating_sub(started.elapsed()));
    }
}

// verus-boundary d5d6037163862a773089a15da4306687ff08b604caf7ed48065d7408ae10fd70 Read process arguments and print help, version or watcher results.
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["--version"] {
        println!("lean4human-research-watch {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args == ["--help"] {
        println!(
            "lean4human-research-watch --task review|proof [--task ...] \
  --state-dir ABSOLUTE_PATH [--once] [--nyxid-slug SLUG --nyxid-service ID --nyxid-subject ID]\n\
  lean4human-research-watch --state-dir ABSOLUTE_PATH --ack EVENT_ID"
        );
        return Ok(());
    }
    run(&Config::parse(args)?)
}

#[cfg(test)]
mod tests;
