use std::fs;
use std::io::BufReader;
use std::path::{Component, Path, PathBuf};
use std::sync::{RwLock};
use crate::utils::LinkedHashMap;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime, Manager};
use crate::utils::db_manager::{create_manifest,create_repository,delete_manifest_by_id,get_installs_by_manifest_id,get_manifest_info_by_filename,get_settings,get_manifests_by_repository_id,get_repositories,get_repository_info_by_github_id,update_manifest_enabled_by_id};
use crate::utils::{models::{RepositoryManifest, RunnerManifest, GameManifest}, show_dialog_with_callback};
use crate::utils::git_helpers::{do_fetch, do_merge, do_reset};

#[cfg(target_os = "linux")]
use crate::utils::{run_async_command, runner_from_runner_version};
#[cfg(target_os = "linux")]
use crate::utils::db_manager::{create_installed_runner, update_install_runner_location_by_id, update_install_runner_version_by_id, get_installs, get_installed_runner_info_by_version, update_installed_runner_is_installed_by_version};

fn manifest_branch() -> &'static str { if cfg!(debug_assertions) { "next" } else { "main" } }

fn clone_repo(url: &str, path: &PathBuf) -> Result<git2::Repository, git2::Error> {
    if cfg!(debug_assertions) { git2::build::RepoBuilder::new().branch("next").clone(url, path) } else { git2::Repository::clone(url, path) }
}

pub fn setup_official_repository<R: Runtime>(app: &AppHandle<R>, path: &PathBuf) {
    let url = "https://github.com/TwintailTeam/game-manifests.git";

    let tmp = url.split("/").collect::<Vec<&str>>()[4];
    let user = url.split("/").collect::<Vec<&str>>()[3];
    let repo_name = tmp.split(".").collect::<Vec<&str>>()[0];

    let repo_path = path.join(format!("{}/{}", user, repo_name).as_str());
    let repo_manifest = repo_path.join("repository.json");

    if !path.exists() { return; } else if !repo_path.exists() {
        let r= clone_repo(url, &repo_path);

        if repo_manifest.exists() && r.is_ok() {
            let rm = fs::File::open(&repo_manifest).unwrap();
            let reader = BufReader::new(rm);
            let rma: RepositoryManifest = serde_json::from_reader(reader).unwrap();

            let repo_id = uuid::Uuid::now_v7().to_string();
            create_repository(app, repo_id.clone(), format!("{user}/{repo_name}").as_str()).unwrap();

            for m in rma.manifests {
                let mf = fs::File::open(&repo_path.join(&m.as_str())).unwrap();
                let reader = BufReader::new(mf);
                let mi: GameManifest = serde_json::from_reader(reader).unwrap();

                let cuid = uuid::Uuid::now_v7().to_string();
                create_manifest(app, cuid.clone(), repo_id.clone(), mi.display_name.as_str(), m.as_str(), true).unwrap();
            }
            ()
        } else {
            log::error!("Repo manifest not found! or cloning repository failed!");
            show_dialog_with_callback(app, "error", "TwintailLauncher", "dialogs.repo_clone_failed", None, None, None);
        }
    } else {
        log::debug!("Official game repository is already cloned!");
        #[cfg(debug_assertions)]
        { println!("Official game repository is already cloned!"); }
        let r = update_repositories(&repo_path);
        match r {
            Ok(_) => {}
            Err(e) => { let err = e.to_string(); show_dialog_with_callback(app, "warning", "TwintailLauncher", "dialogs.repo_fetch_game_manifest_failed", None, None, Some(std::collections::HashMap::from([("error", err.as_str())]))); }
        }
    }
}

// === CUSTOM REPOSITORIES ===

/// Built-in repositories, highest priority first. They are never treated as custom ones.
const OFFICIAL_REPOSITORIES: [&str; 4] = ["RARAGISAN/game-manifests", "RARAGISAN/runner-manifests", "TwintailTeam/game-manifests", "TwintailTeam/runner-manifests"];

