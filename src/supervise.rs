//! `__supervise` (D-050, D-052): runs ripwire as a child with the same stdio under a memory
//! limit (PRD 15.3). The SDK starts this process and, on a restart, SIGKILLs it alone, which
//! cannot be caught. So the watching happens in a second process, `__watch`: it kills
//! ripwire when its resident memory passes the limit, and also as soon as the supervisor is
//! gone, so no ripwire is ever left running unwatched. `ps` and `kill` behave the same on
//! macOS and Linux, where `RLIMIT_AS` would not (macOS does not enforce it).

use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(200);
const SUPERVISE_POLL: Duration = Duration::from_millis(20);
const PROBE_TIMEOUT: Duration = Duration::from_secs(1);
const MAX_PROBE_FAILURES: u32 = 3;
const AVAILABLE_RETRY_DELAY: Duration = Duration::from_millis(50);

enum Probe {
    Sample { rss_mb: u64, started: String },
    Gone,
    Error,
}

fn process_exists(pid: u32) -> Option<bool> {
    let mut cmd = Command::new("kill");
    cmd.args(["-0", &pid.to_string()])
        .env_remove(crate::online::KEY_VAR);
    let (status, _) = crate::bounded::output(cmd, Instant::now() + PROBE_TIMEOUT).ok()?;
    Some(status.success())
}

/// Resident set size of `pid` in MiB and when it started (`ps -o lstart=`, its spaces folded),
/// distinguishing a finished process from an observation failure. The start time tells ripwire
/// from a later process that reuses its pid.
fn probe(pid: u32) -> Probe {
    let mut cmd = Command::new("ps");
    cmd.args(["-o", "rss=,lstart=", "-p", &pid.to_string()])
        .env_remove(crate::online::KEY_VAR);
    if let Ok((status, stdout)) = crate::bounded::output(cmd, Instant::now() + PROBE_TIMEOUT)
        && status.success()
    {
        let text = String::from_utf8_lossy(&stdout);
        let mut words = text.split_whitespace();
        if let Some(kib) = words.next().and_then(|w| w.parse::<u64>().ok()) {
            let started = words.collect::<Vec<_>>().join(" ");
            if !started.is_empty() {
                return Probe::Sample {
                    rss_mb: kib / 1024,
                    started,
                };
            }
        }
    }
    match process_exists(pid) {
        Some(false) => Probe::Gone,
        Some(true) | None => Probe::Error,
    }
}

/// Checks that `ps` can read this process's RSS and start time before launching a supervised
/// child, tolerating up to [`MAX_PROBE_FAILURES`] transient probe failures.
///
/// # Errors
///
/// Returns a diagnostic message when `ps` fails all consecutive attempts.
pub fn ps_available() -> Result<(), String> {
    let me = std::process::id();
    for attempt in 1..=MAX_PROBE_FAILURES {
        if matches!(probe(me), Probe::Sample { .. }) {
            return Ok(());
        }
        if attempt < MAX_PROBE_FAILURES {
            std::thread::sleep(AVAILABLE_RETRY_DELAY);
        }
    }
    Err("memory supervision unavailable: ps cannot read process RSS".into())
}

