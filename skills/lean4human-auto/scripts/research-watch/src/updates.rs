//! Hourly release notices share the session's output, never its task state.
use super::*;
use diagnostics::HourlyOutcome;
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use wait_timeout::ChildExt;

const HOUR: Duration = Duration::from_secs(3600);
const REQUEST_BUDGET: Duration = Duration::from_secs(5);
const OUTPUT_LIMIT: usize = 128 * 1024;
type Version = [u64; 3];

// verus-boundary c8177a0dd07d3739154e5c9bf09dcc0947ff0531147bc69118360fe6e2df2849 Decode a GitHub release tag or package version into three decimal fields.
fn version(text: &str) -> Option<Version> {
    let mut parts = text.split('.');
    let mut result = [0; 3];
    for number in &mut result {
        let part = parts.next()?;
        if !policy::valid_version_part(
            part.len(),
            part.bytes().all(|b| b.is_ascii_digit()),
            part.starts_with('0'),
        ) {
            return None;
        }
        *number = part.parse().ok()?;
    }
    parts.next().is_none().then_some(result)
}

pub(super) struct Updates {
    next: Instant,
    repo: String,
    skills: Version,
    watcher: Version,
}

impl Updates {
    // verus-boundary f764a9ec3e209dc3dfff9122d2b899f67acbb30a11c9b3655eef3c6418cd13ce Decode the GitHub repository and package versions and arm the first release timer.
    pub(super) fn new(now: Instant, skills_version: &str, repo: &str) -> Result<Self> {
        let (owner, name) = repo.split_once('/').ok_or("expected GitHub OWNER/REPO")?;
        if !policy::valid_release_repo(
            valid_id(owner),
            matches!(name, "" | "." | ".."),
            name.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b)),
        ) {
            return Err("invalid GitHub OWNER/REPO".into());
        }
        Ok(Self {
            next: now + HOUR,
            repo: repo.to_owned(),
            skills: version(skills_version).ok_or("expected skills version MAJOR.MINOR.PATCH")?,
            watcher: version(env!("CARGO_PKG_VERSION")).ok_or("invalid watcher version")?,
        })
    }

    // verus-boundary 06d2769d876e146fa5e8a22771208a25cabe8c1d5c0eadffbb85b75352379ae2 Forward the release timer to the session polling loop.
    pub(super) fn deadline(&self) -> Instant {
        self.next
    }

    // verus-boundary d0a65df88ec4c8ebd8add71369642c68820423602a406343f08ef2628022689f Query GitHub releases and flush update notices to the controlling stream.
    pub(super) fn check(
        &mut self,
        config: &Config,
        now: Instant,
        out: &mut impl Write,
        execute: &mut impl FnMut(&mut Command, Instant) -> io::Result<Output>,
    ) -> Result<()> {
        if now < self.next {
            return Ok(());
        }
        self.next = now + HOUR;
        let deadline = Instant::now() + REQUEST_BUDGET;
        let releases = match github_releases(&self.repo, deadline, execute) {
            Ok(releases) => releases,
            Err(failure) => {
                config.hourly_check(failure, None, None);
                return Ok(());
            }
        };
        let mut skills = None;
        let mut watcher = None;
        let mut outcome = HourlyOutcome::NoNewNotice;
        for (prefix, component, action, seen, observed) in [
            (
                "v",
                "skills",
                "reload_skills",
                &mut self.skills,
                &mut skills,
            ),
            (
                "research-watch-v",
                "research-watch",
                "upgrade_watcher",
                &mut self.watcher,
                &mut watcher,
            ),
        ] {
            let latest = releases
                .iter()
                .filter(|r| policy::eligible_release(r["draft"] == false, r["prerelease"] == false))
                .filter_map(|r| version(r["tag_name"].as_str()?.strip_prefix(prefix)?))
                .max();
            *observed = latest;
            if let Some(new) = latest.filter(|v| policy::newer_release(*v, *seen)) {
                let [major, minor, patch] = new;
                let number = format!("{major}.{minor}.{patch}");
                let notice = serde_json::json!({
                    "type": "update", "component": component, "version": number, "action": action,
                    "url": format!("https://github.com/{}/releases/tag/{prefix}{number}", self.repo),
                });
                writeln!(out, "{notice}")?;
                out.flush()?;
                *seen = new;
                outcome = HourlyOutcome::Notified;
            }
        }
        config.hourly_check(outcome, skills, watcher);
        Ok(())
    }
}

