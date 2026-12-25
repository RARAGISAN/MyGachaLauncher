//! Processes that stay open in a prefix after the game is gone, usually because it crashed

use crate::commands::install::game_launch;
use crate::utils::db_manager::get_install_info_by_id;
use crate::utils::show_dialog_with_callback;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Runtime};

/// Followed by the id of the install
pub const DIALOG_ID: &str = "dialog_launch_leftovers:";

/// Installs whose dialog was not answered yet. The frontend can report one click twice
static ASKED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

struct Process {
    pid: u32,
    name: String,
}

/// Whether an environment, as /proc has it, is the one Proton and everything it starts get for this prefix
fn belongs_to(environ: &[u8], prefix: &str) -> bool {
    let prefix = prefix.trim_end_matches('/');
    if prefix.is_empty() { return false; }
    environ.split(|b| *b == 0).filter_map(|e| std::str::from_utf8(e).ok()).any(|e| match e.split_once('=') {
        Some(("STEAM_COMPAT_DATA_PATH", v)) => v.trim_end_matches('/') == prefix,
        Some(("WINEPREFIX", v)) => v.trim_end_matches('/').strip_suffix("/pfx") == Some(prefix),
        _ => false,
    })
}

fn find(prefix: &str) -> Vec<Process> {
    let Ok(entries) = std::fs::read_dir("/proc") else { return vec![]; };
    entries.flatten().filter_map(|e| {
        let pid: u32 = e.file_name().to_str()?.parse().ok()?;
        if pid == std::process::id() || !belongs_to(&std::fs::read(e.path().join("environ")).ok()?, prefix) { return None; }
        Some(Process { pid, name: std::fs::read_to_string(e.path().join("comm")).unwrap_or_default().trim().to_string() })
    }).collect()
}

/// Names of what is still open, for the log
pub fn describe(prefix: &str) -> String {
    find(prefix).into_iter().map(|p| p.name).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join(", ")
}

