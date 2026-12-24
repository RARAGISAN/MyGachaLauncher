//! ProtonDB ratings and hardware-aware recommendations.
//!
//! Ratings come from the summary endpoint the ProtonDB website uses and are cached on disk.
//! Recommendations are computed locally from the bundled index of community reports
//! (resources/protondb/reports.json, built by scripts/protondb/build_index.py), so the
//! user's hardware never leaves the machine.

#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub const SUMMARY_BASE_URL: &str = "https://www.protondb.com/api/v1/reports/summaries";
pub const CACHE_TTL_SECS: i64 = 24 * 3600;
const RECENCY_HALF_LIFE_DAYS: f64 = 120.0;
/// Reports needed before something is suggested at all
const MIN_SUPPORT: usize = 2;
/// The long tail past this is mostly troubleshooting switches that few people needed
const MAX_ENV: usize = 6;

// === RATINGS ===

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct SummaryResponse {
    tier: String,
    trending_tier: Option<String>,
    confidence: Option<String>,
    total: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct CachedRating {
    /// None means ProtonDB answered that it has no rating for this app
    pub tier: Option<String>,
    pub trending_tier: Option<String>,
    pub confidence: Option<String>,
    pub total: u64,
    pub fetched_at: i64,
}

#[derive(Serialize, Debug, Clone)]
pub struct GameRating {
    /// "rated", "unrated" (on Steam, no rating yet), "not_on_steam" or "unavailable" (could not be fetched)
    pub status: String,
    pub appid: Option<String>,
    pub stale: bool,
    pub rating: Option<CachedRating>,
}

pub fn is_valid_appid(appid: &str) -> bool { !appid.is_empty() && appid.len() <= 10 && appid.bytes().all(|b| b.is_ascii_digit()) }

pub async fn fetch_rating(client: &reqwest::Client, base_url: &str, appid: &str, now: i64) -> Result<CachedRating, String> {
    let rsp = client.get(format!("{base_url}/{appid}.json")).send().await.map_err(|e| e.to_string())?;
    if rsp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(CachedRating { tier: None, trending_tier: None, confidence: None, total: 0, fetched_at: now });
    }
    let body: SummaryResponse = rsp.error_for_status().map_err(|e| e.to_string())?.json().await.map_err(|e| e.to_string())?;
    // "pending" is how ProtonDB says it has reports but not enough of them for a rating
    let tier = Some(body.tier.to_ascii_lowercase()).filter(|t| t != "pending");
    Ok(CachedRating { tier, trending_tier: body.trending_tier, confidence: body.confidence, total: body.total.unwrap_or(0), fetched_at: now })
}

