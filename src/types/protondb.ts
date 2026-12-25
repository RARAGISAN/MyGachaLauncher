export type RatingStatus = "rated" | "unrated" | "not_on_steam" | "unavailable";

export interface GameRating {
    status: RatingStatus;
    appid: string | null;
    /** True when ProtonDB could not be reached and this is the last known rating */
    stale: boolean;
    rating: { tier: string | null; trending_tier: string | null; confidence: string | null; total: number; fetched_at: number } | null;
}

export type GameRatings = Record<string, GameRating>;

export interface Suggestion {
    value: string;
    reports: number;
    same_series: number;
    same_vendor: number;
    /** Part of the launch command generated for this computer */
    recommended: boolean;
}

export interface ProtonSuggestion {
    family: string;
    version: string | null;
    runner: string | null;
    working: number;
    failing: number;
    same_series: number;
}

export interface ProtonTips {
    appid: string | null;
    hardware: {
        gpus: { name: string; vendor: string; series: string | null; driver: string }[];
        cpu: string;
        ram_gb: number;
        kernel: string;
        distro: string;
        wayland: boolean;
        ntsync: boolean;
    };
    recommendations: {
        total: number;
        working: number;
        same_series: number;
        same_series_working: number;
        same_vendor: number;
        protons: ProtonSuggestion[];
        env: Suggestion[];
        args: Suggestion[];
        tools: Suggestion[];
    };
    required_runner: string | null;
    data_from: number;
}
