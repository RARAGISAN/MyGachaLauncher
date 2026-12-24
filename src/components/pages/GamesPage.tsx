import { useMemo, useState, type SyntheticEvent } from "react";
import { LayoutGrid, Lightbulb, Search } from "lucide-react";
import { PAGES } from "./PAGES";
import PageHeader from "../common/PageHeader";
import ProtonBadge from "../common/ProtonBadge";
import { translate } from "../../utils/i18n";
import { isLinux } from "../../utils/imagePreloader";
import type { GameRatings } from "../../types/protondb";

export interface GridGame {
    biz: string;
    display_name: string;
    manifest_id: string;
    manifest_enabled: boolean;
    latest_version: string;
    assets: { game_icon: string; game_background: string };
}

interface GamesPageProps {
    setCurrentPage: (page: PAGES) => void;
    games: GridGame[];
    installs: { manifest_id: string }[];
    ratings: GameRatings;
    onSelectGame: (biz: string) => void;
    onOpenTips: (biz: string) => void;
}

// Offline, show the plain card instead of a broken image icon
const hideBroken = (e: SyntheticEvent<HTMLImageElement>) => { e.currentTarget.style.visibility = "hidden"; };

export default function GamesPage({ setCurrentPage, games, installs, ratings, onSelectGame, onOpenTips }: GamesPageProps) {
    const [query, setQuery] = useState("");
    const [onlyInstalled, setOnlyInstalled] = useState(false);

    const installed = useMemo(() => new Set(installs.map(i => i.manifest_id)), [installs]);
    // Installed games stay listed even when their manifest is disabled
    const listed = games.filter(g => g.manifest_enabled || installed.has(g.manifest_id));
    const visible = listed.filter(g => (!onlyInstalled || installed.has(g.manifest_id)) && g.display_name.toLowerCase().includes(query.trim().toLowerCase()));

    return (
        <div className="flex-1 flex flex-col h-full overflow-hidden animate-fadeIn">
            <PageHeader
                icon={LayoutGrid}
                title={translate("games_page.title")}
                subtitle={translate("games_page.count", { installed: String(listed.filter(g => installed.has(g.manifest_id)).length), total: String(listed.length) })}
                onBack={() => setCurrentPage(PAGES.NONE)}
            >
                <div className="flex p-1 rounded-lg bg-zinc-900/60 border border-white/10">
                    {[false, true].map(value => (
                        <button
                            key={String(value)}
                            onClick={() => setOnlyInstalled(value)}
                            aria-pressed={onlyInstalled === value}
                            className={`px-3 py-1 rounded-md text-sm transition-colors ${onlyInstalled === value ? "bg-purple-500/25 text-white" : "text-white/60 hover:text-white"}`}
                        >
                            {translate(value ? "games_page.filter_installed" : "games_page.filter_all")}
                        </button>
                    ))}
                </div>
                <label className="flex items-center gap-2 px-3 py-2 rounded-lg bg-zinc-900/60 border border-white/10 focus-within:border-purple-500/50">
                    <Search className="w-4 h-4 text-white/50" />
                    <input
                        value={query}
                        onChange={e => setQuery(e.target.value)}
                        placeholder={translate("games_page.search_placeholder")}
                        className="w-44 bg-transparent text-sm text-white placeholder:text-white/40 outline-none"
                    />
                </label>
            </PageHeader>

            <div className="flex-1 overflow-y-auto p-8 scrollbar-thin scrollbar-thumb-zinc-700 scrollbar-track-transparent">
                {visible.length === 0 ? (
                    <p className="text-center text-white/60 mt-16">{translate("games_page.no_results")}</p>
                ) : (
                    <div className="grid gap-5 grid-cols-[repeat(auto-fill,minmax(250px,1fr))]">
                        {visible.map(game => {
                            const isInstalled = installed.has(game.manifest_id);
                            return (
                                <div key={game.biz} className="flex flex-col rounded-xl overflow-hidden bg-zinc-900/90 border border-white/10 hover:border-purple-500/50 focus-within:border-purple-500/50 transition-colors">
                                    <button onClick={() => onSelectGame(game.biz)} className="text-left outline-none group" aria-label={game.display_name}>
                                        <div className="relative aspect-video bg-zinc-800 overflow-hidden">
                                            <img src={game.assets.game_background} alt="" loading="lazy" decoding="async" onError={hideBroken} className={`w-full h-full object-cover transition-opacity ${isInstalled ? "" : "opacity-60 group-hover:opacity-100"}`} />
                                        </div>
                                        <div className="flex items-center gap-3 p-3">
                                            <img src={game.assets.game_icon} alt="" loading="lazy" decoding="async" onError={hideBroken} className="w-10 h-10 rounded-lg flex-shrink-0" />
                                            <div className="min-w-0">
                                                <p className="text-sm font-semibold text-white truncate" title={game.display_name}>{game.display_name}</p>
                                                <p className={`text-xs ${isInstalled ? "text-emerald-400" : "text-white/50"}`}>
                                                    {translate(isInstalled ? "games_page.installed_label" : "games_page.not_installed_label")}
                                                </p>
                                            </div>
                                        </div>
                                    </button>
                                    {isLinux && (
                                        <div className="flex items-center justify-between gap-2 px-3 pb-3 mt-auto">
                                            <ProtonBadge rating={ratings[game.biz]} />
                                            <button
                                                onClick={() => onOpenTips(game.biz)}
                                                className="flex items-center gap-1.5 px-2 py-1 rounded-md text-xs text-purple-300 hover:text-white hover:bg-purple-500/20 transition-colors whitespace-nowrap"
                                            >
                                                <Lightbulb className="w-3.5 h-3.5" />
                                                {translate("games_page.tips_button")}
                                            </button>
                                        </div>
                                    )}
                                </div>
                            );
                        })}
                    </div>
                )}
            </div>
        </div>
    );
}