// === HARDWARE ===

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Gpu {
    pub name: String,
    pub vendor: String,
    pub series: Option<String>,
    pub driver: String,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Hardware {
    /// Sorted so that the GPU games are expected to run on comes first
    pub gpus: Vec<Gpu>,
    pub cpu: String,
    pub ram_gb: u64,
    pub kernel: String,
    pub distro: String,
    pub wayland: bool,
    pub ntsync: bool,
}

pub fn gpu_vendor(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    if ["nvidia", "geforce", "quadro"].iter().any(|k| n.contains(k)) { "nvidia" }
    else if ["amd", "radeon", "ati "].iter().any(|k| n.contains(k)) { "amd" }
    else if n.contains("intel") { "intel" }
    else { "other" }
}

/// Hardware generation, used to decide which reports come from comparable machines.
/// The same function is applied to the user's GPU and to the reports.
pub fn gpu_series(name: &str, arch: Option<&str>) -> Option<String> {
    let n = name.to_ascii_lowercase();
    let numbers: Vec<u32> = n.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse().ok()).collect();
    match gpu_vendor(name) {
        "nvidia" => {
            let model = *numbers.iter().find(|v| (600..10000).contains(*v))?;
            if n.contains("rtx") && model >= 2000 { Some(format!("RTX {}", model / 1000 * 10)) }
            else if n.contains("gtx") && model >= 1600 { Some("GTX 16".into()) }
            else if n.contains("gtx") && model >= 1000 { Some("GTX 10".into()) }
            else if n.contains("gtx") { Some("GTX 900 or older".into()) }
            else { None }
        }
        "amd" => {
            let arch = arch.map(str::to_string).or_else(|| ["vangogh", "gfx12", "gfx115", "gfx110", "gfx103", "gfx101", "navi4", "navi3", "navi2", "navi1", "phoenix", "rembrandt", "strix"].iter().find(|a| n.contains(**a)).map(|a| a.to_string())).unwrap_or_default();
            if arch.starts_with("vangogh") || n.contains("custom gpu") || n.contains("steam deck") { return Some("Steam Deck".into()); }
            for (prefix, series) in [("gfx12", "RDNA 4"), ("navi4", "RDNA 4"), ("gfx11", "RDNA 3"), ("navi3", "RDNA 3"), ("phoenix", "RDNA 3"), ("strix", "RDNA 3"), ("gfx103", "RDNA 2"), ("navi2", "RDNA 2"), ("rembrandt", "RDNA 2"), ("gfx101", "RDNA 1"), ("navi1", "RDNA 1")] {
                if arch.starts_with(prefix) { return Some(series.into()); }
            }
            if n.contains("rx") {
                let model = *numbers.iter().find(|v| (400..10000).contains(*v))?;
                return Some(match model { 9000..=9999 => "RDNA 4", 7000..=7999 => "RDNA 3", 6000..=6999 => "RDNA 2", 5000..=5999 => "RDNA 1", _ => "Polaris" }.into());
            }
            if ["780m", "760m", "740m", "880m", "890m"].iter().any(|k| n.contains(k)) { return Some("RDNA 3".into()); }
            if ["680m", "660m"].iter().any(|k| n.contains(k)) { return Some("RDNA 2".into()); }
            None
        }
        "intel" => {
            if n.contains("arc") { Some(if n.contains(" b5") || n.contains(" b3") { "Arc Battlemage".into() } else { "Arc Alchemist".into() }) }
            else { Some("Integrated".into()) }
        }
        _ => None,
    }
}

fn clean_gpu_name(name: &str) -> String { name.split('(').next().unwrap_or(name).split_whitespace().collect::<Vec<_>>().join(" ") }

#[cfg(target_os = "linux")]
pub fn detect_hardware() -> Hardware {
    use std::fs::read_to_string;
    use wgpu::{Backends, DeviceType, Instance, InstanceDescriptor, InstanceFlags};

    let instance = Instance::new(&InstanceDescriptor { flags: InstanceFlags::empty(), backends: Backends::VULKAN, ..Default::default() });
    let mut found: Vec<(u8, Gpu)> = Vec::new();
    for adapter in instance.enumerate_adapters(Backends::VULKAN) {
        let info = adapter.get_info();
        let rank = match info.device_type { DeviceType::DiscreteGpu => 0, DeviceType::IntegratedGpu => 1, DeviceType::VirtualGpu => 2, _ => continue };
        let gpu = Gpu { name: clean_gpu_name(&info.name), vendor: gpu_vendor(&info.name).into(), series: gpu_series(&info.name, None), driver: format!("{} {}", info.driver, info.driver_info).trim().to_string() };
        if !found.iter().any(|(_, g)| g.name == gpu.name) { found.push((rank, gpu)); }
    }
    found.sort_by_key(|(rank, _)| *rank);

    let field = |text: &str, key: &str, sep: char| text.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_once(sep)).map(|(_, v)| v.trim().trim_matches('"').to_string()).unwrap_or_default();
    let mem = read_to_string("/proc/meminfo").unwrap_or_default();
    let ram_kb: u64 = field(&mem, "MemTotal", ':').split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
    // In a Flatpak /etc/os-release describes the runtime, the host's copy is under /run/host
    let os = read_to_string("/run/host/os-release").or_else(|_| read_to_string("/etc/os-release")).unwrap_or_default();

    Hardware {
        gpus: found.into_iter().map(|(_, g)| g).collect(),
        cpu: field(&read_to_string("/proc/cpuinfo").unwrap_or_default(), "model name", ':'),
        ram_gb: (ram_kb as f64 / 1048576.0).round() as u64,
        kernel: read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default().trim().to_string(),
        distro: field(&os, "PRETTY_NAME", '='),
        wayland: std::env::var("XDG_SESSION_TYPE").map(|v| v == "wayland").unwrap_or(false) || std::env::var("WAYLAND_DISPLAY").is_ok(),
        ntsync: std::path::Path::new("/dev/ntsync").exists(),
    }
}