/// Proton waits for wineserver, which stays for as long as a program is open in the prefix and a few seconds more
pub fn wait_until_closed(prefix: &str, timeout: Duration) -> bool {
    let start = Instant::now();
    loop {
        if !find(prefix).iter().any(|p| p.name == "wineserver") { return true; }
        if start.elapsed() >= timeout { return false; }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn signal(signal: &str, processes: &[Process]) {
    if processes.is_empty() { return; }
    let _ = std::process::Command::new("kill").arg(signal).args(processes.iter().map(|p| p.pid.to_string())).stderr(std::process::Stdio::null()).status();
}

/// Closes everything open in the prefix. False if something is still there
fn close(prefix: &str) -> bool {
    // Asked nicely, wineserver saves the registry and takes its programs along
    signal("-TERM", &find(prefix).into_iter().filter(|p| p.name == "wineserver").collect::<Vec<_>>());
    let _ = wait_until_closed(prefix, Duration::from_secs(5));
    signal("-KILL", &find(prefix));
    wait_until_closed(prefix, Duration::from_secs(3))
}

/// What the NTE launcher says it is doing in its log, 0 when idle. Anything else can be a download
fn nte_launcher_is_idle(log: &str) -> bool {
    log.lines().rev().find(|l| l.contains("::_setWorkingStatus]")).and_then(|l| l.rsplit("-- >").next()).is_none_or(|s| s.trim() == "0")
}

/// NTE's launcher has to run next to the game, and goes to the tray when the game closes. Close it then, unless it has something to do
pub fn close_nte_launcher_after_game(directory: &str, prefix: &str) {
    const GAME: [&str; 4] = ["HTGame.exe", "CrashReportClie", "CrashClientRepo", "NTEGlobalErrRep"];
    const GRACE: Duration = Duration::from_secs(15);
    let log = std::path::Path::new(directory).join("NTEGlobal/UserData/Log/NTEGlobalGame.log");
    let prefix = prefix.to_string();
    std::thread::spawn(move || {
        let start = Instant::now();
        let mut played = false;
        let mut closed_since: Option<Instant> = None;
        loop {
            std::thread::sleep(Duration::from_secs(3));
            let open = find(&prefix);
            if !open.iter().any(|p| p.name == "wineserver") {
                // It takes a moment to start
                if played || start.elapsed() > Duration::from_secs(120) { return; }
                continue;
            }
            if open.iter().any(|p| GAME.contains(&p.name.as_str())) { played = true; closed_since = None; continue; }
            if !played || !nte_launcher_is_idle(&String::from_utf8_lossy(&std::fs::read(&log).unwrap_or_default())) { closed_since = None; continue; }
            if closed_since.get_or_insert_with(Instant::now).elapsed() < GRACE { continue; }
            log::info!("Closing the NTE launcher, the game was closed");
            close(&prefix);
            return;
        }
    });
}

pub fn ask_to_close<R: Runtime>(app: &AppHandle<R>, install_id: &str, install_name: &str) {
    ASKED.lock().unwrap().insert(install_id.to_string());
    show_dialog_with_callback(app, "warning", "TwintailLauncher", "dialogs.launch_leftovers", Some(vec!["dialogs.buttons.cancel", "dialogs.buttons.close_and_play"]), Some(&format!("{DIALOG_ID}{install_id}")), Some(HashMap::from([("install_name", install_name)])));
}

pub fn on_response<R: Runtime>(app: &AppHandle<R>, install_id: &str, button_index: usize) {
    if !ASKED.lock().unwrap().remove(install_id) || button_index != 1 { return; }
    let (app, install_id) = (app.clone(), install_id.to_string());
    std::thread::spawn(move || {
        let Some(install) = get_install_info_by_id(&app, install_id.clone()) else { return; };
        log::info!("Closing processes from the last run of {}: {}", install.name, describe(&install.runner_prefix));
        if close(&install.runner_prefix) { game_launch(app, install_id); } else {
            log::error!("Could not close: {}", describe(&install.runner_prefix));
            show_dialog_with_callback(&app, "error", "TwintailLauncher", "dialogs.launch_leftovers_failed", Some(vec!["dialogs.buttons.ok"]), None, Some(HashMap::from([("install_name", install.name.as_str())])));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_only_this_prefix() {
        assert!(belongs_to(b"A=1\0STEAM_COMPAT_DATA_PATH=/p/one\0", "/p/one"));
        assert!(belongs_to(b"WINEPREFIX=/p/one/pfx/\0", "/p/one/"));
        for env in ["", "WINEPREFIX=/p/one", "WINEPREFIX=/p/one2/pfx", "STEAM_COMPAT_DATA_PATH=/p/two", "OTHER=/p/one"] { assert!(!belongs_to(env.as_bytes(), "/p/one"), "{env}"); }
        assert!(!belongs_to(b"STEAM_COMPAT_DATA_PATH=\0WINEPREFIX=/pfx\0", ""));
    }

    #[test]
    fn knows_when_the_nte_launcher_is_busy() {
        let status = |to: &str| format!("17:40:42.312 [384]: [DEBUG] [GameClientAgent::_setWorkingStatus]  [fhd] 4 -- > {to}\n17:40:43.19 [384]: [DEBUG] other\n");
        assert!(nte_launcher_is_idle(&status("0")) && nte_launcher_is_idle(""));
        assert!(!nte_launcher_is_idle(&status("7")) && !nte_launcher_is_idle(&(status("0") + &status("15"))));
    }

    #[test]
    fn closes_what_is_open() {
        let prefix = format!("/tmp/leftovers-test-{}", std::process::id());
        let mut child = std::process::Command::new("sleep").arg("60").env("STEAM_COMPAT_DATA_PATH", &prefix).spawn().unwrap();
        while find(&prefix).is_empty() { std::thread::sleep(Duration::from_millis(10)); }
        // Only wineserver holds a launch back
        assert!(wait_until_closed(&prefix, Duration::ZERO));
        assert!(close(&prefix));
        assert!(!child.wait().unwrap().success());
        assert!(find(&prefix).is_empty());
    }
}