/// Why a custom repository could not be added. `code` maps to `repo_manager.errors.<code>` in the locales.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct AddRepositoryError {
    pub code: &'static str,
    pub detail: String,
}

impl AddRepositoryError {
    fn new(code: &'static str, detail: impl Into<String>) -> Self { Self { code, detail: detail.into() } }
}

#[derive(Serialize, Debug, Clone)]
pub struct AddedRepository {
    pub github_id: String,
    pub games: Vec<String>,
}

#[derive(Debug, PartialEq)]
struct RepositorySource {
    url: String,
    owner: String,
    name: String,
}

/// Accepts `https://host/owner/repo(.git)` or the `owner/repo` GitHub shorthand.
/// Owner and name become directories under `manifests`, so only plain names are allowed.
fn parse_repository_url(input: &str) -> Option<RepositorySource> {
    let input = input.trim();
    let (host, path) = match input.split_once("://") {
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("https") => rest.split_once('/')?,
        Some(_) => return None,
        None => ("github.com", input),
    };
    let valid_host = !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'));

    let path = path.strip_suffix('/').unwrap_or(path);
    let (owner, name) = path.split_once('/')?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    let valid_name = |n: &str| !n.is_empty() && !n.starts_with('.') && !n.ends_with('.') && n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));

    if !valid_host || !valid_name(owner) || !valid_name(name) { return None; }
    Some(RepositorySource { url: format!("https://{host}/{owner}/{name}.git"), owner: owner.to_string(), name: name.to_string() })
}

/// Manifest names come from the repository, so they must not point outside of it.
fn is_plain_filename(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!((parts.next(), parts.next()), (Some(Component::Normal(_)), None)) && !name.contains(['/', '\\'])
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    serde_json::from_reader(BufReader::new(file)).map_err(|e| e.to_string())
}

/// Reads every game manifest a repository lists. A custom repository is only accepted when all of them are usable.
fn read_game_repository(path: &Path) -> Result<Vec<(String, GameManifest)>, AddRepositoryError> {
    let index = path.join("repository.json");
    if !index.is_file() { return Err(AddRepositoryError::new("missing_manifest", "")); }
    let rma: RepositoryManifest = read_json(&index).map_err(|e| AddRepositoryError::new("invalid_manifest", format!("repository.json: {e}")))?;
    if rma.manifests.is_empty() { return Err(AddRepositoryError::new("no_games", "")); }

    let mut games: Vec<(String, GameManifest)> = Vec::new();
    for m in rma.manifests {
        let invalid = |reason: String| AddRepositoryError::new("invalid_manifest", format!("{m}: {reason}"));
        if !is_plain_filename(&m) { return Err(invalid("not a plain file name".to_string())); }
        let gm: GameManifest = read_json(&path.join(&m)).map_err(invalid)?;
        // The launcher looks games up as "<biz>.json"
        if m != format!("{}.json", gm.biz) { return Err(invalid(format!("file name must be \"{}.json\"", gm.biz))); }
        if games.iter().any(|(f, _)| f.eq_ignore_ascii_case(&m)) { return Err(invalid("listed more than once".to_string())); }
        games.push((m, gm));
    }
    Ok(games)
}

fn clone_error(e: git2::Error) -> AddRepositoryError {
    let code = match (e.code(), e.class()) {
        // Hosts ask for credentials when a repository is private or does not exist
        (git2::ErrorCode::NotFound | git2::ErrorCode::Auth, _) => "not_found",
        (_, git2::ErrorClass::Net | git2::ErrorClass::Os | git2::ErrorClass::Ssl) => "network",
        (_, git2::ErrorClass::Http) if e.message().contains("404") || e.message().contains("authentication") => "not_found",
        _ => "clone_failed",
    };
    AddRepositoryError::new(code, e.message())
}