// === COMMUNITY REPORTS ===

#[derive(Deserialize, Debug, Default)]
pub struct ReportIndex {
    pub generated_from: i64,
    pub games: HashMap<String, Vec<Report>>,
}

#[derive(Deserialize, Debug, Clone, Default)]
pub struct Report {
    pub t: i64,
    pub ok: bool,
    pub gpu: String,
    pub arch: Option<String>,
    pub fam: Option<String>,
    pub ver: Option<String>,
    #[serde(default)] pub env: Vec<String>,
    #[serde(default)] pub args: Vec<String>,
    #[serde(default)] pub wrap: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Needs { Nothing, Vendor(&'static str), Hybrid, Wayland, NtSync }

/// Environment variables the launcher is willing to suggest. Reports are written by strangers, so
/// anything not listed is ignored. Left out on purpose: variables the launcher sets itself
/// (SteamOS, WINEDLLOVERRIDES), and STEAMDECK=1, which makes a PC claim to be a Steam Deck to
/// the game and its anti-cheat.
const KNOWN_ENV: &[(&str, Needs)] = &[
    ("PROTON_ENABLE_WAYLAND", Needs::Wayland),
    ("PROTON_USE_NTSYNC", Needs::NtSync),
    ("PROTON_NO_NTSYNC", Needs::Nothing),
    ("PROTON_NO_ESYNC", Needs::Nothing),
    ("PROTON_NO_FSYNC", Needs::Nothing),
    ("PROTON_LOCAL_SHADER_CACHE", Needs::Nothing),
    ("PROTON_MEDIA_USE_GST", Needs::Nothing),
    ("PROTON_NO_WM_DECORATION", Needs::Nothing),
    ("PROTON_FSR4_UPGRADE", Needs::Vendor("amd")),
    ("ENABLE_LAYER_MESA_ANTI_LAG", Needs::Vendor("amd")),
    ("PROTON_DLSS_UPGRADE", Needs::Vendor("nvidia")),
    ("PROTON_ENABLE_NVAPI", Needs::Vendor("nvidia")),
    ("PROTON_ENABLE_NGX_UPDATER", Needs::Vendor("nvidia")),
    ("PROTON_NVIDIA_LIBS_NO_32BIT", Needs::Vendor("nvidia")),
    ("NVPRESENT_ENABLE_SMOOTH_MOTION", Needs::Vendor("nvidia")),
    ("DXVK_NVAPI_DRS_SETTINGS", Needs::Vendor("nvidia")),
    ("__GL_SHADER_DISK_CACHE_SKIP_CLEANUP", Needs::Vendor("nvidia")),
    ("__NV_PRIME_RENDER_OFFLOAD", Needs::Hybrid),
    ("__GLX_VENDOR_LIBRARY_NAME", Needs::Hybrid),
    ("__VK_LAYER_NV_optimus", Needs::Hybrid),
];

/// Game arguments that are safe to suggest. The graphics API ones (-dx11, -use-d3d12, ...) are left
/// out because the launcher has its own setting for them.
const KNOWN_ARGS: &[&str] = &["-SkipSplash", "-force-vulkan"];

/// Options that are safe to turn on together when the reports back them. The rest stays a manual choice:
/// fixes for one specific problem (PROTON_NO_*, PROTON_MEDIA_USE_GST), overlays, and options that change
/// how the window or the renderer works (Wayland, Gamescope, -force-vulkan).
const RECOMMENDABLE: &[&str] = &[
    "PROTON_USE_NTSYNC", "PROTON_FSR4_UPGRADE", "ENABLE_LAYER_MESA_ANTI_LAG", "PROTON_DLSS_UPGRADE", "PROTON_ENABLE_NVAPI",
    "__NV_PRIME_RENDER_OFFLOAD", "__GLX_VENDOR_LIBRARY_NAME", "__VK_LAYER_NV_optimus", "-SkipSplash", "gamemode",
];
/// Working reports an option needs to be recommended, and how many of them must come from the user's GPU vendor
const MIN_RECOMMENDED: usize = 4;
const MIN_RECOMMENDED_VENDOR: usize = 2;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Suggestion {
    pub value: String,
    /// Working reports that used it, and how many of those had a GPU of the user's generation / vendor
    pub reports: usize,
    pub same_series: usize,
    pub same_vendor: usize,
    /// Part of the launch command generated for this computer
    pub recommended: bool,
    #[serde(skip)]
    score: f64,
}

#[derive(Serialize, Debug, Clone)]
pub struct ProtonSuggestion {
    pub family: String,
    /// Version that did best in the reports, if enough of them named one
    pub version: Option<String>,
    /// Matching runner offered by the launcher, None when it has no such build or the game forbids it
    pub runner: Option<String>,
    pub working: usize,
    pub failing: usize,
    pub same_series: usize,
    #[serde(skip)]
    score: f64,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Recommendations {
    pub total: usize,
    pub working: usize,
    pub same_series: usize,
    pub same_series_working: usize,
    pub same_vendor: usize,
    pub protons: Vec<ProtonSuggestion>,
    pub env: Vec<Suggestion>,
    pub args: Vec<Suggestion>,
    pub tools: Vec<Suggestion>,
}

struct Scored<'a> { report: &'a Report, weight: f64, vendor: bool, series: bool }

fn tally<'a>(scored: &'a [Scored<'a>], pick: impl Fn(&'a Report) -> &'a [String]) -> Vec<Suggestion> {
    let mut map: BTreeMap<&str, Suggestion> = BTreeMap::new();
    for s in scored.iter().filter(|s| s.report.ok) {
        for value in pick(s.report) {
            let e = map.entry(value.as_str()).or_insert_with(|| Suggestion { value: value.clone(), reports: 0, same_series: 0, same_vendor: 0, recommended: false, score: 0.0 });
            e.reports += 1;
            e.same_series += s.series as usize;
            e.same_vendor += s.vendor as usize;
            e.score += s.weight;
        }
    }
    let mut out: Vec<Suggestion> = map.into_values().filter(|s| s.reports >= MIN_SUPPORT).collect();
    for s in &mut out {
        let name = s.value.split('=').next().unwrap_or_default();
        s.recommended = RECOMMENDABLE.contains(&name) && s.reports >= MIN_RECOMMENDED && s.same_vendor >= MIN_RECOMMENDED_VENDOR;
    }
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    out
}