// verus-boundary eb84e23324d65ef420e18a6cd2079f539ecfcfa7bce969a31cdd07cf890fcfc8 Use the local GitHub CLI credential for one bounded release query.
fn github_releases(
    repo: &str,
    deadline: Instant,
    execute: &mut impl FnMut(&mut Command, Instant) -> io::Result<Output>,
) -> std::result::Result<Vec<Value>, HourlyOutcome> {
    use HourlyOutcome::{AuthUnavailable, LookupFailed};
    // A gh login on another host does not supply a token for github.com.
    let mut gh = Command::new("gh");
    gh.args(["auth", "token", "--hostname", "github.com"])
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .env_remove("GH_DEBUG");
    let credentials = execute(&mut gh, deadline).map_err(|_| AuthUnavailable)?;
    let token = std::str::from_utf8(&credentials.stdout)
        .map_err(|_| AuthUnavailable)?
        .trim();
    if !credentials.status.success() || token.is_empty() || token.chars().any(char::is_whitespace) {
        return Err(AuthUnavailable);
    }
    let list = format!("repos/{repo}/releases?per_page=100");
    let mut gh = Command::new("gh");
    gh.args([
        "api",
        "--hostname",
        "github.com",
        &list,
        "--jq",
        "[.[] | {tag_name, draft, prerelease}]",
    ])
    .env("GH_TOKEN", token)
    .env("GH_PROMPT_DISABLED", "1")
    .env("GH_NO_UPDATE_NOTIFIER", "1")
    .env_remove("GH_DEBUG");
    let response = execute(&mut gh, deadline).map_err(|_| LookupFailed)?;
    if !response.status.success() {
        return Err(LookupFailed);
    }
    serde_json::from_slice(&response.stdout).map_err(|_| LookupFailed)
}

// verus-boundary 26aa8c588346c79c741b884443dcbab3b8e5949887090574bd9a1402070a8deb Supervise the GitHub CLI child and capture its bounded output.
pub(super) fn github_output(command: &mut Command, deadline: Instant) -> io::Result<Output> {
    let timed_out = || io::Error::new(io::ErrorKind::TimedOut, "GitHub release check timed out");
    if Instant::now() >= deadline {
        return Err(timed_out());
    }
    let mut child = command
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .process_group(0)
        .spawn()?;
    // Both reads and the child wait consume the same budget. Drain before
    // waiting so the bounded pipe does not stall a large release list.
    let mut reader = child.stdout.take().expect("piped gh stdout");
    let result = (|| {
        let mut stdout = Vec::new();
        let mut buffer = [0; 8192];
        loop {
            if Instant::now() >= deadline
                || !session::input_ready(reader.as_raw_fd(), -1, deadline)?
            {
                return Err(timed_out());
            }
            let count = reader.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            if stdout.len() + count > OUTPUT_LIMIT {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "gh output is too large",
                ));
            }
            stdout.extend_from_slice(&buffer[..count]);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        let status = child.wait_timeout(remaining)?.ok_or_else(timed_out)?;
        Ok(Output {
            status,
            stdout,
            stderr: Vec::new(),
        })
    })();
    if result.is_err() {
        // SAFETY: spawn created a process group named by this unreaped child.
        unsafe { libc::killpg(child.id() as libc::pid_t, libc::SIGKILL) };
        child.wait()?;
    }
    result
}