pub fn clone_new_repository<R: Runtime>(app: &AppHandle<R>, data_path: &Path, url: &str) -> Result<AddedRepository, AddRepositoryError> {
    let source = parse_repository_url(url).ok_or_else(|| AddRepositoryError::new("invalid_url", ""))?;
    let github_id = format!("{}/{}", source.owner, source.name);

    let repos = get_repositories(app).unwrap_or_default();
    let known = repos.iter().find(|r| r.github_id.eq_ignore_ascii_case(&github_id));
    let github_id = known.map(|r| r.github_id.clone()).unwrap_or(github_id);
    let repo_path = data_path.join("manifests").join(&github_id);
    if known.is_some() && repo_path.exists() { return Err(AddRepositoryError::new("already_added", github_id)); }

    // Clone outside of "manifests" so a repository that turns out to be invalid never gets loaded
    let staging = data_path.join(format!("manifests_staging_{}", uuid::Uuid::now_v7()));
    let result = (|| {
        let io_error = |e: std::io::Error| AddRepositoryError::new("clone_failed", e.to_string());
        let cloned = !repo_path.exists();
        if cloned {
            fs::create_dir_all(&staging).map_err(io_error)?;
            // Custom repositories always follow their own default branch, only the official ones have "next"
            git2::Repository::clone(&source.url, &staging).map_err(clone_error)?;
        }
        let games = read_game_repository(if cloned { &staging } else { &repo_path })?;

        // Manifests are looked up by file name everywhere, a second one with the same name would replace the first
        for r in repos.iter().filter(|r| r.github_id != github_id) {
            for m in get_manifests_by_repository_id(app, r.id.clone()).unwrap_or_default() {
                if games.iter().any(|(f, _)| f.eq_ignore_ascii_case(&m.filename)) {
                    return Err(AddRepositoryError::new("game_conflict", format!("{} ({})", m.filename, r.github_id)));
                }
            }
        }

        if cloned {
            fs::create_dir_all(repo_path.parent().unwrap()).map_err(io_error)?;
            fs::rename(&staging, &repo_path).map_err(io_error)?;
        }
        Ok(games)
    })();
    if staging.exists() { let _ = fs::remove_dir_all(&staging); }
    let games = result?;

    if known.is_none() { create_repository(app, uuid::Uuid::now_v7().to_string(), &github_id).map_err(|e| AddRepositoryError::new("clone_failed", e.to_string()))?; }

    let ml = app.state::<ManifestLoaders>();
    let mut loader = ml.game.0.write().unwrap();
    let mut names = Vec::new();
    for (filename, gm) in games {
        update_manifest_table(app, filename.clone(), &gm.display_name, repo_path.clone());
        names.push(gm.display_name.clone());
        loader.insert(filename, gm);
    }
    Ok(AddedRepository { github_id, games: names })
}

/// Pulls the latest manifests of every custom repository when the user turned that on.
pub fn update_custom_repositories<R: Runtime>(app: &AppHandle<R>, path: &Path) {
    if get_settings(app).map(|s| s.third_party_repo_updates == 0).unwrap_or(true) { return; }

    let mut errors = Vec::new();
    for r in get_repositories(app).unwrap_or_default() {
        if OFFICIAL_REPOSITORIES.contains(&r.github_id.as_str()) { continue; }
        let repo_path = path.join(&r.github_id);
        if !repo_path.exists() { continue; }
        if let Err(e) = update_custom_repository(&repo_path) {
            log::warn!("Failed to update repository {}: {}", r.github_id, e);
            errors.push(format!("{}: {}", r.github_id, e.message()));
        }
    }
    if !errors.is_empty() {
        let err = errors.join("\n");
        show_dialog_with_callback(app, "warning", "TwintailLauncher", "dialogs.repo_fetch_3rdparty_failed", None, None, Some(std::collections::HashMap::from([("error", err.as_str())])));
    }
}

fn update_custom_repository(path: &Path) -> Result<(), git2::Error> {
    let repo = git2::Repository::open(path)?;
    let branch = repo.head()?.shorthand()?.to_string();
    let mut remote = repo.find_remote("origin")?;
    let fetch_commit = do_fetch(&repo, &[branch.as_str()], &mut remote)?;
    // Nobody edits this clone, so follow the remote even when its history was rewritten
    do_reset(&repo, &fetch_commit)
}