/// `resolve_runner` maps a Proton family and the reported versions (best first) to a runner of the launcher.
pub fn recommend(reports: &[Report], hw: &Hardware, now: i64, resolve_runner: impl Fn(&str, &[String]) -> Option<String>) -> Recommendations {
    let gpu = hw.gpus.first();
    let hybrid = hw.gpus.len() > 1 && gpu.is_some_and(|g| g.vendor == "nvidia");
    let scored: Vec<Scored> = reports.iter().map(|report| {
        let vendor = gpu.is_some_and(|g| g.vendor != "other" && g.vendor == gpu_vendor(&report.gpu));
        let series = vendor && gpu.is_some_and(|g| g.series.is_some() && g.series == gpu_series(&report.gpu, report.arch.as_deref()));
        let hardware = if series { 4.0 } else if vendor { 1.5 } else { 0.4 };
        let age_days = (now - report.t).max(0) as f64 / 86400.0;
        Scored { report, weight: hardware * 0.5f64.powf(age_days / RECENCY_HALF_LIFE_DAYS), vendor, series }
    }).collect();

    // Proton builds: failures count against a family
    let mut families: BTreeMap<&str, (ProtonSuggestion, HashMap<&str, (usize, f64)>)> = BTreeMap::new();
    for s in &scored {
        let Some(fam) = s.report.fam.as_deref() else { continue };
        let (p, versions) = families.entry(fam).or_insert_with(|| (ProtonSuggestion { family: fam.into(), version: None, runner: None, working: 0, failing: 0, same_series: 0, score: 0.0 }, HashMap::new()));
        let sign = if s.report.ok { 1.0 } else { -1.0 };
        if s.report.ok { p.working += 1; } else { p.failing += 1; }
        p.same_series += (s.series && s.report.ok) as usize;
        p.score += sign * s.weight;
        // Reports on Valve's own Proton rarely name a version, so the few that do say nothing about the rest
        if let Some(v) = s.report.ver.as_deref().filter(|_| fam != "valve") {
            let (count, score) = versions.entry(v).or_default();
            *count += s.report.ok as usize;
            *score += sign * s.weight;
        }
    }
    let mut protons: Vec<ProtonSuggestion> = families.into_values().filter(|(p, _)| p.working >= MIN_SUPPORT && p.score > 0.0).map(|(mut p, versions)| {
        let mut ranked: Vec<(&str, f64)> = versions.into_iter().filter(|(_, (count, score))| *count >= MIN_SUPPORT && *score > 0.0).map(|(v, (_, score))| (v, score)).collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        let ranked: Vec<String> = ranked.into_iter().map(|(v, _)| v.to_string()).collect();
        p.runner = resolve_runner(&p.family, &ranked);
        p.version = ranked.into_iter().next();
        p
    }).collect();
    protons.sort_by(|a, b| b.score.total_cmp(&a.score));

    let mut seen: Vec<String> = Vec::new();
    let env = tally(&scored, |r| &r.env).into_iter().filter(|s| {
        let name = s.value.split('=').next().unwrap_or_default();
        let Some((_, needs)) = KNOWN_ENV.iter().find(|(n, _)| *n == name) else { return false };
        // The install setting separates variables with ';'
        if s.value.contains(';') || s.value.ends_with("=0") { return false; }
        let fits = match needs {
            Needs::Nothing => true,
            Needs::Vendor(v) => s.same_vendor >= MIN_SUPPORT && gpu.is_some_and(|g| g.vendor == *v),
            Needs::Hybrid => hybrid,
            Needs::Wayland => hw.wayland,
            Needs::NtSync => hw.ntsync,
        };
        // Generation-specific upscaler and frame generation features
        let fits = fits && match name { "PROTON_FSR4_UPGRADE" | "NVPRESENT_ENABLE_SMOOTH_MOTION" | "PROTON_DLSS_UPGRADE" | "PROTON_ENABLE_NGX_UPDATER" | "DXVK_NVAPI_DRS_SETTINGS" => s.same_series >= MIN_SUPPORT, _ => true };
        // One value per variable, and never both sides of the ntsync switch. The list is sorted, so the best one wins
        let key = if name.ends_with("_NTSYNC") { "NTSYNC" } else { name }.to_string();
        if !fits || seen.contains(&key) { return false; }
        seen.push(key);
        true
    }).take(MAX_ENV).collect();

    let series: Vec<&Scored> = scored.iter().filter(|s| s.series).collect();
    Recommendations {
        total: scored.len(),
        working: scored.iter().filter(|s| s.report.ok).count(),
        same_series: series.len(),
        same_series_working: series.iter().filter(|s| s.report.ok).count(),
        same_vendor: scored.iter().filter(|s| s.vendor).count(),
        protons,
        env,
        args: tally(&scored, |r| &r.args).into_iter().filter(|s| KNOWN_ARGS.contains(&s.value.as_str())).collect(),
        tools: tally(&scored, |r| &r.wrap),
    }
}

