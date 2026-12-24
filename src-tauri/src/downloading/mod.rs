use crate::utils::models::FullGameFile;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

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
}

/// Entries without file_path are archives extracted into the install root. Entries with file_path are archives holding that single file,
/// they get their own staging folder because file names repeat across folders (qmldir, plugins.qmltypes...).
/// Stage is "downloading" or "repairing". Returns None if file_path would escape the install directory.
pub fn multifile_target(install_dir: &Path, stage: &str, idx: usize, file: &FullGameFile) -> Option<MultifileTarget> {
    let archive_name = file.file_url.split('/').last().unwrap_or_default();
    if file.file_path.is_empty() {
        return Some(MultifileTarget { work_dir: install_dir.to_path_buf(), archive: install_dir.join(stage).join("staging").join(archive_name), extract_dir: install_dir.to_path_buf(), output: None });
    }

    let rel = Path::new(&file.file_path);
    if file.file_path.contains('\\') || !rel.components().all(|c| matches!(c, Component::Normal(_))) { return None; }
    let output = install_dir.join(rel);
    let work_dir = install_dir.join(stage).join("files").join(idx.to_string());
    Some(MultifileTarget { archive: work_dir.join(stage).join("staging").join(archive_name), work_dir, extract_dir: output.parent()?.to_path_buf(), output: Some(output) })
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
    fn multifile_rejects_paths_outside_install() {
        for p in ["../x", "/etc/x", "a/../../x", "a\\..\\x"] { assert!(multifile_target(Path::new("/g"), "downloading", 0, &entry("https://cdn/x.zip", p)).is_none(), "{p}"); }
    }
}
