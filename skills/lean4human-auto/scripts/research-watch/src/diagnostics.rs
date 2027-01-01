//! Private snapshot and bounded lifecycle history. Only the business journal drives recovery.
use super::*;
use serde_json::json;
use std::fs::TryLockError;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Phase {
    Starting,
    Checking,
    Authorizing,
    Connecting,
    Subscribing,
    WebsocketReady,
    HttpReady,
    Disconnected,
    IdentityUnavailable,
    UpgradeFailed,
    SubscriptionFailed,
    ReadFailed,
    Superseded,
    Stopped,
    Finished,
    Failed,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Public,
    Interactive,
    Once,
    Wait,
}

#[derive(Debug, Serialize, Deserialize)]
struct Observation {
    phase: Phase,
    at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    upgrade: Option<Upgrade>,
    #[serde(skip_serializing_if = "Option::is_none")]
    access: Option<Access>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ReadStage {
    Profile,
    Ticket,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(super) struct Access {
    pub stage: ReadStage,
    pub reason: policy::AccessFailure,
}

// Never retain arbitrary error text, headers, ticket contents or response bodies.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Upgrade {
    HttpStatus(u16),
    Transport(Transport),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Transport {
    Dns,
    Tcp,
    Timeout,
    Refused,
    Tls,
    Io,
    Handshake,
}

impl From<io::Error> for Upgrade {
    // verus-boundary 132b794533282959c0de7e788127e826d3ecc4a9d9e4d064ffe1777853e2187e Extract a safe category from a socket error without the underlying system text.
    fn from(error: io::Error) -> Self {
        Self::Transport(match error.kind() {
            io::ErrorKind::ConnectionRefused => Transport::Refused,
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Transport::Timeout,
            _ => Transport::Io,
        })
    }
}

impl From<tungstenite::Error> for Upgrade {
    // verus-boundary 29b905cb414de37e142a81d273ac0e5b5006a9178333a501a5a437e50ec6981c Extract the response status or transport class at the WebSocket library boundary.
    fn from(error: tungstenite::Error) -> Self {
        match error {
            tungstenite::Error::Http(response) => Self::HttpStatus(response.status().as_u16()),
            tungstenite::Error::Io(error) => error.into(),
            tungstenite::Error::Tls(_) => Self::Transport(Transport::Tls),
            _ => Self::Transport(Transport::Handshake),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum DisconnectKind {
    PeerClose,
    IdleTimeout,
    TransportError,
    Unknown,
}

#[derive(Debug, Serialize, Deserialize)]
struct Disconnect {
    at: u64,
    kind: DisconnectKind,
    duration_secs: u64,
    recovered_at: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum HourlyOutcome {
    AuthUnavailable,
    LookupFailed,
    NoNewNotice,
    Notified,
}

#[derive(Debug, Serialize, Deserialize)]
struct HourlyCheck {
    at: u64,
    outcome: HourlyOutcome,
    skills: Option<[u64; 3]>,
    watcher: Option<[u64; 3]>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Run {
    mode: Mode,
    staging: bool,
    tasks: BTreeSet<Task>,
    ready_expected: bool,
    phase: Phase,
    at: u64,
    started_at: u64,
    last_ready: Option<Observation>,
    last_failure: Option<Observation>,
    last_disconnect: Option<Disconnect>,
    last_hourly: Option<HourlyCheck>,
}

#[derive(Debug)]
pub(super) struct Monitor {
    run: Run,
    snapshot: Option<File>,
    log_day: Option<u64>,
}

impl Monitor {
    // verus-boundary d65a5f58a263ee93f10a203018cb46cb41701828200438b8a16e4724f7d442ac Rotate private UTC log files and append one allowlisted lifecycle record.
    fn append(
        &mut self,
        dir: &Path,
        at: u64,
        phase: Phase,
        disconnect: Option<(DisconnectKind, u64)>,
    ) -> io::Result<()> {
        let day = at / 86_400;
        if self.log_day != Some(day) {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let name = entry.file_name();
                let Some(old) = name
                    .to_str()
                    .and_then(|n| n.strip_prefix("watch-"))
                    .and_then(|n| n.strip_suffix(".jsonl"))
                    .and_then(|n| n.parse::<u64>().ok())
                else {
                    continue;
                };
                if policy::expired_log(old, day)
                    && name == format!("watch-{old}.jsonl").as_str()
                    && entry.file_type()?.is_file()
                {
                    fs::remove_file(entry.path())?;
                }
            }
            self.log_day = Some(day);
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(dir.join(format!("watch-{day}.jsonl")))?;
        let meta = file.metadata()?;
        if !meta.is_file() || meta.nlink() != 1 || meta.permissions().mode() & 0o777 != 0o600 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let mut row = json!({"at":at, "phase":phase});
        if let Some(upgrade) = self
            .run
            .last_failure
            .as_ref()
            .filter(|f| f.phase == phase)
            .and_then(|f| f.upgrade)
        {
            row["upgrade"] = json!(upgrade);
        }
        if let Some((kind, duration)) = disconnect {
            row["kind"] = json!(kind);
            row["duration_secs"] = json!(duration);
        }
        if let Some(access) = self
            .run
            .last_failure
            .as_ref()
            .filter(|f| f.phase == phase)
            .and_then(|f| f.access)
        {
            row["access"] = json!(access);
        }
        let mut bytes = serde_json::to_vec(&row)?;
        bytes.push(b'\n');
        file.write_all(&bytes)
    }

    // verus-boundary fb252ed1da587971ebc149954c1ad1d0bf7fbde0e0559ac7e0c5a91b5c8b3a3f Publish the newly locked snapshot atomically and release the previous inode.
    fn publish(&mut self, dir: &Path) -> Result<()> {
        let tmp = dir.join("run.json.next");
        // The coordinator already holds its own exclusive writer lock.
        if let Err(e) = fs::remove_file(&tmp) {
            if e.kind() != io::ErrorKind::NotFound {
                return Err(e.into());
            }
        }
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        file.try_lock()?;
        serde_json::to_writer(&file, &self.run)?;
        fs::rename(tmp, dir.join("run.json"))?;
        self.snapshot = Some(file);
        Ok(())
    }
}

impl Config {
    // verus-boundary ccee9248f76c3538bdab15f9eb029c880a8eaa8013402ff52c888b01340e3d9e Capture initial invocation settings after the coordinator has acquired its lock.
    pub(super) fn start_diagnostics(&mut self) {
        self.monitor = Some(Arc::new(Mutex::new(Monitor {
            run: Run {
                mode: Mode::Interactive,
                staging: self.staging,
                tasks: self.tasks.clone(),
                ready_expected: self.session,
                phase: Phase::Starting,
                at: 0,
                started_at: 0,
                last_ready: None,
                last_failure: None,
                last_disconnect: None,
                last_hourly: None,
            },
            snapshot: None,
            log_day: None,
        })));
        self.observe(Phase::Starting);
    }

    // verus-boundary c595724002676aac4e4e24b96972d6e62cdbb1752b78d3d68541d8a35ae085b7 Forward a watcher lifecycle transition to the local recorder.
    pub(super) fn observe(&self, phase: Phase) {
        self.observe_tasks(phase, None)
    }

    // verus-boundary d8d493c8d19acf4c036a1cc262fd6dd4059d69453987e9be124130eadfebd7df Forward the active subscription to the local lifecycle recorder.
    pub(super) fn observe_tasks(&self, phase: Phase, tasks: Option<&BTreeSet<Task>>) {
        self.record(phase, tasks, None, None, None)
    }

    // verus-boundary f263da6ed1c1a2a46483c78fccbbc599713ff06458df018c8a14794a1cfdfbd9 Pass the socket worker result and measured lifetime to the recorder.
    pub(super) fn disconnected(&self, kind: DisconnectKind, duration: Duration) {
        self.record(
            Phase::Disconnected,
            None,
            Some((kind, duration.as_secs())),
            None,
            None,
        )
    }

    // verus-boundary 897ea43a25992b0d763c84d949669a411fbd4cbe1185ddf9b44e8e3509a0c1c9 Pass the redacted opening failure to the private lifecycle recorder.
    pub(super) fn upgrade_failed(&self, upgrade: Upgrade) {
        self.record(Phase::UpgradeFailed, None, None, Some(upgrade), None)
    }

    // verus-boundary 19caaeece1e0a2a3b9076c6d794e830b897584e8ac163dfef03ab18bc39f603a mechanical: Record only the failing authorization read and redacted reason.
    pub(super) fn access_failed(&self, access: Access) {
        self.record(Phase::IdentityUnavailable, None, None, None, Some(access))
    }

    // verus-boundary d16fea6daaceba5fd7b3cf4c3126b06c9aebe3be67f2e291b871701d3c255fd6 Publish one bounded release observation without changing the connection phase or journal.
    pub(super) fn hourly_check(
        &self,
        outcome: HourlyOutcome,
        skills: Option<[u64; 3]>,
        watcher: Option<[u64; 3]>,
    ) {
        let Some(monitor) = &self.monitor else { return };
        let Ok(mut monitor) = monitor.lock() else {
            return;
        };
        let Ok(elapsed) = SystemTime::now().duration_since(UNIX_EPOCH) else {
            return;
        };
        monitor.run.last_hourly = Some(HourlyCheck {
            at: elapsed.as_secs(),
            outcome,
            skills,
            watcher,
        });
        if monitor.publish(&self.state).is_err() {
            eprintln!("Local update diagnostics unavailable");
        }
    }

    // verus-boundary 587bd109e141bc263fbb888b8ab8bb6945d007f470f6293cb4f1068af00e98f3 Timestamp observed state transitions and write the local snapshot and history.
    fn record(
        &self,
        phase: Phase,
        tasks: Option<&BTreeSet<Task>>,
        disconnect: Option<(DisconnectKind, u64)>,
        upgrade: Option<Upgrade>,
        access: Option<Access>,
    ) {
        let Some(monitor) = &self.monitor else { return };
        let Ok(mut monitor) = monitor.lock() else {
            return;
        };
        let run = &mut monitor.run;
        if phase == run.phase && phase != Phase::Starting && tasks.is_none() {
            return;
        }
        let Ok(elapsed) = SystemTime::now().duration_since(UNIX_EPOCH) else {
            return;
        };
        let at = elapsed.as_secs();
        if let Some(tasks) = tasks {
            run.tasks.clone_from(tasks);
        }
        match phase {
            Phase::Starting => run.started_at = at,
            Phase::WebsocketReady | Phase::HttpReady => {
                run.last_ready = Some(Observation {
                    phase,
                    at,
                    upgrade: None,
                    access: None,
                });
                run.last_failure = None;
                if let Some(previous) = &mut run.last_disconnect {
                    previous.recovered_at.get_or_insert(at);
                }
            }
            Phase::Disconnected
            | Phase::IdentityUnavailable
            | Phase::UpgradeFailed
            | Phase::SubscriptionFailed
            | Phase::ReadFailed
            | Phase::Superseded => {
                if let Some((kind, duration_secs)) = disconnect {
                    run.last_disconnect = Some(Disconnect {
                        at,
                        kind,
                        duration_secs,
                        recovered_at: None,
                    });
                }
                run.last_failure = Some(Observation {
                    phase,
                    at,
                    upgrade,
                    access,
                });
            }
            Phase::Failed => {
                if matches!(
                    run.phase,
                    Phase::IdentityUnavailable
                        | Phase::UpgradeFailed
                        | Phase::SubscriptionFailed
                        | Phase::Superseded
                ) {
                    return;
                }
                run.last_failure = Some(Observation {
                    phase: run.phase,
                    at,
                    upgrade: None,
                    access: None,
                });
            }
            _ => {}
        }
        run.phase = phase;
        run.at = at;
        if monitor.publish(&self.state).is_err() {
            monitor.snapshot = None;
            eprintln!("Local run diagnostics unavailable");
        }
        if monitor.append(&self.state, at, phase, disconnect).is_err() {
            eprintln!("Local lifecycle log unavailable");
        }
    }
}

// verus-boundary 203721b1b6d22155b5f603b5cbb3795a2bed54e7f64a78213e80ccbc63619d48 Read an existing private regular file without following symlinks or waiting on pipes.
fn open(path: &Path) -> Option<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .ok()?;
    let meta = file.metadata().ok()?;
    (meta.is_file() && meta.permissions().mode() & 0o077 == 0).then_some(file)
}

// verus-boundary 2a80b9327d8e1e4cda7afcc786f78d4d90d438ac02eb3cd7a5b43f5bcc333ba6 Probe only the published inode for a live writer and serialize known run fields.
fn run_report(dir: &Path) -> Option<Value> {
    let file = open(&dir.join("run.json"))?;
    let run: Run = serde_json::from_reader(&file).ok()?;
    let active = match file.try_lock_shared() {
        Err(TryLockError::WouldBlock) => true,
        Ok(()) => false,
        Err(_) => return None,
    };
    let mut report = json!(run);
    report["active"] = json!(active);
    Some(report)
}

// verus-boundary a62840a2da0176fb2807543b52cb80d3b19b1514f09ca722e8c559841ad4e340 Project public candidate identifiers and the independent claim disposition from the private journal.
fn work_report(dir: &Path) -> Option<Value> {
    let history: History = serde_json::from_reader(open(&dir.join("events.json"))?).ok()?;
    let candidate = history
        .pending
        .as_ref()
        .or(history.last_candidate.as_ref())
        .filter(|c| valid_id(&c.id))
        .map(|c| json!({"task":c.task,"id":c.id}));
    Some(json!({
        "candidate":candidate,
        "candidate_pending":history.pending.is_some(),
        "deferred":history.deferred.len(),
        "dispatch":history.dispatch.as_ref().map(dispatch::report),
        "claim":claim::report(&history),
    }))
}

// verus-boundary a9cbcd9e34d0fae966eb8f957849d8672a4fb7f7a7aa429548c73dc5a5cee035 Return both independent local observations without creating any watcher state.
pub(super) fn report(dir: &Path) -> Value {
    json!({"run":run_report(dir), "work":work_report(dir)})
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn rotate_at_utc_midnight_and_expire_after_a_gap() {
        assert!(!policy::expired_log(0, 0));
        assert!(!policy::expired_log(0, 1));
        assert!(policy::expired_log(0, 2));
        assert!(!policy::expired_log(u64::MAX, 0));
        let dir = env::temp_dir().join(session::session_id().unwrap());
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let mut config = Config {
            state: dir.clone(),
            ..Default::default()
        };
        config.start_diagnostics();
        let mut monitor = config.monitor.as_ref().unwrap().lock().unwrap();
        let file = |day| dir.join(format!("watch-{day}.jsonl"));
        fs::write(dir.join("watch-01.jsonl"), "keep").unwrap();
        symlink("watch-01.jsonl", file(0)).unwrap();
        for at in [86_400, 172_799, 172_800] {
            monitor.append(&dir, at, Phase::Starting, None).unwrap();
        }
        assert_eq!(fs::read_to_string(file(1)).unwrap().lines().count(), 2);
        assert!(file(2).is_file());
        monitor
            .append(&dir, 3 * 86_400, Phase::Connecting, None)
            .unwrap();
        assert!(!file(1).exists());
        assert!(file(2).is_file() && file(3).is_file());
        monitor
            .append(&dir, 8 * 86_400, Phase::Stopped, None)
            .unwrap();
        assert!(!file(2).exists() && !file(3).exists());
        assert!(file(8).is_file() && file(0).is_symlink());
        assert_eq!(
            fs::read_to_string(dir.join("watch-01.jsonl")).unwrap(),
            "keep"
        );
        drop(monitor);
        drop(config);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn log_failure_leaves_the_snapshot_and_journal_intact() {
        let dir = env::temp_dir().join(session::session_id().unwrap());
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let mut config = Config {
            state: dir.clone(),
            ..Default::default()
        };
        let journal = dir.join("events.json");
        fs::write(&journal, b"private").unwrap();
        let day = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            / 86_400;
        let logs = [day, day + 1].map(|n| dir.join(format!("watch-{n}.jsonl")));
        for log in &logs {
            symlink(&journal, log).unwrap();
        }
        config.start_diagnostics();
        config.observe(Phase::WebsocketReady);
        assert_eq!(report(&dir)["run"]["phase"], "websocket_ready");
        assert_eq!(fs::read(&journal).unwrap(), b"private");
        for log in &logs {
            fs::remove_file(log).unwrap();
        }
        config.observe(Phase::Stopped);
        let log = logs.iter().find(|p| p.exists()).unwrap();
        assert_eq!(fs::read_to_string(log).unwrap().lines().count(), 1);
        drop(config);
        fs::remove_dir_all(dir).unwrap();
    }
}