/// `ps -o lstart=` with its spaces folded, so two readings compare equal.
fn fold(started: &str) -> String {
    started.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn kill(pid: u32) {
    let _ = Command::new("kill")
        .args(["-9", &pid.to_string()])
        .env_remove(crate::online::KEY_VAR)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn exit_code(status: ExitStatus) -> ExitCode {
    ExitCode::from(
        status
            .code()
            .or(status.signal().map(|s| 128 + s))
            .unwrap_or(1) as u8,
    )
}

fn reap_watcher(watcher: &mut Child) {
    if watcher.try_wait().ok().flatten().is_none() {
        let _ = watcher.kill();
    }
    let _ = watcher.wait();
}

fn wait_child_briefly(child: &mut Child, within: Duration) -> Option<ExitCode> {
    let deadline = Instant::now() + within;
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(exit_code(status));
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Runs `argv` under a resident-memory ceiling monitored by a companion `__watch` process.
pub fn run(max_rss_mb: u64, argv: &[String]) -> ExitCode {
    let Some((program, args)) = argv.split_first() else {
        eprintln!("ripwire-broker: __supervise needs a command after --");
        return ExitCode::from(2);
    };
    let mut child = match Command::new(program).args(args).spawn() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("ripwire-broker: {program}: {e}");
            return ExitCode::from(127);
        }
    };
    // Started at once, before anything else: a supervisor killed before its watcher exists leaves
    // ripwire unwatched. The watcher reads the child's start time itself.
    let watcher = std::env::current_exe().and_then(|me| {
        Command::new(me)
            .args([
                "__watch",
                "--parent",
                &std::process::id().to_string(),
                "--child",
                &child.id().to_string(),
                "--max-rss-mb",
                &max_rss_mb.to_string(),
                "--program",
                program,
            ])
            .env_remove(crate::online::KEY_VAR)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
    });
    let mut watcher = match watcher {
        Ok(w) => w,
        Err(e) => {
            // Without a watcher there is neither a limit nor orphan protection: refuse to run.
            let _ = child.kill();
            let _ = child.wait();
            eprintln!("ripwire-broker: cannot start the memory watcher: {e}");
            return ExitCode::FAILURE;
        }
    };
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                reap_watcher(&mut watcher);
                return exit_code(status);
            }
            Ok(None) => {}
            Err(e) => {
                eprintln!("ripwire-broker: waiting for {program}: {e}");
                let _ = child.kill();
                let _ = child.wait();
                reap_watcher(&mut watcher);
                return ExitCode::FAILURE;
            }
        }
        match watcher.try_wait() {
            Ok(Some(watch_status)) => {
                // When the watcher killed the child over the limit (exiting 0), let SIGKILL settle.
                if watch_status.success()
                    && let Some(code) = wait_child_briefly(&mut child, Duration::from_secs(1))
                {
                    return code;
                }
                if let Ok(Some(status)) = child.try_wait() {
                    return exit_code(status);
                }
                eprintln!("ripwire-broker: stopping {program}: memory supervision unavailable");
                let _ = child.kill();
                let _ = child.wait();
                return ExitCode::FAILURE;
            }
            Ok(None) => std::thread::sleep(SUPERVISE_POLL),
            Err(e) => {
                eprintln!(
                    "ripwire-broker: stopping {program}: memory supervision unavailable: {e}"
                );
                let _ = child.kill();
                let _ = child.wait();
                reap_watcher(&mut watcher);
                return ExitCode::FAILURE;
            }
        }
    }
}

/// `__watch`: kills `child` above the limit or once `parent` (the supervisor) is gone. Only the
/// process that started at `started` (when given; otherwise as read when the watch begins, while
/// the supervisor still waits on ripwire) is ever killed: a process that reuses the pid after
/// ripwire ended is not ripwire (D-147). Exits non-zero after [`MAX_PROBE_FAILURES`] consecutive
/// observation errors so the supervisor stops and reaps `child`.
pub fn watch(
    parent: u32,
    child: u32,
    max_rss_mb: u64,
    program: &str,
    started: Option<&str>,
) -> ExitCode {
    let mut born = started.map(fold);
    let mut failures = 0u32;
    loop {
        match probe(child) {
            Probe::Gone => return ExitCode::SUCCESS,
            Probe::Error => {
                failures += 1;
                if failures >= MAX_PROBE_FAILURES {
                    eprintln!(
                        "ripwire-broker: memory watcher lost observation of {program} (pid {child}) after {failures} failed ps probes"
                    );
                    return ExitCode::FAILURE;
                }
            }
            Probe::Sample {
                rss_mb,
                started: at,
            } => {
                failures = 0;
                match &born {
                    None => born = Some(at),
                    Some(expected) if *expected != at => return ExitCode::SUCCESS,
                    Some(_) => {}
                }
                if std::os::unix::process::parent_id() != parent {
                    kill(child); // the supervisor was killed: never leave ripwire unwatched
                    return ExitCode::SUCCESS;
                }
                if rss_mb > max_rss_mb {
                    eprintln!(
                        "ripwire-broker: {program} passed the memory limit ({rss_mb} MiB > {max_rss_mb} MiB) and was killed"
                    );
                    kill(child);
                    return ExitCode::SUCCESS;
                }
            }
        }
        std::thread::sleep(POLL);
    }
}
