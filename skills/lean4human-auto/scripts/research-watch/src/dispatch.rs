//! Account-bound task notifications. Formal review claims still go through claim.rs.
use super::*;
use diagnostics::DisconnectKind;
use serde_json::json;
use std::collections::BTreeMap;
use std::os::{
    fd::{AsFd, AsRawFd},
    unix::net::UnixDatagram,
};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Journal {
    subject: String,
    service: String,
    host: String,
    session: String,
    current: Option<Delivery>,
    // At most one task state transition is in flight. A reconnect starts from
    // the server's current delivery before deciding whether it can be retried.
    unresolved: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Delivery {
    delivery_id: String,
    state: String,
    expires_at: u64,
    candidate: Candidate,
}

// verus-boundary f29cc174d77ecea1a20c686ad723ffb2e03f664ce832eecd72449da31da37e2a Read the local dispatch phase and unresolved marker without exposing request data.
pub(super) fn report(journal: &Journal) -> Value {
    let current = journal
        .current
        .as_ref()
        .filter(|d| matches!(d.state.as_str(), "offered" | "received" | "accepted"));
    json!({
        "state":current.map(|d|&d.state),
        "expires_at":current.map(|d|d.expires_at),
        "unresolved":journal.unresolved.is_some(),
    })
}

// verus-boundary 6775b8db863192d8abc58f30c3710acfe472520e9dc2684c2a5455798bffb626 Decode a UUID field using the verified UUIDv4 byte predicate.
fn uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes()
            .enumerate()
            .all(|(i, b)| policy::uuid_v4_byte(i, b))
}

// verus-boundary 052f75648696be334487b1dbc900fff5055ddde817fceb300936c272138138e4 Decode a bounded dispatch request field using the shared identifier alphabet.
fn request_id(s: &str) -> bool {
    (1..=64).contains(&s.len()) && s.bytes().all(|b| policy::id_byte(b) || b == b'_')
}

// verus-boundary 176a5da00941e8e2694fe1332b006ea092827ae07dfc99d5b6957a864e7b764d Read the personal access response and extract the ticket for the configured subject and service.
fn ticket(
    config: &Config,
    session: &str,
    execute: &mut impl FnMut(&mut Command) -> io::Result<Output>,
) -> Result<String> {
    let path = format!("api/v1/research/access?session={session}");
    let data = personal_json(config, &path, execute)?;
    if !policy::verified_route(
        data["subject"].as_str() == config.subject.as_deref(),
        config
            .signed_service
            .as_deref()
            .is_some_and(|id| data["serviceId"] == id),
    ) || !policy::matches_dispatch(
        data["version"].as_u64().unwrap_or_default(),
        data["session"] == session,
    ) || data["expiresIn"] != 30
    {
        return Err("dispatch identity or protocol mismatch".into());
    }
    let ticket = data["ticket"]
        .as_str()
        .filter(|s| uuid(s))
        .ok_or("invalid dispatch credential")?;
    Ok(ticket.to_owned())
}

// verus-boundary 48c1185f9f0669717c11f8f5bc579416e57aabebf47a0be55342c1048007d6cf Load or initialize the persistent dispatch journal for this account and host.
fn bind(config: &Config, history: &mut History, host: &str) -> Result<()> {
    if history.dispatch.is_none() {
        if *history != History::default() {
            return Err("use an empty state directory for interactive sessions".into());
        }
        history.dispatch = Some(Journal {
            subject: config.subject.clone().ok_or("missing subject")?,
            service: config.service.clone().ok_or("missing service")?,
            host: host.into(),
            session: session::session_id()?,
            current: None,
            unresolved: None,
        });
        save(&config.state, history)?;
    }
    let j = history.dispatch.as_ref().unwrap();
    if !policy::verified_route(
        Some(&j.subject) == config.subject.as_ref(),
        Some(&j.service) == config.service.as_ref(),
    ) || j.host != host
        || !uuid(&j.session)
    {
        return Err("invalid dispatch session or mismatched account, service or site".into());
    }
    Ok(())
}

// verus-boundary c6bd117fe1d38e48a6ba5d5a56772108ed6083e0e1ef0a34f8ed35e7306489cc Serialize the negotiated task subscription and running binary version as a dispatch frame.
fn subscribe(config: &Config, id: &str, request: &str, tasks: &BTreeSet<Task>) -> Result<Value> {
    let family = config.family.as_deref().ok_or(FAMILY_HELP)?;
    Ok(json!({
        "type":"subscribe","requestId":request,"version":2,"session":id,
        "family":family,"tasks":tasks,"clientVersion":env!("CARGO_PKG_VERSION")
    }))
}

// verus-boundary 250b75fe305a57d5f2227a4e9b4954fea81ae23994b28ce261846589ed3ddd79 Encode a dispatch protocol error with its optional correlation ID.
fn error(id: Option<&str>, code: &str) -> Value {
    json!({"type":"error","requestId":id,"code":code})
}

struct Client<'a> {
    config: &'a Config,
    history: History,
    tasks: BTreeSet<Task>,
    subscribing: Option<(String, BTreeSet<Task>)>,
    ready: bool,
    pending_line: Vec<u8>,
    queries: BTreeMap<String, String>,
}

// verus-boundary c8c6902f81057e861c6be5a19f2f3ca6f9d6e320bd3aed53f7d5db3f501887af Decode NyxID's structured stderr for policy::access_failure without retaining any text.
fn access_error(out: &Output) -> policy::AccessFailure {
    let err: Value = if out.status.success() {
        Value::Null
    } else {
        serde_json::from_slice(&out.stderr).unwrap_or(Value::Null)
    };
    let diagnostic = &err["diagnostic"];
    policy::access_failure(
        out.status.code() == Some(3) || err["status"] == 401 || diagnostic["http_status"] == 401,
        err["status"] == 403 || diagnostic["http_status"] == 403,
        out.status.success(),
        out.status.code() == Some(1)
            && out.stdout.is_empty()
            && err["error"] == "cli_error"
            && err.get("status").is_none()
            && err.get("exit_code").is_none()
            && err.get("action").is_none()
            && diagnostic.get("http_status").is_none()
            && diagnostic.get("server_error_code").is_none(),
        diagnostic["stage"] == "connect"
            || (diagnostic["stage"] == "request" && diagnostic["timeout"] == "request"),
    )
}

impl<'a> Client<'a> {
    // verus-boundary 5ffa259ff34f5828c32c0d8a4e8bb42adb89a7b6fade3a0fcc206fc0b05136b6 mechanical: Observe the command exit on the original profile and ticket reads without logging raw replies.
    fn access(
        &self,
        execute: &mut impl FnMut(&mut Command) -> io::Result<Output>,
    ) -> std::result::Result<String, diagnostics::Access> {
        let mut reason = policy::AccessFailure::Unknown;
        let mut read = |cmd: &mut Command| {
            let result = execute(cmd);
            // A successful exit is relevant only if the original validator rejects its reply.
            reason = result
                .as_ref()
                .map(access_error)
                .unwrap_or(policy::AccessFailure::Unknown);
            result
        };
        if self.config.catalog_key.is_none()
            && super::require_login(self.config, &mut read).is_err()
        {
            return Err(diagnostics::Access {
                stage: diagnostics::ReadStage::Profile,
                reason,
            });
        }
        ticket(self.config, &self.journal().session, &mut read).map_err(|_| diagnostics::Access {
            stage: diagnostics::ReadStage::Ticket,
            reason,
        })
    }

