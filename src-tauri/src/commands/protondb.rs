use crate::utils::protondb::{CACHE_TTL_SECS, CachedRating, GameRating, Hardware, Recommendations, ReportIndex, SUMMARY_BASE_URL, fetch_rating, is_valid_appid};
use crate::utils::repo_manager::get_manifests;
use serde::Serialize;
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager, Runtime};

#[derive(Serialize)]
pub struct RecommendationsRsp {
    pub appid: Option<String>,
    pub hardware: Hardware,
    pub recommendations: Recommendations,
    /// Runner family the game manifest forces, if any
    pub required_runner: Option<String>,
    /// Timestamp of the newest report in the bundled data
    pub data_from: i64,
}

fn now() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) }

fn read_resource<R: Runtime, T: serde::de::DeserializeOwned>(app: &AppHandle<R>, name: &str) -> Option<T> {
    let path = app.path().resource_dir().ok()?.join("resources/protondb").join(name);
    let parsed = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|raw| serde_json::from_str(&raw).map_err(|e| e.to_string()));
    parsed.map_err(|e| log::error!("Failed to load {}: {}", path.display(), e)).ok()
}

/// Steam app id per game. A manifest can name its own, so custom repositories get ratings too.
fn appids<R: Runtime>(app: &AppHandle<R>) -> HashMap<String, Option<String>> {
    let bundled: HashMap<String, String> = read_resource(app, "appids.json").unwrap_or_default();
    get_manifests(app).into_iter().map(|(_, m)| {
        let appid = m.steam_appid.filter(|a| is_valid_appid(a)).or_else(|| bundled.get(&m.biz).cloned());
        (m.biz, appid)
    }).collect()
}

#[tauri::command]
pub async fn get_protondb_ratings<R: Runtime>(app: AppHandle<R>) -> HashMap<String, GameRating> {
    let cache_path = app.path().app_data_dir().map(|d| d.join("protondb_ratings.json")).ok();
    let mut cache: HashMap<String, CachedRating> = cache_path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|raw| serde_json::from_str(&raw).ok()).unwrap_or_default();
    let client = reqwest::Client::builder().timeout(Duration::from_secs(8)).user_agent(concat!("TwintailLauncher/", env!("CARGO_PKG_VERSION"))).build().ok();
    let now = now();
    let (mut out, mut changed, mut offline) = (HashMap::new(), false, false);

    for (biz, appid) in appids(&app) {
        let Some(appid) = appid else {
            out.insert(biz, GameRating { status: "not_on_steam".into(), appid: None, stale: false, rating: None });
            continue;
        };
        let fresh = cache.get(&appid).is_some_and(|c| now - c.fetched_at < CACHE_TTL_SECS);
        let mut stale = false;
        if !fresh {
            // After one failure do not make the user wait for a timeout per game
            let result = match &client { Some(c) if !offline => fetch_rating(c, SUMMARY_BASE_URL, &appid, now).await, _ => Err("offline".into()) };
            match result {
                Ok(r) => { cache.insert(appid.clone(), r); changed = true; }
                Err(e) => { if !offline { log::warn!("Could not fetch ProtonDB rating for {}: {}", appid, e); } offline = true; stale = true; }
            }
        }
        let rating = cache.get(&appid).cloned();
        let status = match &rating { Some(r) if r.tier.is_some() => "rated", Some(_) => "unrated", None => "unavailable" };
        out.insert(biz, GameRating { status: status.into(), appid: Some(appid), stale: stale && rating.is_some(), rating });
    }

    if let (true, Some(path)) = (changed, cache_path) {
        if let Err(e) = std::fs::write(&path, serde_json::to_string(&cache).unwrap_or_default()) { log::warn!("Could not save ProtonDB ratings: {}", e); }
    }
    out
}

#[cfg(target_os = "linux")]
#[tauri::command]
pub async fn get_protondb_recommendations<R: Runtime>(app: AppHandle<R>, biz: String) -> Option<RecommendationsRsp> {
    use crate::utils::protondb::{detect_hardware, match_runner, recommend};
    use crate::utils::{is_runner_lower, is_using_overriden_runner, repo_manager::get_compatibilities};

    let (_, manifest) = get_manifests(&app).into_iter().find(|(_, m)| m.biz == biz)?;
    let appid = appids(&app).remove(&biz).flatten();
    let index: ReportIndex = read_resource(&app, "reports.json").unwrap_or_default();
    let compat = manifest.extra.compat_overrides;
    let required = Some(compat.override_runner.linux).filter(|o| o.enabled && !o.runner_version.is_empty()).map(|o| o.runner_version);

    // Only offer runners the launch checks would accept
    let available: Vec<String> = get_compatibilities(&app).into_iter().flat_map(|(_, m)| m.versions).map(|v| v.version)
        .filter(|v| !is_runner_lower(compat.min_runner_versions.clone(), v.clone()))
        .filter(|v| required.as_ref().is_none_or(|r| is_using_overriden_runner(v.clone(), r.clone())))
        .collect();

    let hardware = tauri::async_runtime::spawn_blocking(detect_hardware).await.unwrap_or_default();
    let reports = appid.as_ref().and_then(|a| index.games.get(a)).map(Vec::as_slice).unwrap_or_default();
    let recommendations = recommend(reports, &hardware, now(), |family, versions| match_runner(family, versions, &available));
    Some(RecommendationsRsp { appid, hardware, recommendations, required_runner: required, data_from: index.generated_from })
}

#[cfg(target_os = "windows")]
#[tauri::command]
pub async fn get_protondb_recommendations<R: Runtime>(_app: AppHandle<R>, _biz: String) -> Option<RecommendationsRsp> { None }
