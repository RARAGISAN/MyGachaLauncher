use crate::utils::models::FullGameFile;
use fischl::download::game::{Game, Zipped};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub mod connection_monitor;
pub mod download;
pub mod misc;
pub mod preload;
pub mod queue;
pub mod repair;
pub mod update;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DownloadGamePayload {
    pub install: String,
    pub biz: String,
    pub lang: String,
    pub region: String,
    pub is_latest: Option<String>,
}

#[cfg(target_os = "linux")]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RunnerDownloadPayload {
    pub runner_version: String,
    pub runner_url: String,
    pub runner_path: String,
    pub runner_hash: String
}

#[cfg(target_os = "linux")]
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SteamrtDownloadPayload {
    pub steamrt_path: String,
    pub version: String,
    pub is_update: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct XXMIDownloadPayload {
    pub xxmi_path: String,
    pub install_id: Option<String>,
    pub is_update: bool,
}

#[derive(Debug, Clone)]
pub struct ExtrasDownloadPayload {
    pub path: String,
    pub package_id: String,
    pub package_type: String,
    pub update_mode: bool,
}

#[derive(Debug, Clone)]
pub enum QueueJobPayload {
    Game(DownloadGamePayload),
    #[cfg(target_os = "linux")]
    Runner(RunnerDownloadPayload),
    #[cfg(target_os = "linux")]
    Steamrt(SteamrtDownloadPayload),
    #[cfg(target_os = "linux")]
    Steamrt4(SteamrtDownloadPayload),
    XXMI(XXMIDownloadPayload),
    Extras(ExtrasDownloadPayload),
}

impl QueueJobPayload {
    pub fn get_id(&self) -> String {
        match self {
            QueueJobPayload::Game(p) => p.install.clone(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Runner(p) => p.runner_version.clone(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Steamrt(_) => "steamrt".to_string(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Steamrt4(_) => "steamrt4".to_string(),
            QueueJobPayload::XXMI(_) => "xxmi".to_string(),
            QueueJobPayload::Extras(p) => p.package_type.clone(),
        }
    }

    pub fn get_name(&self) -> String {
        match self {
            QueueJobPayload::Game(p) => p.install.clone(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Runner(p) => p.runner_version.clone(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Steamrt(_) => "SteamLinuxRuntime 3".to_string(),
            #[cfg(target_os = "linux")]
            QueueJobPayload::Steamrt4(_) => "SteamLinuxRuntime 4".to_string(),
            QueueJobPayload::XXMI(_) => "XXMI Modding Tool".to_string(),
            QueueJobPayload::Extras(p) => {
                match p.package_type.as_str() {
                    "keqing_unlock" => "FPS Unlocker".to_string(),
                    "xxmi" => "XXMI".to_string(),
                    "gimi" => "XXMI - GIMI".to_string(),
                    "srmi" => "XXMI - SRMI".to_string(),
                    "zzmi" => "XXMI - ZZMI".to_string(),
                    "himi" => "XXMI - HIMI".to_string(),
                    "wwmi" => "XXMI - WWMI".to_string(),
                    "ssmi" => "XXMI - SSMI".to_string(),
                    "efmi" => "XXMI - EFMI".to_string(),
                    _ => p.package_type.clone(),
                }
            }
        }
    }
}

/// Where a DOWNLOAD_MODE_MULTIFILE entry is downloaded to and extracted into.
pub struct MultifileTarget {
    /// Passed to fischl as game path, archive ends up in "{work_dir}/{stage}/staging"
    pub work_dir: PathBuf,
    pub archive: PathBuf,
    pub extract_dir: PathBuf,
    /// Final path of the file, only known when the manifest sets file_path
    pub output: Option<PathBuf>,
    /// The url points at the file itself and not at an archive holding it, there is nothing to extract
    pub plain: bool,
}

impl MultifileTarget {
    /// Moves a plain file to its final path
    pub fn place(&self) -> bool {
        let Some(output) = &self.output else { return false; };
        if let Err(e) = std::fs::create_dir_all(&self.extract_dir).and_then(|_| std::fs::rename(&self.archive, output)) { log::error!("Failed to move {} to {}: {e}", self.archive.display(), output.display()); return false; }
        true
    }
}

/// Entries without file_path are archives extracted into the install root. Entries with file_path are archives holding that single file, or the
/// file itself when the url already ends in its name,
/// they get their own staging folder because file names repeat across folders (qmldir, plugins.qmltypes...).
/// Stage is "downloading" or "repairing". Returns None if file_path would escape the install directory.
pub fn multifile_target(install_dir: &Path, stage: &str, idx: usize, file: &FullGameFile) -> Option<MultifileTarget> {
    let archive_name = file.file_url.split('/').last().unwrap_or_default();
    if file.file_path.is_empty() {
        return Some(MultifileTarget { work_dir: install_dir.to_path_buf(), archive: install_dir.join(stage).join("staging").join(archive_name), extract_dir: install_dir.to_path_buf(), output: None, plain: false });
    }

    let rel = Path::new(&file.file_path);
    if file.file_path.contains('\\') || !rel.components().all(|c| matches!(c, Component::Normal(_))) { return None; }
    let output = install_dir.join(rel);
    let work_dir = install_dir.join(stage).join("files").join(idx.to_string());
    let plain = output.file_name().is_some_and(|n| n == archive_name);
    Some(MultifileTarget { archive: work_dir.join(stage).join("staging").join(archive_name), work_dir, extract_dir: output.parent()?.to_path_buf(), output: Some(output), plain })
}

/// Files of a DOWNLOAD_MODE_MULTIFILE game downloaded at the same time. Every file costs several round trips before its first byte,
/// so with hundreds of tiny files the latency and not the bandwidth decides how long the download takes.
const MULTIFILE_PARALLEL_DOWNLOADS: usize = 16;

/// Adds up the progress of files that download at the same time, a single small file is too short to measure a speed from.
struct MultifileProgress {
    current: Vec<u64>,
    /// Bytes already on disk or counted in the speed, per file
    counted: Vec<u64>,
    window_start: Instant,
    window_bytes: u64,
    speed: u64,
}

impl MultifileProgress {
    fn new(files: usize) -> Self {
        Self { current: vec![0; files], counted: vec![0; files], window_start: Instant::now(), window_bytes: 0, speed: 0 }
    }

    /// Bytes left by an earlier download count as progress once the file is checked, but never as speed
    fn start(&mut self, idx: usize, on_disk: u64) {
        self.counted[idx] = on_disk;
    }

    fn update(&mut self, idx: usize, current: u64) {
        self.window_bytes += current.saturating_sub(self.counted[idx]);
        self.counted[idx] = self.counted[idx].max(current);
        self.current[idx] = current;
    }

    /// Returns downloaded bytes and bytes per second over the time since the last call
    fn sample(&mut self, now: Instant) -> (u64, u64) {
        let elapsed = now.duration_since(self.window_start).as_secs_f64();
        if elapsed > 0.0 {
            self.speed = (self.window_bytes as f64 / elapsed) as u64;
            self.window_bytes = 0;
            self.window_start = now;
        }
        (self.current.iter().sum(), self.speed)
    }
}

/// Downloads every file of a DOWNLOAD_MODE_MULTIFILE game into its staging folder, see multifile_target. Stage is "downloading" or "repairing".
/// Progress gets the downloaded bytes and the network speed of all files together. Returns false if a file failed or the download was cancelled,
/// finished files are kept and skipped the next time.
pub async fn download_multifile(files: &[FullGameFile], install_dir: &Path, stage: &str, verified_files: Arc<Mutex<HashSet<String>>>, cancel_token: Arc<AtomicBool>, progress: impl Fn(u64, u64)) -> bool {
    let mut pending = Vec::with_capacity(files.len());
    for (idx, file) in files.iter().enumerate() {
        let Some(target) = multifile_target(install_dir, stage, idx, file) else { log::error!("Refusing to download {} outside of the install directory", file.file_path); return false; };
        pending.push((idx, file.clone(), target));
    }
    // Entries without file_path share one staging folder and may share archive names, only run in parallel when every file has its own
    let parallel = if pending.iter().all(|(_, _, t)| t.output.is_some()) { MULTIFILE_PARALLEL_DOWNLOADS } else { 1 };
    let repair = stage == "repairing";
    let state = Arc::new(Mutex::new(MultifileProgress::new(files.len())));
    let mut pending = pending.into_iter();
    let mut running = tokio::task::JoinSet::new();
    let mut last_report = Instant::now();

    loop {
        // Dropping the set aborts running downloads, partial files are resumed the next time
        if cancel_token.load(Ordering::Relaxed) { return false; }
        while running.len() < parallel {
            let Some((idx, file, target)) = pending.next() else { break; };
            // verified_files is keyed by archive name which is not unique for entries with file_path, their hash is checked instead
            let verified = if target.output.is_none() { Some(verified_files.clone()) } else { None };
            let work_dir = target.work_dir.to_str().unwrap().to_string();
            state.lock().unwrap().start(idx, target.archive.metadata().map(|m| m.len()).unwrap_or(0));
            let state = state.clone();
            let cancel_token = cancel_token.clone();
            running.spawn(async move {
                let ok = <Game as Zipped>::download(file.file_url.clone(), file.file_hash, work_dir, false, repair, move |current, _total, _net_speed, _disk_speed| {
                    state.lock().unwrap().update(idx, current);
                }, Some(cancel_token), verified).await;
                (file.file_url, ok)
            });
        }
        if running.is_empty() { break; }

        // Whichever comes first: a file finishing or the next look at the cancel token
        let finished = tokio::time::timeout(Duration::from_millis(250), running.join_next()).await;
        match finished {
            Ok(Some(Ok((_, true)))) | Ok(None) => {}
            Ok(Some(Ok((url, false)))) => { log::error!("Failed to download {url}"); return false; }
            Ok(Some(Err(e))) => { log::error!("Download task failed: {e}"); return false; }
            Err(_) => {}
        }
        let now = Instant::now();
        if now.duration_since(last_report) >= Duration::from_millis(500) {
            last_report = now;
            let (current, speed) = state.lock().unwrap().sample(now);
            progress(current, speed);
        }
    }
    let (current, speed) = state.lock().unwrap().sample(Instant::now());
    progress(current, speed);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(url: &str, path: &str) -> FullGameFile {
        FullGameFile { file_url: url.to_string(), compressed_size: "1".to_string(), decompressed_size: "1".to_string(), file_hash: "".to_string(), file_path: path.to_string(), region_code: "".to_string() }
    }

    #[test]
    fn multifile_without_path_keeps_shared_staging() {
        let t = multifile_target(Path::new("/g"), "downloading", 3, &entry("https://cdn/a.zip", "")).unwrap();
        assert_eq!(t.work_dir, Path::new("/g"));
        assert_eq!(t.archive, Path::new("/g/downloading/staging/a.zip"));
        assert_eq!(t.extract_dir, Path::new("/g"));
        assert!(t.output.is_none());
    }

    #[test]
    fn multifile_with_path_does_not_collide() {
        let a = multifile_target(Path::new("/g"), "repairing", 0, &entry("https://cdn/x/qmldir.zip", "L/x/qmldir")).unwrap();
        let b = multifile_target(Path::new("/g"), "repairing", 1, &entry("https://cdn/y/qmldir.zip", "L/y/qmldir")).unwrap();
        assert_ne!(a.archive, b.archive);
        assert_eq!(a.archive, Path::new("/g/repairing/files/0/repairing/staging/qmldir.zip"));
        assert_eq!(b.extract_dir, Path::new("/g/L/y"));
        assert_eq!(b.output.unwrap(), Path::new("/g/L/y/qmldir"));
    }

    #[test]
    fn multifile_moves_files_that_are_no_archives() {
        let dir = std::env::temp_dir().join(format!("ttl-multifile-test-{}", uuid::Uuid::now_v7()));
        assert!(!multifile_target(&dir, "downloading", 0, &entry("https://cdn/setup.exe.zip", "installer/setup.exe")).unwrap().plain);
        let t = multifile_target(&dir, "downloading", 0, &entry("https://cdn/setup.exe", "installer/setup.exe")).unwrap();
        assert!(t.plain);
        std::fs::create_dir_all(t.archive.parent().unwrap()).unwrap();
        std::fs::write(&t.archive, "x").unwrap();
        assert!(t.place());
        assert_eq!(std::fs::read(dir.join("installer/setup.exe")).unwrap(), b"x");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn multifile_rejects_paths_outside_install() {
        for p in ["../x", "/etc/x", "a/../../x", "a\\..\\x"] { assert!(multifile_target(Path::new("/g"), "downloading", 0, &entry("https://cdn/x.zip", p)).is_none(), "{p}"); }
    }

    #[test]
    fn multifile_progress_adds_up_parallel_files() {
        let mut p = MultifileProgress::new(3);
        let start = p.window_start;
        p.start(2, 5000);
        p.update(0, 400);
        p.update(0, 1000);
        p.update(1, 1000);
        p.update(2, 5000);
        assert_eq!(p.sample(start + Duration::from_secs(2)), (7000, 1000));
        assert_eq!(p.sample(start + Duration::from_secs(3)), (7000, 0));
    }
}