    // verus-boundary a43b7d2afde65e7c8e6605f244dd0f2e4b829084bd044f428e36e049a062c817 Obtain a one-use ticket for the saved session and apply policy::access_backoff before opening one socket.
    fn connect<T, W: Write>(
        &mut self,
        host: &'static str,
        out: &mut W,
        execute: &mut impl FnMut(&mut Command) -> io::Result<Output>,
        open: impl FnOnce(&'static str, &str) -> std::result::Result<T, diagnostics::Upgrade>,
        reconnect: bool,
        mut wait: impl FnMut(&mut Self, &mut W, Duration) -> Result<bool>,
    ) -> Result<Option<T>> {
        let mut retries = 0;
        let token = loop {
            self.config.observe(Phase::Authorizing);
            let failure = match self.access(execute) {
                Ok(token) => break token,
                Err(failure) => failure,
            };
            self.config.access_failed(failure);
            let seconds = policy::access_backoff(reconnect, failure.reason, retries);
            if seconds > 0 {
                if wait(self, out, Duration::from_secs(seconds))? {
                    return Ok(None);
                }
                retries += 1;
                continue;
            }
            emit(&error(None, "identity_unavailable"), out)?;
            if failure.reason == policy::AccessFailure::Transport {
                return Err(format!("Dispatch {:?} read failed after {retries} retries. Check network reachability and resume the same session.", failure.stage).into());
            }
            if self.config.agent_connection.is_some() {
                return Err(super::AGENT_HELP.into());
            }
            if self.config.catalog_key.is_some() {
                return Err("Cannot verify dispatch access. Check NYXID_API_KEY, the site, catalog service and account.".into());
            }
            return Err("Cannot verify the personal dispatch credential. Check the site, service and account. If signed out, run `nyxid login`.".into());
        };
        self.config.observe(Phase::Connecting);
        match open(host, &token) {
            Ok(socket) => Ok(Some(socket)),
            Err(problem) => {
                self.config.upgrade_failed(problem);
                emit(&error(None, "upgrade_failed"), out)?;
                Err("Private WebSocket upgrade failed. Inspect --diagnose for the HTTP status or transport error. Resume the same session when WebSocket access is available.".into())
            }
        }
    }

    // verus-boundary 300e0a2b96f9cfac05ce4811c03d6b2fd4fe68342f79185ed6458494b30bc270 Borrow the account-bound journal opened by bind for protocol recovery.
    fn journal(&self) -> &Journal {
        self.history.dispatch.as_ref().unwrap()
    }
    // verus-boundary 52f12b7251728011d7bfbfedd48a5a77994d649844392dd528127eccc13dbb08 Persist the unresolved request before transmission.
    fn remember(&mut self, request: Option<Value>) -> Result<()> {
        self.history.dispatch.as_mut().unwrap().unresolved = request;
        save(&self.config.state, &self.history)
    }
    // verus-boundary 61948d7ad95446318ff227b5bd15d7f76aa3c7c213ee6d7841a501b90f95637c Serialize a new request ID for the saved session on each connection.
    fn hello(&mut self) -> Result<Value> {
        self.config.observe(Phase::Subscribing);
        self.ready = false;
        self.queries.clear();
        let id = session::session_id()?;
        self.subscribing = Some((id.clone(), self.tasks.clone()));
        subscribe(self.config, &self.journal().session, &id, &self.tasks)
    }

    // verus-boundary 5bbb4b55aaaa788d511f3679a5cb6682dafd0722d3177890d11cdf4bf40e4ce9 Parse coordinator commands, persist outgoing transitions and relay explicit claims.
    fn control(
        &mut self,
        line: &str,
        out: &mut impl Write,
        execute: &mut impl FnMut(&mut Command) -> io::Result<Output>,
    ) -> Result<Option<Value>> {
        let fields: Vec<_> = line.split_ascii_whitespace().collect();
        let id = fields.get(1).copied().filter(|v| request_id(v));
        let invalid = |code| Ok::<_, Box<dyn Error>>(Some(error(id, code)));
        let Some(id) = id else {
            return invalid("invalid_request");
        };
        if !self.ready {
            return invalid("not_ready");
        }
        if self.queries.contains_key(id)
            || self.subscribing.as_ref().is_some_and(|(rid, _)| id == rid)
            || self
                .journal()
                .unresolved
                .as_ref()
                .is_some_and(|r| r["requestId"] == id)
        {
            return invalid("busy");
        }
        let request = match fields.as_slice() {
            [action @ ("next" | "status"), _] => {
                if self.queries.len() >= 16 {
                    return invalid("busy");
                }
                self.queries.insert(id.into(), action.to_string());
                json!({"type":action,"requestId":id})
            }
            ["subscribe", _, list] => {
                if self.subscribing.is_some() || self.journal().unresolved.is_some() {
                    return invalid("busy");
                }
                let mut tasks = BTreeSet::new();
                for name in list.split(',') {
                    let Ok(task) = serde_json::from_value::<Task>(json!(name)) else {
                        return invalid("invalid_request");
                    };
                    if !tasks.insert(task) {
                        return invalid("invalid_request");
                    }
                }
                let msg = subscribe(self.config, &self.journal().session, id, &tasks)?;
                self.subscribing = Some((id.into(), tasks));
                msg
            }
            [action @ ("accept" | "skip" | "complete"), _, delivery] => {
                if self.journal().unresolved.is_some() || self.subscribing.is_some() {
                    return invalid("busy");
                }
                let current = self.journal().current.as_ref();
                let state = current.map(|d| d.state.as_str());
                let allowed = matches!(
                    (*action, state),
                    ("accept", Some("received"))
                        | ("skip", Some("received" | "accepted"))
                        | ("complete", Some("accepted"))
                );
                if !policy::may_transition(
                    current.is_some_and(|d| d.delivery_id == *delivery),
                    self.history.claim.is_some(),
                    allowed,
                ) {
                    return invalid("invalid_state");
                }
                let request = json!({"type":action,"requestId":id,"deliveryId":delivery});
                self.remember(Some(request.clone()))?;
                request
            }
            ["claim", _] if valid_id(id) => {
                if !self
                    .journal()
                    .current
                    .as_ref()
                    .is_some_and(|d| d.candidate.task == Task::Review && d.state == "accepted")
                    || self.journal().unresolved.is_some()
                    || !self.tasks.contains(&Task::Review)
                {
                    return invalid("invalid_state");
                }
                let mut config = self.config.clone();
                config.tasks = self.tasks.clone();
                let status = claim::request(&config, &mut self.history, true, id, execute)?;
                emit(
                    &json!({"type":"claim","request_id":id,"status":status}),
                    out,
                )?;
                return Ok(None);
            }
            [action @ ("recorded" | "reconciled"), _] => {
                let mut config = self.config.clone();
                config.tasks.insert(Task::Review);
                if claim::finish(&config, &mut self.history, id, *action == "reconciled").is_err() {
                    return invalid("invalid_state");
                }
                emit(
                    &json!({"type":"claim","request_id":id,"status":action}),
                    out,
                )?;
                return Ok(None);
            }
            ["release", _] => {
                if claim::release(self.config, &mut self.history, id, execute).is_err() {
                    return invalid("invalid_state");
                }
                emit(
                    &json!({"type":"claim","request_id":id,"status":"released"}),
                    out,
                )?;
                return Ok(None);
            }
            _ => return invalid("invalid_request"),
        };
        Ok(Some(request))
    }

    // verus-boundary 97c337ff19ab5bdbe36fb8cdd59e4c743c7c7d8f3258a663a0b0a5910546fcf3 Decode server frames, reconcile persisted deliveries and emit coordinator receipts.
    fn frame(&mut self, msg: Value, out: &mut impl Write) -> Result<Option<Value>> {
        let kind = msg["type"].as_str().ok_or("missing message type")?;
        let id = msg["requestId"].as_str().filter(|s| request_id(s));
        let outstanding = self.journal().unresolved.clone();
        let matches = outstanding
            .as_ref()
            .is_some_and(|r| r["requestId"].as_str() == id && id.is_some());
        let mut reply = None;
        let public = match kind {
            "ready" => {
                let (rid, tasks) = self.subscribing.take().ok_or("unexpected ready")?;
                if !policy::matches_dispatch(
                    msg["version"].as_u64().unwrap_or_default(),
                    msg["session"] == self.journal().session,
                ) || id != Some(rid.as_str())
                    || serde_json::from_value::<BTreeSet<Task>>(msg["tasks"].clone())? != tasks
                {
                    return Err("invalid subscription receipt".into());
                }
                self.ready = true;
                self.tasks = tasks;
                self.config
                    .observe_tasks(Phase::WebsocketReady, Some(&self.tasks));
                json!({"type":"ready","requestId":rid,"version":2,"session":self.journal().session,"tasks":self.tasks})
            }
            "error" => {
                let code = msg["code"]
                    .as_str()
                    .filter(|code| request_id(code))
                    .ok_or("invalid error code")?;
                let value = error(id, code);
                if let Some(id) = id {
                    self.queries.remove(id);
                }
                if !self.ready || matches!(code, "superseded" | "unsupported_version") {
                    self.config.observe(if code == "superseded" {
                        Phase::Superseded
                    } else {
                        Phase::SubscriptionFailed
                    });
                    emit(&value, out)?;
                    return Err("private subscription unavailable".into());
                }
                if self
                    .subscribing
                    .as_ref()
                    .is_some_and(|(rid, _)| Some(rid.as_str()) == id)
                {
                    self.subscribing = None;
                }
                if matches && code != "unavailable" {
                    self.remember(None)?;
                    if matches!(code, "expired" | "unknown_delivery") {
                        let id = session::session_id()?;
                        self.queries.insert(id.clone(), "status".into());
                        reply = Some(json!({"type":"status","requestId":id}));
                    }
                }
                if matches && code == "unavailable" {
                    emit(&value, out)?;
                    return Err("dispatch outcome pending, reconnect to reconcile".into());
                }
                value
            }
            "idle" | "offer" | "receipt" if self.ready => {
                let action = msg["action"].as_str().unwrap_or("");
                if kind == "receipt"
                    && (id.is_none()
                        || !matches!(
                            action,
                            "status" | "next" | "received" | "accept" | "skip" | "complete"
                        ))
                {
                    return Err("invalid receipt".into());
                }
                let delivery: Option<Delivery> = serde_json::from_value(msg["delivery"].clone())?;
                if kind == "offer" && delivery.is_none() {
                    return Err("missing offer".into());
                }
                if let Some(d) = &delivery {
                    if !uuid(&d.delivery_id)
                        || !valid_id(&d.candidate.id)
                        || d.candidate.event_id.len() > 200
                        || !d
                            .candidate
                            .event_id
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b':'))
                        || !self.tasks.contains(&d.candidate.task)
                        || !matches!(
                            d.state.as_str(),
                            "offered" | "received" | "accepted" | "skipped" | "completed"
                        )
                    {
                        return Err("invalid delivery".into());
                    }
                }
                if kind == "receipt"
                    && !matches
                    && self.queries.remove(id.unwrap()).as_deref() != Some(action)
                {
                    emit(&error(id, "stale_receipt"), out)?;
                    return Ok(None);
                }
                if matches
                    && (outstanding.as_ref().unwrap()["type"] != action
                        || delivery.as_ref().map(|d| d.delivery_id.as_str())
                            != outstanding.as_ref().unwrap()["deliveryId"].as_str())
                {
                    return Err("wrong delivery receipt".into());
                }
                let current = delivery
                    .clone()
                    .filter(|d| !matches!(d.state.as_str(), "skipped" | "completed"));
                let prior = self.journal().current.as_ref();
                // A deduplicated write can return an earlier version of the same
                // delivery after reconnect. It may clear the operation, not rewind it.
                if policy::may_replace_delivery(
                    matches,
                    prior
                        .zip(delivery.as_ref())
                        .is_some_and(|(a, b)| a.delivery_id == b.delivery_id),
                    prior.is_some_and(|d| d.state == "accepted"),
                    delivery.as_ref().is_some_and(|d| d.state == "received"),
                ) {
                    if let Some(previous) = self.history.pending.take() {
                        self.history.last_candidate = Some(previous);
                    }
                    self.history.pending = current.as_ref().map(|d| d.candidate.clone());
                    self.history.dispatch.as_mut().unwrap().current = current.clone();
                }
                if matches {
                    self.history.dispatch.as_mut().unwrap().unresolved = None;
                } else if kind != "receipt" {
                    // A completed delivery can disappear from the current view
                    // before the response arrives. Request its exact receipt.
                    reply = outstanding;
                }
                if let Some(d) = self
                    .journal()
                    .current
                    .as_ref()
                    .filter(|d| d.state == "offered" && self.journal().unresolved.is_none())
                {
                    let received = json!({"type":"received","deliveryId":d.delivery_id,"requestId":session::session_id()?});
                    self.remember(Some(received.clone()))?;
                    reply = Some(received);
                } else {
                    save(&self.config.state, &self.history)?;
                }
                match kind {
                    "receipt" => {
                        json!({"type":"receipt","action":action,"requestId":id,"delivery":delivery})
                    }
                    "offer" => json!({"type":"offer","delivery":delivery}),
                    _ => json!({"type":"idle"}),
                }
            }
            _ => return Err("unexpected dispatch message".into()),
        };
        emit(&public, out)?;
        Ok(reply)
    }

    // verus-boundary d0da4d2cdcef9485ab35f11411508eb11f5a69bba69ab07afba5cf4b3b4354f4 Frame bounded stdin lines and route each response to stdout or the private socket.
    fn read_input(
        &mut self,
        input: &mut File,
        output: &mut impl Write,
        channel: Option<&UnixDatagram>,
    ) -> Result<bool> {
        let mut buf = [0; 512];
        let n = input.read(&mut buf)?;
        if n == 0 {
            return Ok(true);
        }
        for &byte in &buf[..n] {
            if byte == b'\n' {
                let bytes = std::mem::take(&mut self.pending_line);
                let line = if bytes.len() > 512 {
                    ""
                } else {
                    std::str::from_utf8(&bytes).unwrap_or("").trim()
                };
                if line == "stop" {
                    return Ok(true);
                }
                if let Some(msg) = self.control(line, output, &mut Command::output)? {
                    if let Some(channel) = channel.filter(|_| msg["type"] != "error") {
                        channel.send(&serde_json::to_vec(&msg)?)?;
                    } else {
                        emit(&msg, &mut *output)?;
                    }
                }
            } else if self.pending_line.len() <= 512 {
                self.pending_line.push(byte);
            }
        }
        Ok(false)
    }

    // verus-boundary 843058b7a0748d2cb9fee661b8389fa08eec072158293b0e0559ad9b2b868337 Poll stdin until the reconnect deadline and reject complete commands locally.
    fn wait_to_reconnect(
        &mut self,
        input: &mut File,
        output: &mut impl Write,
        deadline: Instant,
    ) -> Result<bool> {
        self.ready = false;
        // input_ready truncates the remaining time to whole milliseconds.
        let poll_deadline = deadline + Duration::from_millis(1);
        while Instant::now() < deadline
            && session::input_ready(input.as_raw_fd(), -1, poll_deadline)?
        {
            if self.read_input(input, output, None)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    // verus-boundary cd872a398bc10ae8d234fddbc6794417ba48d05965735a579a42050f60140cad Multiplex coordinator input and dispatch datagrams until stop or disconnect.
    fn converse(
        &mut self,
        channel: &UnixDatagram,
        ended: &AtomicBool,
        input: &mut File,
        output: &mut impl Write,
        updates: &mut Option<updates::Updates>,
    ) -> Result<bool> {
        let send = |msg: &Value| -> Result<()> {
            if !ended.load(Ordering::Acquire) {
                channel.send(&serde_json::to_vec(msg)?)?;
            }
            Ok(())
        };
        send(&self.hello()?)?;
        loop {
            let mut deadline = Instant::now() + IDLE_TIMEOUT;
            if let Some(u) = updates {
                u.check(
                    self.config,
                    Instant::now(),
                    &mut *output,
                    &mut updates::github_output,
                )?;
                deadline = deadline.min(u.deadline());
            }
            // Drain already queued frames before reconnecting. Even the final
            // wakeup can fail when the bounded datagram queue fills.
            let draining = ended.load(Ordering::Acquire);
            if !draining && session::input_ready(input.as_raw_fd(), channel.as_raw_fd(), deadline)?
            {
                if self.read_input(input, output, Some(channel))? {
                    return Ok(true);
                }
            } else {
                let mut buf = [0; 1024];
                let n = match channel.recv(&mut buf) {
                    Ok(0) => return Ok(false),
                    Ok(n) => n,
                    Err(e) if draining && e.kind() == io::ErrorKind::WouldBlock => {
                        return Ok(false)
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => continue,
                    Err(e) => return Err(e.into()),
                };
                let frame =
                    serde_json::from_slice(&buf[..n]).map_err(|_| "invalid dispatch frame")?;
                if let Some(msg) = self.frame(frame, output)? {
                    send(&msg)?;
                }
            }
        }
    }
}

// Keep the WebSocket and heartbeat independent of slow checks and explicit NyxID claims.
// One local datagram carries exactly one bounded text frame. Empty signals shutdown.
// verus-boundary 92c4aac954e9e17c54b9e002dc3893bd7515db0f485a32e0d82eb69b1c8df260 Forward WebSocket traffic and heartbeats on a dedicated thread.
fn pump<S: Read + Write>(
    mut ws: WebSocket<S>,
    fd: i32,
    channel: &UnixDatagram,
    ended: &AtomicBool,
    idle: Duration,
) -> DisconnectKind {
    use DisconnectKind::*;
    let mut deadline = Instant::now() + idle;
    let kind = loop {
        match ws.read() {
            Ok(Message::Close(_)) => break PeerClose,
            Ok(Message::Text(text)) => {
                if text.is_empty() {
                    break Unknown;
                }
                if channel.send(text.as_bytes()).is_err() {
                    break TransportError;
                }
                deadline = Instant::now() + idle;
            }
            Ok(Message::Ping(_) | Message::Pong(_)) => {
                if ws.flush().is_err() {
                    break TransportError;
                }
                deadline = Instant::now() + idle;
            }
            Err(tungstenite::Error::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    break IdleTimeout;
                }
                match session::input_ready(channel.as_raw_fd(), fd, deadline) {
                    Ok(true) => {
                        let mut bytes = [0; 1024];
                        let Ok(n) = channel.recv(&mut bytes) else {
                            break TransportError;
                        };
                        if n == 0 {
                            break Unknown;
                        }
                        let Ok(msg) = std::str::from_utf8(&bytes[..n]) else {
                            break Unknown;
                        };
                        if ws.send(Message::text(msg.to_owned())).is_err() {
                            break TransportError;
                        }
                    }
                    Ok(false) => continue,
                    Err(_) => break TransportError,
                }
            }
            Err(tungstenite::Error::Io(_) | tungstenite::Error::Tls(_)) => break TransportError,
            _ => break Unknown,
        }
    };
    // Publish completion before waking the coordinator. A saturated queue is
    // already readable, so no second notification or timer is needed.
    ended.store(true, Ordering::Release);
    let _ = channel.send(&[]);
    let _ = ws.close(None);
    kind
}

// verus-boundary 4ddd000f63711d5670206a7ab5c3e893226d057b063fdb1130b9f40195b1c78d Connect the private dispatch socket and coordinate reconnection and shutdown.
pub(super) fn run(config: &Config, mut history: History) -> Result<()> {
    let host = if config.staging { STAGING } else { HOST };
    bind(config, &mut history, host)?;
    let mut client = Client {
        config,
        history,
        tasks: config.tasks.clone(),
        subscribing: None,
        ready: false,
        pending_line: Vec::new(),
        queries: BTreeMap::new(),
    };
    let mut input = File::from(io::stdin().as_fd().try_clone_to_owned()?);
    let mut out = io::stdout().lock();
    let mut updates = if config.staging {
        None
    } else {
        Some(updates::Updates::new(
            Instant::now(),
            config.skills_version.as_deref().unwrap_or("2.9.0"),
            config
                .release_repo
                .as_deref()
                .unwrap_or("the-omega-institute/lean4human-agent-skills"),
        )?)
    };
    let mut delay = Duration::from_secs(2);
    let mut reconnect = false;
    loop {
        let Some(socket) = client.connect(
            host,
            &mut out,
            &mut Command::output,
            open_socket,
            reconnect,
            |client, out, delay| client.wait_to_reconnect(&mut input, out, Instant::now() + delay),
        )?
        else {
            return Ok(());
        };
        reconnect = true;
        let started = Instant::now();
        let MaybeTlsStream::Rustls(stream) = socket.get_ref() else {
            unreachable!()
        };
        let tcp = stream.get_ref();
        let fd = tcp.as_raw_fd();
        tcp.set_nonblocking(true)?;
        let (local, remote) = UnixDatagram::pair()?;
        local.set_nonblocking(true)?;
        remote.set_write_timeout(Some(Duration::from_secs(5)))?;
        let finished = AtomicBool::new(false);
        let (result, ended) = thread::scope(|scope| {
            // Borrow the endpoint until the coordinator drains the queued frames and
            // disconnect marker. An offer can still require a journaled receipt after
            // pump returns. Closing its peer early aborts recovery with ECONNRESET.
            let worker = scope.spawn(|| {
                let kind = pump(socket, fd, &remote, &finished, IDLE_TIMEOUT);
                (kind, started.elapsed())
            });
            let result = client.converse(&local, &finished, &mut input, &mut out, &mut updates);
            let _ = local.send(&[]);
            (result, worker.join())
        });
        let (kind, duration) = ended.map_err(|_| "dispatch worker failed")?;
        if result? {
            return Ok(());
        }
        config.disconnected(kind, duration);
        if duration >= IDLE_TIMEOUT {
            delay = Duration::from_secs(2)
        }
        emit(
            &error(
                client
                    .journal()
                    .unresolved
                    .as_ref()
                    .and_then(|v| v["requestId"].as_str()),
                "disconnected",
            ),
            &mut out,
        )?;
        if client.wait_to_reconnect(&mut input, &mut out, Instant::now() + delay)? {
            return Ok(());
        }
        delay = (delay * 2).min(IDLE_TIMEOUT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{denied, output, write_disclosure};
    use std::os::unix::process::ExitStatusExt;

    const ID: &str = "19aace74-e34c-417e-905b-f3c480778d58";

    #[test]
    fn validates_dispatch_identifiers() {
        assert!(uuid(ID));
        for (index, byte) in [(0, "A"), (8, "0"), (14, "5"), (19, "7"), (19, "c")] {
            let mut malformed = ID.to_owned();
            malformed.replace_range(index..index + 1, byte);
            assert!(!uuid(&malformed));
        }
        assert!(request_id(&"A_9-".repeat(16)));
        assert!(!request_id(&"A".repeat(65)));
        assert!(!request_id(""));
        assert!(!request_id("a:b"));
    }

    fn fixture() -> Config {
        let mut config = Config {
            session: true,
            family: Some("Custom Family".into()),
            subject: Some("alice".into()),
            service: Some("service".into()),
            signed_service: Some("service".into()),
            tasks: BTreeSet::from([Task::Discovery]),
            ..Default::default()
        };
        config.state = env::temp_dir().join(session::session_id().unwrap());
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&config.state)
            .unwrap();
        config
    }
    fn cleanup(cfg: &Config) {
        if cfg.state.join("events.json").exists() {
            fs::remove_file(cfg.state.join("events.json")).unwrap();
        }
        fs::remove_dir(&cfg.state).unwrap();
    }
    fn load(cfg: &Config) -> History {
        serde_json::from_reader(File::open(cfg.state.join("events.json")).unwrap()).unwrap()
    }
    fn bound(cfg: &Config, mut history: History) -> Client<'_> {
        bind(cfg, &mut history, HOST).unwrap();
        Client {
            config: cfg,
            history,
            tasks: cfg.tasks.clone(),
            subscribing: None,
            ready: false,
            pending_line: Vec::new(),
            queries: BTreeMap::new(),
        }
    }
    fn start(cfg: &Config, history: History) -> Client<'_> {
        let mut c = bound(cfg, history);
        let h = c.hello().unwrap();
        c.frame(
            json!({"type":"ready","requestId":h["requestId"],"version":2,"session":h["session"],"tasks":["discovery"]}),
            &mut vec![],
        )
        .unwrap();
        c
    }
    fn delivery(state: &str) -> Value {
        json!({"deliveryId":ID,"state":state,"expiresAt":1797165900u64,"candidate":{"task":"discovery","id":"20800","event_id":"discovery:20800"}})
    }
    fn offer(state: &str) -> Value {
        json!({"type":"offer","delivery":delivery(state)})
    }
    fn reply(req: &Value, state: &str) -> Value {
        json!({"type":"receipt","requestId":req["requestId"],"action":req["type"],"delivery":delivery(state)})
    }
    fn command(c: &mut Client<'_>, line: &str) -> Value {
        c.control(line, &mut vec![], &mut |_| {
            panic!("no implicit business operation")
        })
        .unwrap()
        .unwrap()
    }

    fn isolated_credentials(cmd: &Command, catalog: bool) {
        for name in ["NYXID_API_KEY", "NYXID_ACCESS_TOKEN"] {
            if !catalog || name != "NYXID_API_KEY" {
                assert!(
                    cmd.get_envs().any(|(k, v)| k == name && v.is_none()),
                    "{name}"
                );
            }
        }
    }

    fn check_proxy(cmd: &Command, catalog: bool, path: &str, post: Option<&Path>) {
        isolated_credentials(cmd, catalog);
        assert_eq!(cmd.get_program(), "nyxid");
        let mut expected = Vec::new();
        let key = cmd.get_envs().find(|(k, _)| *k == "NYXID_API_KEY");
        if catalog {
            assert_eq!(key.unwrap().1.unwrap(), "fixture-key");
        } else {
            assert!(key.unwrap().1.is_none());
        }
        expected.extend([
            "proxy",
            "request",
            if catalog { "official" } else { "alias" },
            path,
            "--method",
            if post.is_some() { "POST" } else { "GET" },
        ]);
        if catalog {
            expected.extend(["--access-token-env", "NYXID_API_KEY"]);
        } else {
            expected.extend(["--via-service", "personal"]);
        }
        expected.extend(["--output", "json"]);
        let file;
        if let Some(dir) = post {
            file = format!("@{}", dir.join("claim.json").display());
            expected.extend([
                "--header",
                "Content-Type: application/json",
                "--data",
                &file,
            ]);
        }
        assert_eq!(cmd.get_args().collect::<Vec<_>>(), expected);
    }

    fn routed_watch(catalog: bool) -> Config {
        let mut args = vec![
            "--session",
            "--family",
            "Custom Family",
            "--state-dir",
            "/private/watch",
            "--task",
            "review",
            "--nyxid-subject",
            "alice",
            "--nyxid-slug",
        ];
        if catalog {
            args.extend(["official", "--catalog-key"]);
        } else {
            args.extend(["alias", "--nyxid-service", "personal"]);
        }
        let mut cfg = Config::parse_with(args.into_iter().map(str::to_owned), |name| {
            assert!(catalog);
            assert_eq!(name, "NYXID_API_KEY");
            Some("fixture-key".into())
        })
        .unwrap();
        cfg.state = fixture().state;
        let mut calls = 0;
        authorize(&mut cfg, &mut |cmd| {
            calls += 1;
            let args = cmd.get_args().collect::<Vec<_>>();
            match (catalog, calls) {
                (false, 1) => {
                    isolated_credentials(cmd, false);
                    assert_eq!(args, ["whoami", "--output", "json"]);
                    output(json!({"id":"alice"}))
                }
                (false, 2) => {
                    isolated_credentials(cmd, false);
                    assert_eq!(args, ["service", "show", "personal", "--output", "json"]);
                    output(json!({"id":"personal","slug":"alias","source":"catalog","connected":true,"is_active":true,
                        "catalog_service_slug":"official","catalog_service_id":"service"}))
                }
                (false, 3) => {
                    isolated_credentials(cmd, false);
                    assert_eq!(args, ["catalog", "show", "official", "--output", "json"]);
                    output(json!({"slug":"official","base_url":"https://lean4human.org"}))
                }
                (false, 4) | (true, 1) => {
                    assert_eq!(cmd.get_program(), "curl");
                    assert_eq!(args.last().unwrap(), &"https://lean4human.org/api/app");
                    assert!(cmd.get_envs().any(|(k, v)| k == "NYXID_API_KEY" && v.is_none()));
                    output(json!({"agentService":{"id":"service","catalogSlug":"official"}}))
                }
                (false, 5) | (true, 2) => {
                    check_proxy(cmd, catalog, "api/v1/me", None);
                    output(json!({"subject":"alice","serviceId":"service"}))
                }
                _ => panic!("unexpected startup request"),
            }
        }).unwrap();
        assert_eq!(calls, if catalog { 2 } else { 5 });
        cfg
    }

    #[test]
    fn upgrade_refusal_reports_only_status_or_transport_and_preserves_the_journal() {
        let response = tungstenite::http::Response::builder()
            .status(403)
            .header("set-cookie", "private-cookie")
            .body(Some(b"private-body".to_vec()))
            .unwrap();
        for (problem, expected) in [
            (
                tungstenite::Error::Http(Box::new(response)),
                json!({"http_status":403}),
            ),
            (
                tungstenite::Error::Io(io::Error::new(
                    io::ErrorKind::ConnectionRefused,
                    "private-host",
                )),
                json!({"transport":"refused"}),
            ),
            (
                tungstenite::Error::Io(io::ErrorKind::TimedOut.into()),
                json!({"transport":"timeout"}),
            ),
            (
                tungstenite::Error::Io(io::ErrorKind::ConnectionReset.into()),
                json!({"transport":"io"}),
            ),
            (
                tungstenite::Error::ConnectionClosed,
                json!({"transport":"handshake"}),
            ),
        ] {
            let mut cfg = routed_watch(true);
            cfg.start_diagnostics();
            let mut client = bound(&cfg, History::default());
            let original = load(&cfg);
            let session = client.journal().session.clone();
            let mut out = Vec::new();
            let mut calls = 0;
            let mut ticket = |cmd: &mut Command| {
                calls += 1;
                check_proxy(
                    cmd,
                    true,
                    &format!("api/v1/research/access?session={session}"),
                    None,
                );
                output(json!({
                    "version":2,"session":session,"subject":"alice",
                    "serviceId":"service","expiresIn":30,"ticket":ID
                }))
            };
            let err = client
                .connect::<(), _>(
                    HOST,
                    &mut out,
                    &mut ticket,
                    |host, token| {
                        assert_eq!((host, token), (HOST, ID));
                        Err(problem.into())
                    },
                    true,
                    no_wait,
                )
                .unwrap_err()
                .to_string();
            cfg.observe(Phase::Failed);
            assert_eq!(calls, 1);
            assert_eq!(original, load(&cfg));
            assert_eq!(
                serde_json::from_slice::<Value>(&out).unwrap(),
                json!({"type":"error","requestId":null,"code":"upgrade_failed"})
            );
            let run = &diagnostics::report(&cfg.state)["run"];
            assert_eq!(run["phase"], "upgrade_failed");
            let at = run["last_failure"]["at"].as_u64().unwrap();
            let log =
                fs::read_to_string(cfg.state.join(format!("watch-{}.jsonl", at / 86_400))).unwrap();
            let row: Value = serde_json::from_str(log.lines().last().unwrap()).unwrap();
            fs::remove_dir_all(&cfg.state).unwrap();
            assert_eq!(run["last_failure"]["upgrade"], expected);
            assert_eq!(
                row,
                json!({"phase":"upgrade_failed","at":at,"upgrade":expected})
            );
            assert!(!err.contains("Check the signed connection"));
            for private in [
                ID,
                "private-cookie",
                "private-body",
                "private-host",
                "fixture-key",
            ] {
                assert!(!format!("{err}{run}{log}").contains(private));
            }
        }
    }

    #[test]
    fn stored_key_is_explicit_and_cannot_mix_with_catalog_key() {
        let args = [
            "--session",
            "--family",
            "Test",
            "--state-dir",
            "/private/watch",
            "--nyxid-slug",
            "official",
            "--nyxid-subject",
            "alice",
            "--nyxid-service",
            "personal",
        ];
        let parse = |extra: &[&str]| {
            Config::parse_with(args.iter().chain(extra).map(|v| v.to_string()), |_| {
                panic!("unexpected key read")
            })
        };
        assert!(!parse(&[]).unwrap().stored_key);
        assert!(parse(&["--stored-key"]).unwrap().stored_key);
        assert!(parse(&["--stored-key", "--catalog-key"]).is_err());
    }

    #[test]
    fn stored_key_uses_only_its_connection_and_never_requests_account_access() {
        let mut cfg = fixture();
        cfg.slug = Some("official".into());
        cfg.service = Some("personal".into());
        let flat = json!({"id":"alice","credential_type":"agent_key","status":"active",
            "scopes":["proxy"],"allow_all_services":false,"allowed_service_ids":["personal"]});
        assert!(require_login(&cfg, &mut |_| output(flat.clone())).is_err());
        let mut denied_calls = 0;
        let mut unselected = cfg.clone();
        assert!(authorize(&mut unselected, &mut |cmd| {
            denied_calls += 1;
            isolated_credentials(cmd, false);
            output(json!({"id":"alice","auth":{"kind":"agent_key","api_key":{
                "owner_type":"personal","owner_id":"alice","scopes":"proxy",
                "allow_all_services":false,"allowed_service_ids":["personal"]}}}))
        })
        .is_err());
        assert_eq!(denied_calls, 1);
        cfg.stored_key = true;
        assert!(require_login(&cfg, &mut |_| output(json!({"id":"alice"}))).is_err());
        assert_eq!(
            require_login(&cfg, &mut |_| output(flat.clone()))
                .unwrap()
                .as_deref(),
            Some("personal")
        );
        for (field, bad) in [
            ("status", json!("revoked")),
            ("id", json!("other")),
            ("scopes", json!([])),
        ] {
            let mut invalid = flat.clone();
            invalid[field] = bad;
            assert!(require_login(&cfg, &mut |_| output(invalid.clone())).is_err());
        }
        let key = json!({"owner_type":"personal","owner_id":"alice","scopes":"proxy",
            "allow_all_services":false,"allowed_service_ids":["personal"]});
        for (field, bad) in [
            ("owner_type", json!("organization")),
            ("owner_id", json!("other")),
            ("scopes", json!("proxy account:read")),
            ("allow_all_services", json!(true)),
            ("allow_all_services", Value::Null),
            ("allowed_service_ids", json!(["other"])),
            ("allowed_service_ids", json!(["personal", "other"])),
        ] {
            let mut grant = key.clone();
            grant[field] = bad;
            let err = authorize(&mut cfg.clone(), &mut |cmd| {
                assert_eq!(cmd.get_args().next().unwrap(), "whoami");
                output(json!({"id":"alice","auth":{"kind":"agent_key","api_key":grant}}))
            })
            .unwrap_err()
            .to_string();
            assert!(
                err.contains("Agent Key") && !err.contains("nyxid login"),
                "{err}"
            );
        }
        let mut calls = 0;
        authorize(&mut cfg, &mut |cmd| {
            calls += 1;
            match calls {
                1 => output(json!({"auth":{"kind":"agent_key","api_key":key}})),
                2 => {
                    assert_eq!(cmd.get_program(), "curl");
                    output(json!({"agentService":{"catalogSlug":"official","id":"service"}}))
                }
                3 => {
                    assert_eq!(
                        cmd.get_args().collect::<Vec<_>>(),
                        [
                            "proxy",
                            "request",
                            "official",
                            "api/v1/me",
                            "--method",
                            "GET",
                            "--via-service",
                            "personal",
                            "--output",
                            "json",
                        ]
                    );
                    output(json!({"subject":"alice","serviceId":"service"}))
                }
                _ => panic!("unexpected account lookup"),
            }
        })
        .unwrap();
        assert_eq!(calls, 3);
        assert_eq!(
            cfg.service.as_deref(),
            Some("agent:personal:official:service")
        );
        let mut c = bound(&cfg, History::default());
        let session = c.journal().session.clone();
        for token in [ID, "25e68a84-1f4b-4f6b-9706-e43542b1c316"] {
            c.connect(HOST, &mut Vec::new(), &mut |cmd| {
                if cmd.get_args().next().unwrap() == "whoami" {
                    return output(flat.clone());
                }
                let path = format!("api/v1/research/access?session={session}");
                assert_eq!(cmd.get_args().collect::<Vec<_>>(), [
                    "proxy", "request", "official", &path, "--method", "GET",
                    "--via-service", "personal", "--output", "json",
                ]);
                output(json!({"version":2,"session":session,"subject":"alice","serviceId":"service","expiresIn":30,"ticket":token}))
            }, |_, ticket| {assert_eq!(ticket, token); Ok(())},true,no_wait).unwrap().unwrap();
        }
        let err = c
            .connect::<(), _>(
                HOST,
                &mut Vec::new(),
                &mut |_| denied(403),
                |_, _| panic!("unauthorized socket"),
                true,
                no_wait,
            )
            .unwrap_err()
            .to_string();
        assert!(err.contains("Agent Key") && !err.contains("nyxid login"));
        cleanup(&cfg);
    }

    fn no_wait(_: &mut Client<'_>, _: &mut Vec<u8>, _: Duration) -> Result<bool> {
        panic!("unexpected retry")
    }

    fn cli_failure(exit: i32, stderr: Value) -> io::Result<Output> {
        Ok(Output {
            status: std::process::ExitStatus::from_raw(exit << 8),
            stdout: Vec::new(),
            stderr: serde_json::to_vec(&stderr).unwrap(),
        })
    }

    #[test]
    fn reconnect_recovers_profile_and_ticket_reads_on_the_original_route() {
        let mut cfg = routed_watch(false);
        cfg.start_diagnostics();
        let mut client = bound(&cfg, History::default());
        let mut out = vec![];
        let hello = client.hello().unwrap();
        client.frame(json!({"type":"ready","requestId":hello["requestId"],"version":2,"session":hello["session"],"tasks":["review"]}), &mut out).unwrap();
        let mut offer = offer("accepted");
        offer["delivery"]["candidate"] =
            json!({"id":"A","task":"review","event_id":"review:A:pending"});
        client.frame(offer, &mut out).unwrap();
        let pending = command(&mut client, &format!("complete original {ID}"));
        let before = load(&cfg);
        assert_eq!(
            before.dispatch.as_ref().unwrap().unresolved.as_ref(),
            Some(&pending)
        );
        let session = client.journal().session.clone();
        client.ready = false;
        let mut reads = 0;
        let mut execute = |cmd: &mut Command| {
            reads += 1;
            if cmd.get_args().next().unwrap() == "whoami" {
                isolated_credentials(cmd, false);
                assert_eq!(
                    cmd.get_args().collect::<Vec<_>>(),
                    ["whoami", "--output", "json"]
                );
                if reads == 1 {
                    return cli_failure(
                        1,
                        json!({"error":"cli_error","diagnostic":{"stage":"connect","causes":["tls handshake eof","private-host"]}}),
                    );
                }
                return output(json!({"id":"alice"}));
            }
            check_proxy(
                cmd,
                false,
                &format!("api/v1/research/access?session={session}"),
                None,
            );
            if reads == 3 {
                return cli_failure(
                    1,
                    json!({"error":"cli_error","diagnostic":{"stage":"request","timeout":"request"}}),
                );
            }
            output(
                json!({"version":2,"session":session,"subject":"alice","serviceId":"service","expiresIn":30,"ticket":ID}),
            )
        };
        let mut frames = vec![];
        let mut waits = vec![];
        let result = client.connect(
            HOST,
            &mut frames,
            &mut execute,
            |host, ticket| {
                assert_eq!((host, ticket), (HOST, ID));
                Ok(())
            },
            true,
            |_, _, delay| {
                let failure = diagnostics::report(&cfg.state)["run"]["last_failure"].clone();
                waits.push((delay.as_secs(), failure["access"].clone()));
                assert_eq!(load(&cfg), before);
                Ok(false)
            },
        );
        assert_eq!(result.unwrap(), Some(()));
        assert_eq!(reads, 5);
        assert_eq!(
            waits,
            [
                (2, json!({"stage":"profile","reason":"transport"})),
                (4, json!({"stage":"ticket","reason":"transport"})),
            ]
        );
        assert!(frames.is_empty());
        let hello = client.hello().unwrap();
        assert_eq!(hello["session"], session);
        client.frame(json!({"type":"ready","requestId":hello["requestId"],"version":2,"session":session,"tasks":["review"]}), &mut out).unwrap();
        assert_eq!(client.history, before);
        assert_eq!(load(&cfg), before);
        assert_eq!(
            diagnostics::report(&cfg.state)["run"]["last_failure"],
            Value::Null
        );
        fs::remove_dir_all(&cfg.state).unwrap();
    }

    #[test]
    fn authorization_backoff_is_bounded_and_obeys_stop_without_replaying_commands() {
        for (reconnect, stop, expected) in [
            (false, false, vec![]),
            (true, false, vec![2, 4, 8]),
            (true, true, vec![2]),
        ] {
            let mut cfg = routed_watch(true);
            cfg.start_diagnostics();
            let mut client = bound(&cfg, History::default());
            let session = client.journal().session.clone();
            let mut frames = vec![];
            let mut attempts = 0;
            let mut delays = vec![];
            let (mut input, mut writer) = coordinator_input();
            writer.write_all(b"stop\n").unwrap();
            let result = client.connect::<(),_>(HOST, &mut frames, &mut |cmd| {
                attempts += 1;
                assert!(attempts <= 4);
                check_proxy(cmd, true, &format!("api/v1/research/access?session={session}"), None);
                cli_failure(1, json!({"error":"cli_error","diagnostic":{"stage":"connect","causes":["private-host"]}}))
            },|_,_| panic!("no valid ticket"),reconnect,|client, output, delay| {
                delays.push(delay.as_secs());
                if stop {
                    return client.wait_to_reconnect(&mut input,output,Instant::now()+delay);
                }
                Ok(false)
            });
            assert_eq!(delays, expected);
            if stop {
                assert_eq!(attempts, 1);
                assert_eq!(result.unwrap(), None);
                assert!(!String::from_utf8(frames)
                    .unwrap()
                    .contains("identity_unavailable"));
            } else {
                assert_eq!(attempts, 1 + expected.len());
                let err = result.unwrap_err().to_string();
                assert!(err.contains(&format!("after {} retries", expected.len())));
                assert!(!err.contains("private-host"));
                assert_eq!(
                    serde_json::from_slice::<Value>(&frames).unwrap(),
                    error(None, "identity_unavailable")
                );
            }
            assert_eq!(load(&cfg), client.history);
            fs::remove_dir_all(&cfg.state).unwrap();
        }
    }

    #[test]
    fn terminal_access_failures_override_transient_hints_and_redact_private_data() {
        let mut cfg = routed_watch(true);
        cfg.start_diagnostics();
        let mut client = bound(&cfg, History::default());
        let mut conflict = cli_failure(
            1,
            json!({"error":"cli_error","diagnostic":{"stage":"connect"}}),
        )
        .unwrap();
        conflict.stdout = b"private-host".to_vec();
        for (reply, reason) in [
            (
                cli_failure(
                    1,
                    json!({"error":"http_error","status":401,"body":"private-host"}),
                ),
                "unauthorized",
            ),
            (
                cli_failure(
                    1,
                    json!({"error":"cli_error","diagnostic":{"stage":"connect","http_status":403}}),
                ),
                "forbidden",
            ),
            (
                cli_failure(
                    3,
                    json!({"error":"cli_error","diagnostic":{"stage":"connect"}}),
                ),
                "unauthorized",
            ),
            (
                cli_failure(1, json!({"error":"cli_error","diagnostic":{"stage":"tls"}})),
                "unknown",
            ),
            (
                cli_failure(
                    1,
                    json!({"error":"cli_error","message":"tls handshake eof"}),
                ),
                "unknown",
            ),
            (Ok(conflict), "unknown"),
            (Err(io::ErrorKind::NotFound.into()), "unknown"),
            (
                output(json!({"subject":"private-host","ticket":ID})),
                "invalid_response",
            ),
        ] {
            let mut reply = Some(reply);
            let mut frames = vec![];
            let err = client
                .connect::<(), _>(
                    HOST,
                    &mut frames,
                    &mut |_| reply.take().unwrap(),
                    |_, _| panic!("unexpected socket"),
                    true,
                    no_wait,
                )
                .unwrap_err();
            assert!(reply.is_none());
            let failure = &diagnostics::report(&cfg.state)["run"]["last_failure"];
            assert_eq!(failure["access"], json!({"stage":"ticket","reason":reason}));
            let at = failure["at"].as_u64().unwrap();
            let log =
                fs::read_to_string(cfg.state.join(format!("watch-{}.jsonl", at / 86_400))).unwrap();
            let last: Value = serde_json::from_str(log.lines().last().unwrap()).unwrap();
            assert_eq!(last, *failure);
            assert_eq!(
                serde_json::from_slice::<Value>(&frames).unwrap(),
                error(None, "identity_unavailable")
            );
            for private in [ID, "fixture-key", "private-host", &client.journal().session] {
                assert!(!format!("{err}{failure}{log}").contains(private));
            }
        }
        fs::remove_dir_all(&cfg.state).unwrap();
    }

    #[test]
    fn reconnect_rejects_profile_changes_before_ticket_and_keeps_pending() {
        for stored in [false, true] {
            let mut cfg = routed_watch(false);
            cfg.stored_key = stored;
            if stored {
                cfg.agent_connection = Some("personal".into());
                cfg.service = Some("agent:personal:official:service".into());
            }
            let mut client = bound(&cfg, History::default());
            client
                .remember(Some(json!({"type":"claim","requestId":ID})))
                .unwrap();
            let snapshot = load(&cfg);
            let mut calls = 0;
            let result = client.connect::<(),_>(HOST, &mut Vec::new(), &mut |cmd| {
                calls += 1;
                assert_eq!(cmd.get_args().next().unwrap(), "whoami");
                isolated_credentials(cmd, false);
                if stored { output(json!({"id":"alice"})) } else {
                    output(json!({"id":"alice","credential_type":"agent_key","status":"active",
                        "scopes":["proxy"],"allow_all_services":false,"allowed_service_ids":["personal"]}))
                }
            }, |_, _| panic!("unexpected socket"),true,no_wait);
            assert!(result.is_err());
            assert_eq!(calls, 1);
            assert_eq!(snapshot, load(&cfg));
            cleanup(&cfg);
        }
    }

    #[test]
    fn both_routes_pin_authority_across_ready_reconnect_activity_and_claim() {
        for catalog in [false, true] {
            let mut cfg = routed_watch(catalog);
            let binding = if catalog {
                "catalog:official:service"
            } else {
                "personal"
            };
            assert_eq!(cfg.service.as_deref(), Some(binding));
            assert_eq!(cfg.signed_service.as_deref(), Some("service"));
            let mut c = bound(&cfg, History::default());
            let session = c.journal().session.clone();
            let mut out = Vec::new();
            let mut reads = 0;
            let mut previous = None;
            for token in [ID, "25e68a84-1f4b-4f6b-9706-e43542b1c316"] {
                c.connect(HOST, &mut out, &mut |cmd| {
                    reads += 1;
                    if !catalog && cmd.get_args().next().unwrap() == "whoami" {
                        return output(json!({"id":"alice"}));
                    }
                    check_proxy(cmd, catalog, &format!("api/v1/research/access?session={session}"), None);
                    output(json!({"version":2,"session":session,"subject":"alice","serviceId":"service","expiresIn":30,"ticket":token}))
                }, |host, actual| {
                    assert_eq!((host, actual), (HOST, token));
                    Ok(())
                },true,no_wait).unwrap().unwrap();
                let hello = c.hello().unwrap();
                assert!(!c.ready);
                assert_eq!(hello["clientVersion"], env!("CARGO_PKG_VERSION"));
                assert_eq!(hello["session"], session);
                assert_ne!(previous.as_ref(), Some(&hello["requestId"]));
                previous = Some(hello["requestId"].clone());
                c.frame(
                    json!({"type":"ready","requestId":hello["requestId"],"version":2,
                    "session":session,"tasks":["review"]}),
                    &mut out,
                )
                .unwrap();
                assert!(c.ready);
                assert!(!fs::read_to_string(cfg.state.join("events.json"))
                    .unwrap()
                    .contains(token));
            }
            assert_eq!(reads, if catalog { 2 } else { 4 });
            write_disclosure(&cfg.state);
            let mut accepted = offer("accepted");
            accepted["delivery"]["candidate"] =
                json!({"id":"A","task":"review","event_id":"review:A:pending"});
            c.frame(accepted, &mut out).unwrap();
            let mut calls = 0;
            c.control("claim receipt", &mut out, &mut |cmd| {
                calls += 1;
                match calls {
                    1 => {
                        check_proxy(cmd, catalog, "api/v1/me", None);
                        output(json!({"subject":"alice","serviceId":"service"}))
                    }
                    2 => {
                        check_proxy(cmd, catalog, "api/v1/account/agent-activity", None);
                        output(json!({"papers":[]}))
                    }
                    3 => {
                        check_proxy(
                            cmd,
                            catalog,
                            "api/v1/papers/review-task?trees=true",
                            Some(&cfg.state),
                        );
                        let saved = serde_json::to_value(load(&cfg)).unwrap();
                        assert_eq!(saved["claim"]["service"], binding);
                        assert!(saved["claim"]["response"].is_null());
                        output(json!({"paper":{"id":"B"},"assignmentId":"assigned"}))
                    }
                    _ => panic!("duplicate claim"),
                }
            })
            .unwrap();
            assert_eq!(calls, 3);
            assert!(String::from_utf8(out)
                .unwrap()
                .contains("\"status\":\"assigned\""));
            let mut saved = load(&cfg);
            assert_eq!(saved.dispatch.as_ref().unwrap().service, binding);
            assert!(!serde_json::to_string(&saved)
                .unwrap()
                .contains("fixture-key"));
            bind(&cfg, &mut saved, HOST).unwrap();
            for wrong in [
                "personal",
                "catalog:official:service",
                "catalog:other:service",
                "catalog:official:other",
            ] {
                if binding != wrong {
                    cfg.service = Some(wrong.into());
                    assert!(bind(&cfg, &mut saved, HOST).is_err());
                    assert!(claim::finish(&cfg, &mut saved, "receipt", false).is_err());
                }
            }
            assert_eq!(saved, load(&cfg));
            fs::remove_file(cfg.state.join("claim.json")).unwrap();
            cleanup(&cfg);
        }
    }

    #[test]
    fn catalog_access_denial_or_mismatch_cannot_open_a_socket_or_replace_pending_work() {
        let cfg = routed_watch(true);
        let mut c = bound(&cfg, History::default());
        c.remember(Some(json!({"requestId":"pending"}))).unwrap();
        let snapshot = load(&cfg);
        let session = c.journal().session.clone();
        let access = json!({"version":2,"session":session,"subject":"alice","serviceId":"service","expiresIn":30,"ticket":ID});
        let mut failures = vec![denied(401), denied(403)];
        for (key, value) in [
            ("session", json!(ID)),
            ("subject", json!("other")),
            ("serviceId", json!("personal")),
            ("ticket", Value::Null),
        ] {
            let mut bad = access.clone();
            bad[key] = value;
            failures.push(output(bad));
        }
        for response in failures {
            let mut response = Some(response);
            let mut out = Vec::new();
            let err = c
                .connect::<(), _>(
                    HOST,
                    &mut out,
                    &mut |cmd| {
                        check_proxy(
                            cmd,
                            true,
                            &format!("api/v1/research/access?session={session}"),
                            None,
                        );
                        response.take().unwrap()
                    },
                    |_, _| panic!("socket opened without a valid ticket"),
                    true,
                    no_wait,
                )
                .unwrap_err()
                .to_string();
            assert!(response.is_none());
            assert!(!err.contains("nyxid login") && !err.contains("fixture-key"));
            assert_eq!(
                serde_json::from_slice::<Value>(&out).unwrap(),
                error(None, "identity_unavailable")
            );
            assert_eq!(snapshot, load(&cfg));
        }
        let mut broken = load(&cfg);
        broken.dispatch.as_mut().unwrap().session = "invalid".into();
        assert!(bind(&cfg, &mut broken, HOST).is_err());
        assert!(bind(&cfg, &mut load(&cfg), STAGING).is_err());
        cleanup(&cfg);
    }

    #[test]
    fn catalog_claim_denials_block_reads_and_keep_a_lost_write_pending() {
        let cfg = routed_watch(true);
        write_disclosure(&cfg.state);
        let mut c = bound(&cfg, History::default());
        for (stop, expected) in [(1, "blocked"), (2, "blocked"), (3, "uncertain")] {
            let mut calls = 0;
            let status = claim::request(&cfg, &mut c.history, true, "receipt", &mut |cmd| {
                calls += 1;
                let path = [
                    "api/v1/me",
                    "api/v1/account/agent-activity",
                    "api/v1/papers/review-task?trees=true",
                ][calls - 1];
                check_proxy(cmd, true, path, (calls == 3).then_some(cfg.state.as_path()));
                if calls == stop {
                    return denied(403);
                }
                output(if calls == 1 {
                    json!({"subject":"alice","serviceId":"service"})
                } else {
                    json!({"papers":[]})
                })
            })
            .unwrap();
            assert_eq!((status, calls), (expected, stop));
            assert_eq!(load(&cfg).claim.is_some(), stop == 3);
        }
        let mut resumed = bound(&cfg, load(&cfg));
        assert_eq!(
            claim::request(&cfg, &mut resumed.history, true, "again", &mut |_| panic!(
                "replayed write"
            ))
            .unwrap(),
            "blocked"
        );
        assert!(claim::finish(&cfg, &mut resumed.history, "receipt", false).is_err());
        claim::finish(&cfg, &mut resumed.history, "receipt", true).unwrap();
        fs::remove_file(cfg.state.join("claim.json")).unwrap();
        cleanup(&cfg);
    }

    fn coordinator_input() -> (File, std::os::unix::net::UnixStream) {
        let (input, writer) = std::os::unix::net::UnixStream::pair().unwrap();
        (File::from(std::os::fd::OwnedFd::from(input)), writer)
    }

    fn dispatch_request(peer: &UnixDatagram) -> Value {
        let mut buf = [0; 1024];
        let len = peer.recv(&mut buf).unwrap();
        serde_json::from_slice(&buf[..len]).unwrap()
    }

    fn mock_dispatch_ready(peer: &UnixDatagram, events: &mut impl io::BufRead, session: &str) {
        let hello = dispatch_request(peer);
        assert_eq!(hello["type"], "subscribe");
        assert_eq!(hello["family"], "Custom Family");
        assert_eq!(hello["session"], session);
        let ready = json!({"type":"ready","requestId":hello["requestId"],"version":2,
            "session":hello["session"],"tasks":hello["tasks"]});
        peer.send(&serde_json::to_vec(&ready).unwrap()).unwrap();
        let mut line = String::new();
        events.read_line(&mut line).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), ready);
    }

    #[test]
    fn backoff_rejects_each_complete_line_and_keeps_its_deadline() {
        let cfg = fixture();
        let mut client = start(&cfg, History::default());
        let (mut input, mut writer) = coordinator_input();
        let mut chunk = b"status probe1\nstatus probe2\n".to_vec();
        chunk.resize(512 - b"status sp".len(), b' ');
        chunk.extend_from_slice(b"status split\n");
        writer.write_all(&chunk).unwrap();

        let mut output = Vec::new();
        let deadline = Instant::now() + Duration::from_millis(100);
        let stopped = client
            .wait_to_reconnect(&mut input, &mut output, deadline)
            .unwrap();
        cleanup(&cfg);

        let events: Vec<Value> = serde_json::Deserializer::from_slice(&output)
            .into_iter()
            .collect::<serde_json::Result<_>>()
            .unwrap();
        assert_eq!(
            events,
            ["probe1", "probe2", "split"]
                .map(|id| json!({"type":"error","requestId":id,"code":"not_ready"}))
        );
        assert!(!stopped);
        assert!(Instant::now() >= deadline);
    }

    #[test]
    fn reconnect_preserves_partial_input_and_the_sent_unresolved_request() {
        use std::os::unix::net::UnixStream;

        let cfg = fixture();
        let mut client = start(&cfg, History::default());
        client.frame(offer("received"), &mut Vec::new()).unwrap();
        let session = client.journal().session.clone();
        let timeout = Some(Duration::from_secs(2));
        let (mut input, mut writer) = coordinator_input();
        let (mut output, observer) = UnixStream::pair().unwrap();
        observer.set_read_timeout(timeout).unwrap();
        let mut events = io::BufReader::new(observer);
        let (channel, peer) = UnixDatagram::pair().unwrap();
        peer.set_read_timeout(timeout).unwrap();
        let (mut writer, mut events, pending) = thread::scope(|scope| {
            let session = &session;
            let server = scope.spawn(move || {
                mock_dispatch_ready(&peer, &mut events, session);
                write!(writer, "accept sent {ID}\nstatus before-").unwrap();
                let pending = dispatch_request(&peer);
                peer.send(&[]).unwrap();
                (writer, events, pending)
            });
            let stopped = client
                .converse(
                    &channel,
                    &AtomicBool::new(false),
                    &mut input,
                    &mut output,
                    &mut None,
                )
                .unwrap();
            let server_result = server.join().unwrap();
            assert!(!stopped);
            server_result
        });
        assert_eq!(
            pending,
            json!({"type":"accept","requestId":"sent","deliveryId":ID})
        );
        assert_eq!(
            load(&cfg).dispatch.unwrap().unresolved,
            Some(pending.clone())
        );

        let mut local_output = Vec::new();
        write!(writer, "disconnect\nskip offline {ID}\nstatus after-").unwrap();
        assert!(!client
            .wait_to_reconnect(
                &mut input,
                &mut local_output,
                Instant::now() + Duration::from_millis(100),
            )
            .unwrap());
        let rejected: Vec<Value> = serde_json::Deserializer::from_slice(&local_output)
            .into_iter()
            .collect::<serde_json::Result<_>>()
            .unwrap();
        assert_eq!(
            rejected,
            ["before-disconnect", "offline"]
                .map(|id| json!({"type":"error","requestId":id,"code":"not_ready"}))
        );
        assert_eq!(
            load(&cfg).dispatch.unwrap().unresolved,
            Some(pending.clone())
        );

        let (channel, peer) = UnixDatagram::pair().unwrap();
        peer.set_read_timeout(timeout).unwrap();
        thread::scope(|scope| {
            let server = scope.spawn(move || {
                mock_dispatch_ready(&peer, &mut events, &session);
                writer.write_all(b"reconnect\nstop\n").unwrap();
                assert_eq!(
                    dispatch_request(&peer),
                    json!({"type":"status","requestId":"after-reconnect"})
                );
            });
            assert!(client
                .converse(
                    &channel,
                    &AtomicBool::new(false),
                    &mut input,
                    &mut output,
                    &mut None
                )
                .unwrap());
            server.join().unwrap();
        });
        assert_eq!(load(&cfg).dispatch.unwrap().unresolved, Some(pending));
        cleanup(&cfg);
    }

    #[test]
    fn backoff_exits_on_a_complete_stop_or_eof() {
        let cfg = fixture();
        let mut client = start(&cfg, History::default());
        let (mut input, mut writer) = coordinator_input();
        let mut output = Vec::new();
        writer.write_all(b" st").unwrap();
        assert!(!client
            .wait_to_reconnect(
                &mut input,
                &mut output,
                Instant::now() + Duration::from_millis(100),
            )
            .unwrap());
        assert!(output.is_empty());
        writer.write_all(b"op\r\nstatus ignored\n").unwrap();
        assert!(client
            .wait_to_reconnect(&mut input, &mut output, Instant::now() + IDLE_TIMEOUT)
            .unwrap());
        assert!(output.is_empty());

        let (mut input, mut writer) = coordinator_input();
        writer.write_all(b"status incomplete").unwrap();
        drop(writer);
        assert!(client
            .wait_to_reconnect(&mut input, &mut output, Instant::now() + IDLE_TIMEOUT)
            .unwrap());
        assert!(output.is_empty());
        cleanup(&cfg);
    }

    #[test]
    fn stable_session_is_unique_per_directory_and_bound_to_ready() {
        let cfg = fixture();
        let other = fixture();
        let mut first = start(&cfg, History::default());
        let mut second = start(&other, History::default());
        let mut resumed = start(&cfg, load(&cfg));
        let a = first.hello().unwrap();
        let b = second.hello().unwrap();
        let retry = resumed.hello().unwrap();
        assert_eq!(a["version"], 2);
        assert_ne!(a["session"], b["session"]);
        assert_eq!(a["session"], retry["session"]);
        assert_ne!(a["requestId"], retry["requestId"]);
        for (version, session) in [
            (1, a["session"].clone()),
            (2, b["session"].clone()),
            (2, Value::Null),
        ] {
            let req = first.hello().unwrap();
            let bad = json!({"type":"ready","version":version,"session":session,
                "requestId":req["requestId"],"tasks":req["tasks"]});
            assert!(first.frame(bad, &mut vec![]).is_err());
            assert!(!first.ready);
        }
        cleanup(&cfg);
        cleanup(&other);
    }

    #[test]
    fn validates_ticket_and_pins_state_before_recovery() {
        let config = fixture();
        let route = "25e68a84-1f4b-4f6b-9706-e43542b1c316";
        let access = json!({"version":2,"session":route,"subject":"alice","serviceId":"service","expiresIn":30,"ticket":ID});
        let get = |payload: Value| {
            ticket(&config, route, &mut |cmd| {
                assert_eq!(cmd.get_program(), "nyxid");
                assert_eq!(
                    cmd.get_args().collect::<Vec<_>>(),
                    [
                        "proxy",
                        "request",
                        "lean4human",
                        "api/v1/research/access?session=25e68a84-1f4b-4f6b-9706-e43542b1c316",
                        "--method",
                        "GET",
                        "--via-service",
                        "service",
                        "--output",
                        "json"
                    ]
                );
                Ok(Output {
                    status: std::process::ExitStatus::from_raw(0),
                    stdout: serde_json::to_vec(&payload).unwrap(),
                    stderr: vec![],
                })
            })
        };
        assert_eq!(get(access.clone()).unwrap(), ID);
        let mut catalog = config.clone();
        catalog.slug = Some("lean4human-2".into());
        catalog.signed_service = Some("canonical".into());
        assert!(ticket(&catalog, route, &mut |_| Ok(Output {
            status: std::process::ExitStatus::from_raw(0),
            stdout: serde_json::to_vec(&access).unwrap(),
            stderr: vec![],
        }))
        .is_err());
        let mut signed = access.clone();
        signed["serviceId"] = json!("canonical");
        assert_eq!(
            ticket(&catalog, route, &mut |cmd| {
                assert_eq!(cmd.get_args().nth(2).unwrap(), "lean4human-2");
                assert_eq!(cmd.get_args().nth(7).unwrap(), "service");
                Ok(Output {
                    status: std::process::ExitStatus::from_raw(0),
                    stdout: serde_json::to_vec(&signed).unwrap(),
                    stderr: vec![],
                })
            })
            .unwrap(),
            ID
        );
        for (k, v) in [
            ("subject", json!("bob")),
            ("serviceId", json!("other")),
            ("ticket", json!("untrusted")),
            ("version", json!(1)),
            ("session", json!(ID)),
            ("session", Value::Null),
            ("expiresIn", json!(0)),
        ] {
            let mut bad = access.clone();
            bad[k] = v;
            assert!(get(bad).is_err());
        }
        let mut c = start(&config, History::default());
        assert!(!serde_json::to_string(&load(&config)).unwrap().contains(ID));
        assert!(bind(&config, &mut c.history, STAGING).is_err());
        let other = Config {
            subject: Some("bob".into()),
            ..config.clone()
        };
        assert!(bind(&other, &mut c.history, HOST).is_err());
        cleanup(&config);
    }

    #[test]
    fn persists_before_received_and_reconciles_lost_and_late_receipts() {
        let config = fixture();
        let mut out = vec![];
        let mut c = start(&config, History::default());
        let seen = c.frame(offer("offered"), &mut out).unwrap().unwrap();
        assert_eq!(seen["type"], "received");
        assert_eq!(
            load(&config).dispatch.unwrap().unresolved,
            Some(seen.clone())
        );
        let mut c = start(&config, load(&config));
        assert_eq!(
            c.frame(offer("received"), &mut out).unwrap(),
            Some(seen.clone())
        );
        c.frame(reply(&seen, "received"), &mut out).unwrap();
        let accept = command(&mut c, &format!("accept work-1 {ID}"));
        assert_eq!(accept["type"], "accept");
        assert_eq!(
            command(&mut c, &format!("skip work-2 {ID}"))["code"],
            "busy"
        );
        let mut c = start(&config, load(&config));
        assert_eq!(
            c.frame(offer("accepted"), &mut out).unwrap(),
            Some(accept.clone())
        );
        c.frame(reply(&accept, "accepted"), &mut out).unwrap();
        c.frame(reply(&seen, "received"), &mut out).unwrap();
        assert_eq!(c.journal().current.as_ref().unwrap().state, "accepted");
        let complete = command(&mut c, &format!("complete finished {ID}"));
        c.frame(reply(&complete, "completed"), &mut out).unwrap();
        assert!(load(&config).pending.is_none());
        assert!(String::from_utf8(out).unwrap().contains("stale_receipt"));
        cleanup(&config);
    }

    #[test]
    fn diagnostics_keep_offers_and_real_assignments_separate_after_takeover() {
        use std::os::unix::process::ExitStatusExt;
        let mut cfg = fixture();
        cfg.start_diagnostics();
        let read = || diagnostics::report(&cfg.state);
        let mut c = start(&cfg, History::default());
        let mut out = vec![];
        let req = command(&mut c, "subscribe s2 review");
        c.frame(
            json!({"type":"ready","version":2,"session":req["session"],"requestId":"s2","tasks":req["tasks"]}),
            &mut out,
        )
        .unwrap();
        let report = read();
        assert_eq!(report["run"]["tasks"], json!(["review"]));
        assert_eq!(report["run"]["mode"], "interactive");
        assert_eq!(report["run"]["phase"], "websocket_ready");
        let mut offer = offer("offered");
        offer["delivery"]["candidate"] =
            json!({"id":"A","task":"review","event_id":"review:A:pending"});
        let received = c.frame(offer.clone(), &mut out).unwrap().unwrap();
        assert_eq!(read()["work"]["dispatch"]["unresolved"], true);
        let mut receipt = reply(&received, "received");
        receipt["delivery"]["candidate"] = offer["delivery"]["candidate"].clone();
        c.frame(receipt, &mut out).unwrap();
        let accept = command(&mut c, &format!("accept ok {ID}"));
        let mut receipt = reply(&accept, "accepted");
        receipt["delivery"]["candidate"] = offer["delivery"]["candidate"].clone();
        c.frame(receipt, &mut out).unwrap();
        let mut input = private_file(&cfg.state.join("claim.json")).unwrap();
        writeln!(input,"{}",json!({"agentDisclosure":{"agents":[{"tool":"fixture","model":"fixture-v1","role":"review"}]}})).unwrap();
        let mut calls = 0;
        c.control("claim private-id", &mut out, &mut |cmd| {
            calls += 1;
            let response = match cmd.get_args().nth(3).unwrap().to_str().unwrap() {
                "api/v1/me" => json!({"subject":"alice","serviceId":"service"}),
                "api/v1/account/agent-activity" => json!({"papers":[]}),
                "api/v1/papers/review-task?trees=true" => {
                    json!({"paper":{"id":"B"},"assignmentId":"sensitive"})
                }
                _ => panic!("unexpected external command"),
            };
            Ok(Output {
                status: std::process::ExitStatus::from_raw(0),
                stdout: response.to_string().into_bytes(),
                stderr: vec![],
            })
        })
        .unwrap();
        assert_eq!(calls, 3);
        let snapshot = fs::read(cfg.state.join("events.json")).unwrap();
        let report = read();
        assert_eq!(report["work"]["dispatch"]["state"], "accepted");
        assert_eq!(report["work"]["dispatch"]["unresolved"], false);
        assert_eq!(report["work"]["candidate"]["id"], "A");
        assert_eq!(report["work"]["claim"]["round"], "B");
        for private in [ID, "private-id", "sensitive", "alice", "service"] {
            assert!(!report.to_string().contains(private));
        }
        assert!(c.frame(error(None, "superseded"), &mut out).is_err());
        cfg.observe(Phase::Failed);
        assert_eq!(read()["run"]["phase"], "superseded");
        assert_eq!(read()["work"], report["work"]);
        assert_eq!(fs::read(cfg.state.join("events.json")).unwrap(), snapshot);
        fs::remove_file(cfg.state.join("run.json")).unwrap();
        fs::remove_file(cfg.state.join("claim.json")).unwrap();
        fs::remove_dir_all(&cfg.state).unwrap();
    }

    #[test]
    fn releases_closed_review_without_changing_the_dispatch_protocol() {
        let cfg = fixture();
        let mut c = start(&cfg, History::default());
        let mut out = vec![];
        let subscribe = command(&mut c, "subscribe review-only review");
        c.frame(
            json!({"type":"ready","version":2,"session":subscribe["session"],
                "requestId":"review-only","tasks":subscribe["tasks"]}),
            &mut out,
        )
        .unwrap();
        let mut offered = offer("offered");
        offered["delivery"]["candidate"] =
            json!({"id":"A","task":"review","event_id":"review:A:pending"});
        let received = c.frame(offered.clone(), &mut out).unwrap().unwrap();
        let mut receipt = reply(&received, "received");
        receipt["delivery"]["candidate"] = offered["delivery"]["candidate"].clone();
        c.frame(receipt, &mut out).unwrap();
        let accepted = command(&mut c, &format!("accept begin {ID}"));
        let mut receipt = reply(&accepted, "accepted");
        receipt["delivery"]["candidate"] = offered["delivery"]["candidate"].clone();
        c.frame(receipt, &mut out).unwrap();
        let snapshot = serde_json::to_value(&c.history).unwrap();

        for (response, active, fail, releases, expected_reads) in [
            (Value::Null, false, false, false, 0),
            (
                json!({"paper":{"id":"B"},"assignmentId":"ticket"}),
                true,
                false,
                false,
                2,
            ),
            (
                json!({"paper":{"id":"B"},"assignmentId":"ticket"}),
                false,
                true,
                false,
                2,
            ),
            (
                json!({"paper":{"id":"B"},"assignmentId":"ticket"}),
                false,
                false,
                true,
                2,
            ),
        ] {
            let mut state = snapshot.clone();
            state["claim"] = json!({
                "request_id":"original","subject":"alice","service":"service",
                "event_id":"review:A:pending","response":response
            });
            c.history = serde_json::from_value(state).unwrap();
            save(&cfg.state, &c.history).unwrap();
            let mut reads = Vec::new();
            let reply = c
                .control("release original", &mut out, &mut |cmd| {
                    assert_eq!(cmd.get_program(), "nyxid");
                    let args = cmd.get_args().collect::<Vec<_>>();
                    assert_eq!(
                        &args[4..],
                        [
                            "--method",
                            "GET",
                            "--via-service",
                            "service",
                            "--output",
                            "json"
                        ]
                    );
                    let path = args[3].to_str().unwrap();
                    reads.push(path.to_owned());
                    let response = match path {
                        "api/v1/me" => json!({"subject":"alice","serviceId":"service"}),
                        "api/v1/account/agent-activity" if fail => {
                            return Err(io::Error::other("activity unavailable"))
                        }
                        "api/v1/account/agent-activity" if active => json!({
                            "papers":[{"id":"B","assignment":{"assignmentId":"ticket"}}]
                        }),
                        "api/v1/account/agent-activity" => json!({"papers":[]}),
                        _ => panic!("unexpected external command"),
                    };
                    Ok(Output {
                        status: std::process::ExitStatus::from_raw(0),
                        stdout: serde_json::to_vec(&response).unwrap(),
                        stderr: vec![],
                    })
                })
                .unwrap();
            assert_eq!(reads.len(), expected_reads);
            assert_eq!(load(&cfg).claim.is_none(), releases);
            if releases {
                assert!(reply.is_none());
                c.history = load(&cfg);
                assert_eq!(
                    serde_json::to_value(&c.history).unwrap()["last_claim"]["resolution"],
                    "reconciled"
                );
                let skip = command(&mut c, &format!("skip finish {ID}"));
                assert_eq!(skip["type"], "skip");
                assert_eq!(skip["deliveryId"], ID);
                assert_eq!(load(&cfg).dispatch.unwrap().unresolved, Some(skip));
            } else {
                assert_eq!(reply.unwrap()["code"], "invalid_state");
            }
        }
        assert!(String::from_utf8(out)
            .unwrap()
            .contains("\"status\":\"released\""));
        cleanup(&cfg);
    }

    #[test]
    fn handles_commands_and_rejects_unsolicited_messages() {
        let cfg = fixture();
        let mut c = start(&cfg, History::default());
        let mut out = vec![];
        for bad in [
            "subscribe x ",
            "subscribe x proof,proof",
            "foo unknown",
            "status x$\"",
            "skip x bogus",
            "claim c1",
        ] {
            assert_eq!(command(&mut c, bad)["type"], "error");
        }
        let req = command(&mut c, "subscribe s2 discovery,proof");
        assert_eq!(req["clientVersion"], env!("CARGO_PKG_VERSION"));
        assert_eq!(req["tasks"], json!(["discovery", "proof"]));
        c.frame(
            json!({"type":"ready","version":2,"session":req["session"],"requestId":"s2","tasks":["discovery","proof"]}),
            &mut out,
        )
        .unwrap();
        let status = command(&mut c, "status check");
        c.frame(reply(&status, "received"), &mut out).unwrap();
        let req = command(&mut c, &format!("skip delivered {ID}"));
        assert_eq!(req["type"], "skip");
        c.frame(reply(&req, "skipped"), &mut out).unwrap();
        c.frame(json!({"type":"idle"}), &mut out).unwrap();
        assert_eq!(command(&mut c, "next more")["type"], "next");
        let mut bad = offer("offered");
        bad["delivery"]["candidate"]["id"] = json!("run command");
        assert!(c.frame(bad, &mut out).is_err());
        assert!(c
            .frame(json!({"type":"execute","command":"something"}), &mut out)
            .is_err());
        assert!(c.frame(error(None, "superseded"), &mut out).is_err());
        assert!(c.journal().current.is_none());
        cleanup(&cfg);
    }

    #[test]
    fn completion_replay_does_not_replace_a_new_delivery() {
        let cfg = fixture();
        let mut c = start(&cfg, History::default());
        let mut out = vec![];
        c.frame(offer("accepted"), &mut out).unwrap();
        let req = command(&mut c, &format!("complete success {ID}"));
        let mut c = start(&cfg, load(&cfg));
        let mut next = offer("offered");
        let next_id = session::session_id().unwrap();
        next["delivery"]["deliveryId"] = json!(next_id);
        assert_eq!(c.frame(next, &mut out).unwrap(), Some(req.clone()));
        let ack = c
            .frame(reply(&req, "completed"), &mut out)
            .unwrap()
            .unwrap();
        assert_eq!(ack["deliveryId"], next_id);
        assert_eq!(ack["type"], "received");
        assert_eq!(
            load(&cfg).dispatch.unwrap().current.unwrap().delivery_id,
            next_id
        );
        cleanup(&cfg);
    }

    #[test]
    fn full_shutdown_queue_cannot_leave_the_coordinator_waiting() {
        use std::os::unix::net::UnixStream;
        use tungstenite::protocol::Role;

        let cfg = fixture();
        let mut client = start(&cfg, History::default());
        let (local, remote) = UnixDatagram::pair().unwrap();
        local.set_nonblocking(true).unwrap();
        remote.set_nonblocking(true).unwrap();
        let mut queued = 0;
        loop {
            match remote.send(&[]) {
                Ok(_) => {
                    queued += 1;
                    assert!(queued < 8192);
                }
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        || e.raw_os_error() == Some(libc::ENOBUFS) =>
                {
                    break
                }
                Err(e) => panic!("{e}"),
            }
        }
        let (a, b) = UnixStream::pair().unwrap();
        let mut peer = WebSocket::from_raw_socket(b, Role::Server, None);
        peer.close(None).unwrap();
        let fd = a.as_raw_fd();
        let ws = WebSocket::from_raw_socket(a, Role::Client, None);
        let finished = AtomicBool::new(false);
        assert_eq!(
            pump(ws, fd, &remote, &finished, IDLE_TIMEOUT),
            DisconnectKind::PeerClose
        );
        for _ in 0..queued {
            assert_eq!(local.recv(&mut [0]).unwrap(), 0);
        }
        assert_eq!(
            local.recv(&mut [0]).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        // A stop bounds the old behavior. Recovery must see the completed worker
        // first, leaving stop for the existing offline command handler.
        let (mut input, mut writer) = coordinator_input();
        writer.write_all(b"stop\n").unwrap();
        assert!(!client
            .converse(&local, &finished, &mut input, &mut vec![], &mut None)
            .unwrap());
        assert!(client
            .wait_to_reconnect(
                &mut input,
                &mut vec![],
                Instant::now() + Duration::from_millis(100)
            )
            .unwrap());
        cleanup(&cfg);
    }

    #[test]
    fn queued_offer_at_disconnect_keeps_the_original_receipt_for_recovery() {
        use std::os::unix::net::UnixStream;
        use tungstenite::protocol::Role;

        let cfg = fixture();
        let mut client = start(&cfg, History::default());
        let (local, remote) = UnixDatagram::pair().unwrap();
        let (a, b) = UnixStream::pair().unwrap();
        let mut peer = WebSocket::from_raw_socket(b, Role::Server, None);
        peer.send(Message::text(offer("offered").to_string()))
            .unwrap();
        peer.close(None).unwrap();
        let fd = a.as_raw_fd();
        let ws = WebSocket::from_raw_socket(a, Role::Client, None);
        // Delay the coordinator until the worker has already queued its final marker.
        assert_eq!(
            pump(ws, fd, &remote, &AtomicBool::new(false), IDLE_TIMEOUT),
            DisconnectKind::PeerClose
        );
        let mut buf = [0; 1024];
        let n = local.recv(&mut buf).unwrap();
        let pending = client
            .frame(serde_json::from_slice(&buf[..n]).unwrap(), &mut vec![])
            .unwrap()
            .unwrap();
        local.send(&serde_json::to_vec(&pending).unwrap()).unwrap();
        assert_eq!(local.recv(&mut buf).unwrap(), 0);
        assert_eq!(pending["type"], "received");
        let saved = load(&cfg);
        assert_eq!(
            saved.dispatch.as_ref().unwrap().unresolved.as_ref(),
            Some(&pending)
        );
        let mut resumed = start(&cfg, saved);
        assert_eq!(resumed.journal().session, client.journal().session);
        assert_eq!(
            resumed.frame(offer("offered"), &mut vec![]).unwrap(),
            Some(pending.clone())
        );
        resumed
            .frame(reply(&pending, "received"), &mut vec![])
            .unwrap();
        assert!(resumed.journal().unresolved.is_none());
        assert_eq!(
            resumed.journal().current.as_ref().unwrap().state,
            "received"
        );
        cleanup(&cfg);
    }

    #[test]
    fn heartbeat_continues_while_the_agent_is_busy() {
        use std::os::unix::net::UnixStream;
        use tungstenite::protocol::Role;
        let (local, remote) = UnixDatagram::pair().unwrap();
        let (a, b) = UnixStream::pair().unwrap();
        a.set_nonblocking(true).unwrap();
        let fd = a.as_raw_fd();
        let timeout = Some(Duration::from_secs(3));
        b.set_read_timeout(timeout).unwrap();
        local.set_read_timeout(timeout).unwrap();
        let ws = WebSocket::from_raw_socket(a, Role::Client, None);
        let mut peer = WebSocket::from_raw_socket(b, Role::Server, None);
        thread::scope(|scope| {
            scope.spawn(move || pump(ws, fd, &remote, &AtomicBool::new(false), IDLE_TIMEOUT));
            local.send(b"request").unwrap();
            assert_eq!(peer.read().unwrap(), Message::text("request"));
            peer.send(Message::text("reply")).unwrap();
            peer.send(Message::Ping(vec![7].into())).unwrap();
            assert_eq!(peer.read().unwrap(), Message::Pong(vec![7].into()));
            let mut buf = [0; 1024];
            let n = local.recv(&mut buf).unwrap();
            assert_eq!(&buf[..n], b"reply");
            local.send(&[]).unwrap();
        });
    }

    #[test]
    fn socket_endings_keep_local_evidence_only() {
        use tungstenite::protocol::Role;
        struct Input(io::Result<Vec<u8>>);
        impl Read for Input {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                match &self.0 {
                    Ok(frame) => frame.as_slice().read(buf),
                    Err(e) => Err(e.kind().into()),
                }
            }
        }
        impl Write for Input {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        for (input, expected) in [
            (Ok(vec![0x88, 2, 3, 232]), DisconnectKind::PeerClose),
            (
                Err(io::ErrorKind::WouldBlock.into()),
                DisconnectKind::IdleTimeout,
            ),
            (
                Err(io::ErrorKind::ConnectionReset.into()),
                DisconnectKind::TransportError,
            ),
            (Ok(vec![]), DisconnectKind::Unknown),
        ] {
            let (local, remote) = UnixDatagram::pair().unwrap();
            let ws = WebSocket::from_raw_socket(Input(input), Role::Client, None);
            assert_eq!(
                pump(ws, -1, &remote, &AtomicBool::new(false), Duration::ZERO),
                expected
            );
            local.set_nonblocking(true).unwrap();
            assert_eq!(local.recv(&mut [0; 8]).unwrap(), 0);
        }
    }

    #[test]
    fn persistence_failure_cannot_emit_a_received_ack() {
        let cfg = fixture();
        let mut c = start(&cfg, History::default());
        fs::create_dir(cfg.state.join("events.json.next")).unwrap();
        let mut out = vec![];
        assert!(c.frame(offer("offered"), &mut out).is_err());
        assert!(out.is_empty());
        assert!(load(&cfg).pending.is_none());
        fs::remove_dir(cfg.state.join("events.json.next")).unwrap();
        cleanup(&cfg);
    }
}