/// Pick the launcher runner for a Proton family: the best reported version it offers, else its newest one.
/// `available` is ordered newest first, as in the runner manifests.
pub fn match_runner(family: &str, versions: &[String], available: &[String]) -> Option<String> {
    let suffix = match family { "ge" => "proton-ge", "cachyos" => "proton-cachyos", "em" => "proton-em", "dw" => "proton-dw", "valve" => "proton-vanilla", _ => return None };
    let of_family: Vec<&String> = available.iter().filter(|v| v.ends_with(suffix)).collect();
    versions.iter().find_map(|v| {
        let wanted = format!("{v}-{suffix}");
        of_family.iter().find(|a| ***a == wanted)
    }).or_else(|| of_family.first()).map(|v| v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_793_600_000;

    fn hw(gpus: &[&str]) -> Hardware {
        Hardware { gpus: gpus.iter().map(|n| Gpu { name: n.to_string(), vendor: gpu_vendor(n).into(), series: gpu_series(n, None), driver: String::new() }).collect(), wayland: true, ntsync: true, ..Default::default() }
    }

    fn report(ok: bool, gpu: &str, fam: &str, ver: &str, env: &[&str]) -> Report {
        Report { t: NOW - 86400, ok, gpu: gpu.into(), fam: Some(fam.into()), ver: Some(ver.into()), env: env.iter().map(|s| s.to_string()).collect(), ..Default::default() }
    }

    fn names(list: &[Suggestion]) -> Vec<&str> { list.iter().map(|s| s.value.as_str()).collect() }

    fn index() -> ReportIndex { serde_json::from_str(include_str!("../../resources/protondb/reports.json")).unwrap() }

    #[test]
    fn detects_gpu_series() {
        for (name, arch, series) in [
            ("NVIDIA GeForce RTX 4070 Ti SUPER", None, Some("RTX 40")), ("NVIDIA GeForce RTX 3050 6GB Laptop GPU", None, Some("RTX 30")),
            ("NVIDIA GeForce GTX 1650", None, Some("GTX 16")), ("NVIDIA GeForce GTX 1060 6GB", None, Some("GTX 10")), ("NVIDIA Quadro M1200", None, None),
            ("AMD Radeon RX 9070 XT (RADV GFX1201)", None, Some("RDNA 4")), ("AMD Radeon RX 7600", None, Some("RDNA 3")), ("AMD Radeon 780M (RADV PHOENIX)", None, Some("RDNA 3")),
            ("AMD Radeon", Some("gfx1201"), Some("RDNA 4")), ("AMD Radeon RX 580 2048SP", None, Some("Polaris")), ("AMD Custom GPU 0405 (RADV VANGOGH)", None, Some("Steam Deck")),
            ("Intel Mesa Intel Arc B580", None, Some("Arc Battlemage")), ("Intel(R) Iris(R) Xe Graphics (ADL GT2)", None, Some("Integrated")),
        ] { assert_eq!(gpu_series(name, arch).as_deref(), series, "{name}"); }
    }

    #[test]
    fn prefers_what_works_on_similar_hardware() {
        let reports = vec![
            report(true, "NVIDIA GeForce RTX 4070", "ge", "10.34", &[]), report(true, "NVIDIA GeForce RTX 4060", "ge", "10.34", &[]),
            report(true, "AMD Radeon RX 7600", "cachyos", "11.0", &[]), report(true, "AMD Radeon RX 7600", "cachyos", "11.0", &[]), report(true, "AMD Radeon RX 7800 XT", "cachyos", "11.0", &[]),
        ];
        assert_eq!(recommend(&reports, &hw(&["NVIDIA GeForce RTX 4080"]), NOW, |_, _| None).protons[0].family, "ge");
        assert_eq!(recommend(&reports, &hw(&["AMD Radeon RX 7900 XT"]), NOW, |_, _| None).protons[0].family, "cachyos");
    }

    #[test]
    fn failing_builds_are_not_recommended() {
        let reports = vec![report(true, "AMD Radeon RX 7600", "ge", "10.1", &[]), report(true, "AMD Radeon RX 7600", "ge", "10.1", &[]), report(false, "AMD Radeon RX 7600", "ge", "10.1", &[]), report(false, "AMD Radeon RX 7600", "ge", "10.1", &[])];
        assert!(recommend(&reports, &hw(&["AMD Radeon RX 7600"]), NOW, |_, _| None).protons.is_empty());
    }

    #[test]
    fn env_is_filtered_by_hardware_and_allowlist() {
        let env = ["PROTON_DLSS_UPGRADE=1", "PROTON_ENABLE_WAYLAND=1", "PROTON_USE_NTSYNC=1", "__NV_PRIME_RENDER_OFFLOAD=1", "STEAMDECK=1", "LD_PRELOAD=evil.so"];
        let reports = vec![report(true, "NVIDIA GeForce RTX 3060", "ge", "10.1", &env); 3];
        let on = |h: &Hardware| names(&recommend(&reports, h, NOW, |_, _| None).env).into_iter().map(str::to_string).collect::<Vec<_>>();
        assert_eq!(on(&hw(&["NVIDIA GeForce RTX 3080"])).len(), 3);
        assert!(on(&hw(&["NVIDIA GeForce RTX 3080", "Intel UHD"])).contains(&"__NV_PRIME_RENDER_OFFLOAD=1".to_string()));
        let mut amd = hw(&["AMD Radeon RX 7600"]);
        assert_eq!(on(&amd).len(), 2);
        amd.wayland = false; amd.ntsync = false;
        assert!(on(&amd).is_empty());
    }

    #[test]
    fn single_reports_and_opposite_switches_are_dropped() {
        let mut reports = vec![report(true, "AMD Radeon RX 7600", "ge", "10.1", &["PROTON_USE_NTSYNC=1"]); 3];
        reports.extend(vec![report(true, "AMD Radeon RX 7600", "ge", "10.1", &["PROTON_NO_NTSYNC=1"]); 2]);
        reports.push(report(true, "AMD Radeon RX 7600", "ge", "10.1", &["PROTON_NO_ESYNC=1"]));
        assert_eq!(names(&recommend(&reports, &hw(&["AMD Radeon RX 7600"]), NOW, |_, _| None).env), ["PROTON_USE_NTSYNC=1"]);
    }

    #[test]
    fn recommends_backed_options_but_not_workarounds() {
        let env = ["PROTON_USE_NTSYNC=1", "PROTON_NO_ESYNC=1", "PROTON_ENABLE_WAYLAND=1"];
        let recommended = |count: usize, user_gpu: &str| {
            let rec = recommend(&vec![report(true, "NVIDIA GeForce RTX 5060", "dw", "11.0", &env); count], &hw(&[user_gpu]), NOW, |_, _| None);
            rec.env.into_iter().filter(|s| s.recommended).map(|s| s.value).collect::<Vec<_>>()
        };
        assert_eq!(recommended(4, "NVIDIA GeForce RTX 5050"), ["PROTON_USE_NTSYNC=1"]);
        assert!(recommended(3, "NVIDIA GeForce RTX 5050").is_empty());
        assert!(recommended(4, "AMD Radeon RX 7600").is_empty());
    }

    #[test]
    fn matches_launcher_runners() {
        let available: Vec<String> = ["11.19-proton-ge", "10.34-proton-ge", "11.0-20260703-proton-cachyos", "11.0-20-proton-dw"].iter().map(|s| s.to_string()).collect();
        assert_eq!(match_runner("ge", &["10.99".into(), "10.34".into()], &available).as_deref(), Some("10.34-proton-ge"));
        assert_eq!(match_runner("ge", &[], &available).as_deref(), Some("11.19-proton-ge"));
        assert_eq!(match_runner("dw", &["11.0".into()], &available).as_deref(), Some("11.0-20-proton-dw"));
        assert_eq!(match_runner("em", &[], &available), None);
    }

    #[test]
    fn bundled_index_gives_recommendations() {
        let index = index();
        let appids: HashMap<String, String> = serde_json::from_str(include_str!("../../resources/protondb/appids.json")).unwrap();
        for (biz, appid) in &appids {
            assert!(is_valid_appid(appid));
            assert!(!index.games.get(appid).unwrap_or(&Vec::new()).is_empty(), "no reports for {biz}");
        }
        for gpu in ["NVIDIA GeForce RTX 4070", "AMD Radeon RX 7800 XT", "Intel Arc B580", "Unknown"] {
            let rec = recommend(&index.games["3513350"], &hw(&[gpu]), index.generated_from, |_, _| None);
            println!("{gpu}: protons={:?} env={:?} args={:?} tools={:?} series={}/{}", rec.protons.iter().map(|p| (&p.family, &p.version, p.working, p.failing)).collect::<Vec<_>>(), names(&rec.env), names(&rec.args), names(&rec.tools), rec.same_series_working, rec.same_series);
            assert!(!rec.protons.is_empty());
            assert!(rec.env.len() <= MAX_ENV);
            assert!(!rec.env.iter().any(|s| s.value.contains("STEAMDECK")));
        }
    }

    /// Serves one canned HTTP response on localhost
    fn serve(status: &'static str, body: &'static str) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let _ = socket.read(&mut [0; 2048]);
            write!(socket, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        });
        url
    }

    #[test]
    fn parses_summary_responses() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let get = |status, body| { let url = serve(status, body); rt.block_on(fetch_rating(&reqwest::Client::builder().no_proxy().build().unwrap(), &url, "1", NOW)) };
        let ok = get("200 OK", r#"{"bestReportedTier":"platinum","confidence":"strong","score":0.77,"tier":"gold","total":2833,"trendingTier":"platinum"}"#).unwrap();
        assert_eq!((ok.tier.as_deref(), ok.trending_tier.as_deref(), ok.total), (Some("gold"), Some("platinum"), 2833));
        assert_eq!(get("200 OK", r#"{"tier":"pending","total":2}"#).unwrap().tier, None);
        assert_eq!(get("404 Not Found", "").unwrap().tier, None);
        assert!(get("500 Internal Server Error", "").is_err());
        assert!(get("200 OK", "<html>").is_err());
    }
}
