// Games TwintailLauncher already had when this launcher was forked. Any other game counts as new, so the
// next ones added to the manifests get the badge without a change here.
const TWINTAIL_GAMES = new Set([
    "hk4e_global",
    "hkrpg_global",
    "nap_global",
    "bh3_global",
    "hyg_global",
    "wuwa_global",
    "pgr_global",
    "aethergazer_global",
    "arknights_global",
    "endfield_global",
    "sdsgc_global",
    "stellasora_global",
]);

const STORAGE_KEY = "seen_new_games";

function readSeen(): string[] {
    try {
        const seen = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "[]");
        return Array.isArray(seen) ? seen : [];
    } catch {
        return [];
    }
}

/** Which of these games were not in TwintailLauncher and the user has not opened yet */
export function getNewGames(bizs: string[]): Set<string> {
    const seen = new Set(readSeen());
    return new Set(bizs.filter(biz => !TWINTAIL_GAMES.has(biz) && !seen.has(biz)));
}

/** Call when the user opens a game, so its badge never shows again */
export function markGameSeen(biz?: string) {
    if (!biz || !getNewGames([biz]).has(biz)) return;
    try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify([...readSeen(), biz]));
    } catch (e) {
        console.error("Could not save the opened game: " + e);
    }
}