pub fn update_repositories(path: &PathBuf) -> Result<bool, git2::Error> {
    let repo = git2::Repository::open(&path);

    if repo.is_ok() && path.exists() {
        let r = repo?;
        let mut remote = r.find_remote("origin")?;
        let branch = manifest_branch();
        let fetch_commit = do_fetch(&r, &[branch], &mut remote)?;
        do_merge(&r, branch, fetch_commit)?;
        log::debug!("Successfully updated repositories!");
        #[cfg(debug_assertions)]
        { println!("Successfully updated repositories!"); }
        Ok(true)
    } else {
        log::debug!("Failed to fetch repository updates!");
        #[cfg(debug_assertions)]
        { println!("Failed to fetch repository updates!"); }
        Ok(false)
    }
}

#[cfg(target_os = "linux")]
pub fn setup_compatibility_repository<R: Runtime>(app: &AppHandle<R>, path: &PathBuf) {
    let url = "https://github.com/TwintailTeam/runner-manifests.git";

    let tmp = url.split("/").collect::<Vec<&str>>()[4];
    let user = url.split("/").collect::<Vec<&str>>()[3];
    let repo_name = tmp.split(".").collect::<Vec<&str>>()[0];

    let repo_path = path.join(format!("{}/{}", user, repo_name).as_str());
    let repo_manifest = repo_path.join("repository.json");

    if !path.exists() {
        return;
    } else if !repo_path.exists() {
        if clone_repo(url, &repo_path).is_err() {
            log::error!("Failed to clone compatibility repository!");
            show_dialog_with_callback(app, "error", "TwintailLauncher", "dialogs.repo_clone_failed", None, None, None);
            return;
        }

        if repo_manifest.exists() {
            let rm = fs::File::open(&repo_manifest).unwrap();
            let reader = BufReader::new(rm);
            let rma: RepositoryManifest = serde_json::from_reader(reader).unwrap();

            let repo_id = uuid::Uuid::now_v7().to_string();
            create_repository(app, repo_id.clone(), format!("{user}/{repo_name}").as_str()).unwrap();

            for m in rma.manifests {
                let mf = fs::File::open(&repo_path.join(&m.as_str()));
                match mf {
                    Ok(mm) => {
                        let reader = BufReader::new(mm);
                        let mi: RunnerManifest = serde_json::from_reader(reader).unwrap();
                        let cuid = uuid::Uuid::now_v7().to_string();
                        create_manifest(app, cuid.clone(), repo_id.clone(), mi.display_name.as_str(), m.as_str(), true).unwrap();
                    }
                    Err(_) => {}
                }
            }
            ()
        }
    } else {
        log::debug!("Official compatibility repository is already cloned!");
        #[cfg(debug_assertions)]
        { println!("Official compatibility repository is already cloned!"); }
        let r = update_repositories(&repo_path);
        match r {
            Ok(_) => {}
            Err(e) => { let err = e.to_string(); show_dialog_with_callback(app, "warning", "TwintailLauncher", "dialogs.repo_fetch_compat_failed", None, None, Some(std::collections::HashMap::from([("error", err.as_str())]))); }
        }
    }
}

#[cfg(target_os = "windows")]
pub fn setup_compatibility_repository<R: Runtime>(_app: &AppHandle<R>, _path: &PathBuf) {}

// === MANIFESTS ===

