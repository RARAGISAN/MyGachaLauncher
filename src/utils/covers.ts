const STEAM_ASSETS = "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps";

// Steam library capsules (600x900). Recent apps have a content hash in the path, so the address
// can't be derived from the app id. If one goes away the grid falls back to a crop of the background.
const STEAM_COVERS: Record<string, string> = {
    wuwa_global: "3513350/7e9a8e28de4ee160563b127ad5aa794a81b5d408/library_capsule_2x.jpg",
    nap_global: "4162040/bae92fe95e33651e06bf6fdaa877bcf44ac11918/library_capsule_2x.jpg",
    endfield_global: "4732690/82aaec80559546dd309e7a9c93ba1a659c71ad91/library_capsule_2x.jpg",
    bh3_global: "1671200/library_600x900_2x.jpg",
    pgr_global: "4125930/b5f8f31812e8f9a98503daa23d7b5191543e397a/library_capsule_2x.jpg",
    stellasora_global: "4813850/c0f1708923553b8897dd2f932607a86d3840cac0/library_capsule_2x.jpg",
    nte_global: "4508340/f468614e4e48af3f13437c874d4102631df8d4d0/library_capsule_2x.jpg",
};

/** Vertical 2:3 cover of a game: the one its manifest names, else the Steam one, else none */
export function getCover(biz: string, manifestCover?: string | null): string | undefined {
    if (manifestCover) return manifestCover;
    return STEAM_COVERS[biz] && `${STEAM_ASSETS}/${STEAM_COVERS[biz]}`;
}