pub fn load_manifests<R: Runtime>(app: &AppHandle<R>, data_path: PathBuf) {
        let manifets_path = data_path.join("manifests");

        if !manifets_path.exists() {
            fs::create_dir_all(&manifets_path).unwrap();
        } else {
            for p in repository_dirs(&manifets_path) {
                log::debug!("Loading manifests from: {}", p.display());
                #[cfg(debug_assertions)]
                { println!("Loading manifests from: {}", p.display()); }
                let repo_manifest = p.join("repository.json");

                if repo_manifest.exists() {
                    let rma: RepositoryManifest = match read_json(&repo_manifest) {
                        Ok(r) => r,
                        Err(e) => { log::error!("Skipping repository {}: {}", p.display(), e); continue; }
                    };

                    let ml = app.state::<ManifestLoaders>().clone();

                    let mut tmp = ml.game.0.write().unwrap();
                    #[cfg(target_os = "linux")]
                    let mut tmp1 = ml.runner.0.write().unwrap();

                    for m in rma.manifests {
                        if !is_plain_filename(&m) { log::error!("Skipping manifest {} from {}: not a plain file name", m, p.display()); continue; }
                        let mp = p.join(&m.as_str());
                        if mp.exists() {
                            let manifest_data = match read_json(&mp) {
                                Ok(d) => d,
                                Err(e) => { log::error!("Skipping manifest {}: {}", mp.display(), e); continue; }
                            };

                            match manifest_data {
                                ManifestData::Game(mi) => {
                                    // Official repositories load first, so a custom one can never replace their games
                                    if tmp.get(&m).is_some() { log::error!("Skipping manifest {}: another repository already provides it", mp.display()); continue; }
                                    tmp.insert(m.clone(), mi.clone());
                                    update_manifest_table(&app, m.clone(), mi.display_name.clone().as_str(), p.clone());
                                    log::debug!("Loaded game manifest {}", m.as_str());
                                    #[cfg(debug_assertions)]
                                    { println!("Loaded game manifest {}", m.as_str()); }
                                }
                                #[cfg(target_os = "linux")]
                                ManifestData::Runner(ri) => {
                                    if tmp1.get(&m).is_some() { log::error!("Skipping manifest {}: another repository already provides it", mp.display()); continue; }
                                    tmp1.insert(m.clone(), ri.clone());
                                    update_manifest_table(&app, m.clone(), ri.display_name.clone().as_str(), p.clone());
                                    log::debug!("Loaded compatibility manifest {}", m.as_str());
                                    #[cfg(debug_assertions)]
                                    { println!("Loaded compatibility manifest {}", m.as_str()); }
                                }
                                #[cfg(target_os = "windows")]
                                ManifestData::Runner(_) => {}
                            }
                        } else {
                            // Delete manifests that no longer exist
                            let dbm = get_manifest_info_by_filename(&app, m.clone());
                            if dbm.is_some() {
                                let ml = dbm.unwrap();
                                #[cfg(target_os = "linux")]
                                {
                                    let dbr = crate::utils::db_manager::get_repository_info_by_id(&app, ml.repository_id.clone());
                                    if dbr.is_some() {
                                        let dbrr = dbr.unwrap();
                                        if dbrr.github_id.contains("runner-manifests") {
                                            let installs = get_installs(&app);
                                            if installs.is_some() {
                                                let install = installs.unwrap();
                                                // Fallback installs that use deprecated runner
                                                for i in install {
                                                    let ir = runner_from_runner_version(app, i.runner_version.clone()).unwrap_or_default();
                                                    if ir == m {
                                                        let file = fs::File::open(p.join("proton_cachyos.json")).unwrap();
                                                        let reader = BufReader::new(file);
                                                        let manifest_data = serde_json::from_reader(reader).unwrap();
                                                        match manifest_data {
                                                            ManifestData::Game(_mi) => {}
                                                            #[cfg(target_os = "linux")]
                                                            ManifestData::Runner(ri) => {
                                                                let first = ri.versions.first().unwrap();
                                                                let np = i.runner_path.replace(i.runner_version.as_str(), first.version.as_str());
                                                                let pp = Path::new(&np).to_path_buf();
                                                                let installedr = get_installed_runner_info_by_version(&app, first.version.clone());
                                                                if installedr.is_none() { create_installed_runner(&app, first.version.clone(), true, np.clone()).unwrap(); } else { update_installed_runner_is_installed_by_version(&app, first.version.clone(), true); }
                                                                let mut dl_url = first.url.clone();
                                                                if let Some(ref urls) = first.urls { #[cfg(target_arch = "x86_64")] { dl_url = urls.x86_64.clone(); } #[cfg(target_arch = "aarch64")] { dl_url = if urls.aarch64.is_empty() { first.url.clone() } else { urls.aarch64.clone() }; } }
                                                                let mut dl_hash = first.hash.clone();
                                                                if let Some(ref urls) = first.urls { #[cfg(target_arch = "x86_64")] { dl_hash = urls.x86_64_hash.clone(); } #[cfg(target_arch = "aarch64")] { dl_hash = if urls.aarch64.is_empty() { first.hash.clone() } else { urls.aarch64_hash.clone() }; } }
                                                                if !pp.exists() {
                                                                    fs::create_dir_all(&pp).unwrap();
                                                                    run_async_command(async { fischl::compat::download_runner(dl_url.clone(), pp.to_str().unwrap().to_string(), dl_hash, true, move |_current, _total, _net, _disk| {}, move |_current, _total| {}).await });
                                                                } else {
                                                                    run_async_command(async { fischl::compat::download_runner(dl_url, pp.to_str().unwrap().to_string(), dl_hash, true, move |_current, _total, _net, _disk| {}, move |_current, _total| {}).await });
                                                                }
                                                                update_install_runner_location_by_id(&app, i.id.clone(), np.clone());
                                                                update_install_runner_version_by_id(&app, i.id, first.version.clone());
                                                            }
                                                            #[cfg(target_os = "windows")]
                                                            ManifestData::Runner(_) => {}
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                // Installs reference their manifest, deleting it from under them fails
                                if get_installs_by_manifest_id(&app, ml.id.clone()).is_none() { delete_manifest_by_id(app, ml.id).unwrap(); }
                            } // cleanup end
                        }
                    }
                    drop(tmp);
                    #[cfg(target_os = "linux")]
                    drop(tmp1);
                } else {
                    log::debug!("Failed to load manifests from {}! Not a valid KeqingLauncher repository?", p.display());
                    #[cfg(debug_assertions)]
                    { println!("Failed to load manifests from {}! Not a valid KeqingLauncher repository?", p.display()); }
                }
            }
        }
        cleanup_unloaded_manifests(app);
    }

/// Every "<owner>/<name>" directory, official repositories first.
fn repository_dirs(path: &Path) -> Vec<PathBuf> {
    let subdirs = |p: &Path| -> Vec<PathBuf> { fs::read_dir(p).unwrap().map(|d| d.unwrap().path()).filter(|d| d.is_dir()).collect() };
    let mut dirs: Vec<PathBuf> = subdirs(path).iter().flat_map(|owner| subdirs(owner)).collect();
    dirs.sort_by_key(|d| (OFFICIAL_REPOSITORIES.iter().position(|r| *d == path.join(r)).unwrap_or(OFFICIAL_REPOSITORIES.len()), d.clone()));
    dirs
}

fn cleanup_unloaded_manifests<R: Runtime>(app: &AppHandle<R>) {
    let game_loader = app.state::<ManifestLoaders>().game.0.read().unwrap().clone();
    #[cfg(target_os = "linux")]
    let runner_loader = app.state::<ManifestLoaders>().runner.0.read().unwrap().clone();

    if let Some(repos) = get_repositories(app) {
        for repo in repos {
            if let Some(manifests) = get_manifests_by_repository_id(app, repo.id) {
                for m in manifests {
                    let loaded = game_loader.contains_key(&m.filename);
                    #[cfg(target_os = "linux")]
                    let loaded = loaded || runner_loader.contains_key(&m.filename);
                    if !loaded && m.enabled { update_manifest_enabled_by_id(app, m.id, false); }
                }
            }
        }
    }
}

fn update_manifest_table<R: Runtime>(app: &AppHandle<R>, filename: String, display_name: &str, path: PathBuf) {
    let dbm = get_manifest_info_by_filename(&app, filename.clone());
    if dbm.is_none() {
        let user = path.parent().unwrap().components().last().unwrap().as_os_str().to_str().unwrap();
        let repo_name = path.components().last().unwrap().as_os_str().to_str().unwrap();

        let dbr = get_repository_info_by_github_id(&app, format!("{user}/{repo_name}"));
        if dbr.is_some() {
            let dbrr = dbr.unwrap();
            let cuid = uuid::Uuid::now_v7().to_string();
            create_manifest(&app, cuid, dbrr.id, display_name, filename.as_str(), true).unwrap();
        }
    } else if let Some(m) = dbm { if !m.enabled { update_manifest_enabled_by_id(app, m.id, true); } }
}

pub fn get_manifests<R: Runtime>(app: &AppHandle<R>) -> LinkedHashMap<String, GameManifest> {
    app.state::<ManifestLoaders>().game.0.read().unwrap().clone()
}

pub fn get_manifest<R: Runtime>(app: &AppHandle<R>, filename: String) -> Option<GameManifest> {
    let loader = app.state::<ManifestLoaders>().game.0.read().unwrap().clone();

    if loader.contains_key(&filename) {
        let content = loader.get(&filename).unwrap();
        Some(content.clone())
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
pub fn get_compatibilities<R: Runtime>(app: &AppHandle<R>) -> LinkedHashMap<String, RunnerManifest> {
    app.state::<ManifestLoaders>().runner.0.read().unwrap().clone()
}

#[cfg(target_os = "linux")]
pub fn get_compatibility<R: Runtime>(app: &AppHandle<R>, filename: &String) -> Option<RunnerManifest> {
    let loader = app.state::<ManifestLoaders>().runner.0.read().unwrap().clone();

    if loader.contains_key(filename) {
        let content = loader.get(filename).unwrap();
        Some(content.clone())
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
#[derive(Default)]
pub struct RunnerLoader(pub RwLock<LinkedHashMap<String, RunnerManifest>>);

#[derive(Default)]
pub struct ManifestLoader(pub RwLock<LinkedHashMap<String, GameManifest>>);

pub struct ManifestLoaders {
    pub game: ManifestLoader,
    #[cfg(target_os = "linux")]
    pub runner: RunnerLoader,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(untagged)]
enum ManifestData {
    Game(GameManifest),
    Runner(RunnerManifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ttl-repo-test-{}", uuid::Uuid::now_v7()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn game(biz: &str) -> String {
        let runner = serde_json::json!({"enabled": false, "runner_version": ""});
        serde_json::json!({
            "version": 1, "display_name": "Test Game", "biz": biz, "latest_version": "1.0.0", "game_versions": [], "telemetry_hosts": [],
            "paths": {"audio_pkg_res_dir": "", "exe_filename": "game.exe", "installation_dir": "", "screenshot_dir": "", "screenshot_dir_relative_to": ""},
            "assets": {"game_icon": "", "game_background": ""},
            "extra": {
                "switches": {"fps_unlocker": false, "jadeite": false, "xxmi": false, "graphics_api": false},
                "compat_overrides": {
                    "install_to_prefix": false, "disable_protonfixes": false, "protonfixes_id": "", "protonfixes_store": "", "stub_wintrust": false, "block_first_req": false,
                    "proton_compat_config": [], "override_runner": {"linux": runner, "macos": runner}, "min_runner_versions": [], "winetricks_verbs": []
                },
                "fps_unlock_options": [], "steam_import_config": {"enabled": false, "steam_appid_txt": "", "steam_api_dll": ""}, "graphics_api_options": {"options": [], "default": ""}
            }
        }).to_string()
    }

    fn repository(manifests: &[&str], files: &[(&str, String)]) -> PathBuf {
        let dir = temp_dir();
        let index = serde_json::json!({"name": "Test", "description": "", "maintainers": [], "manifests": manifests});
        fs::write(dir.join("repository.json"), index.to_string()).unwrap();
        for (name, content) in files { fs::write(dir.join(name), content).unwrap(); }
        dir
    }

    fn commit(repo: &git2::Repository, content: &str, parents: &[&git2::Commit]) -> git2::Oid {
        fs::write(repo.workdir().unwrap().join("file.txt"), content).unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("file.txt")).unwrap();
        index.write().unwrap();
        let tree = repo.find_tree(index.write_tree().unwrap()).unwrap();
        let sig = git2::Signature::now("test", "test@localhost").unwrap();
        repo.commit(None, &sig, &sig, content, &tree, parents).unwrap()
    }

    #[test]
    fn parses_repository_urls() {
        let expected = |url: &str, owner: &str, name: &str| Some(RepositorySource { url: url.to_string(), owner: owner.to_string(), name: name.to_string() });
        for input in ["https://github.com/some-one/my.games", "https://github.com/some-one/my.games.git", " https://github.com/some-one/my.games/ ", "some-one/my.games"] {
            assert_eq!(parse_repository_url(input), expected("https://github.com/some-one/my.games.git", "some-one", "my.games"), "{input}");
        }
        assert_eq!(parse_repository_url("https://codeberg.org/a/b"), expected("https://codeberg.org/a/b.git", "a", "b"));
    }

    #[test]
    fn rejects_bad_repository_urls() {
        for input in ["", "games", "https://", "https://github.com", "https://github.com/a", "https://github.com/a/b/tree/main", "http://github.com/a/b", "file:///a/b", "git@github.com:a/b.git", "https://user:pw@github.com/a/b", "https://github.com/../b", "https://github.com/a/..", "a/.git", "a\\b/c", "https://github.com/a/b?x=1"] {
            assert_eq!(parse_repository_url(input), None, "{input}");
        }
    }

    #[test]
    fn reads_a_valid_repository() {
        let dir = repository(&["a_global.json"], &[("a_global.json", game("a_global"))]);
        let games = read_game_repository(&dir).unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].0, "a_global.json");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn rejects_invalid_repositories() {
        let cases = [
            (temp_dir(), "missing_manifest"),
            (repository(&[], &[]), "no_games"),
            (repository(&["a.json"], &[]), "invalid_manifest"),
            (repository(&["a.json"], &[("a.json", "{}".to_string())]), "invalid_manifest"),
            (repository(&["a.json"], &[("a.json", game("b"))]), "invalid_manifest"),
            (repository(&["../a.json"], &[]), "invalid_manifest"),
            (repository(&["a.json", "a.json"], &[("a.json", game("a"))]), "invalid_manifest"),
        ];
        for (dir, code) in cases {
            assert_eq!(read_game_repository(&dir).unwrap_err().code, code);
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn official_repositories_load_first() {
        let dir = temp_dir();
        for r in ["Aaa/games", "RARAGISAN/another", "TwintailTeam/game-manifests", "RARAGISAN/game-manifests"] { fs::create_dir_all(dir.join(r)).unwrap(); }
        let expected = ["RARAGISAN/game-manifests", "TwintailTeam/game-manifests", "Aaa/games", "RARAGISAN/another"].map(|r| dir.join(r));
        assert_eq!(repository_dirs(&dir), expected);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn updates_follow_the_default_branch_and_rewritten_history() {
        let (origin_path, clone_path) = (temp_dir(), temp_dir());
        let origin = git2::Repository::init(&origin_path).unwrap();
        origin.set_head("refs/heads/trunk").unwrap();
        let first = commit(&origin, "one", &[]);
        origin.reference("refs/heads/trunk", first, true, "").unwrap();
        git2::Repository::clone(origin_path.to_str().unwrap(), &clone_path).unwrap();

        let second = commit(&origin, "two", &[&origin.find_commit(first).unwrap()]);
        origin.reference("refs/heads/trunk", second, true, "").unwrap();
        update_custom_repository(&clone_path).unwrap();
        assert_eq!(fs::read_to_string(clone_path.join("file.txt")).unwrap(), "two");

        let rewritten = commit(&origin, "three", &[]);
        origin.reference("refs/heads/trunk", rewritten, true, "").unwrap();
        update_custom_repository(&clone_path).unwrap();
        assert_eq!(fs::read_to_string(clone_path.join("file.txt")).unwrap(), "three");

        fs::remove_dir_all(origin_path).unwrap();
        fs::remove_dir_all(clone_path).unwrap();
    }
}
