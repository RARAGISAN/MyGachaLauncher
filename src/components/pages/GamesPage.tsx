import { useMemo, useState } from "react";
import { LayoutGrid, Lightbulb, Search } from "lucide-react";
import { PAGES } from "./PAGES";
import PageHeader from "../common/PageHeader";
import GameCover from "../common/GameCover";
import ProtonBadge from "../common/ProtonBadge";
import { translate } from "../../utils/i18n";
import { isLinux } from "../../utils/imagePreloader";
import { getNewGames } from "../../utils/newGames";
import type { GameRatings } from "../../types/protondb";

export interface GridGame {
    biz: string;
    display_name: string;
    manifest_id: string;
    manifest_enabled: boolean;
    latest_version: string;
    assets: { game_icon: string; game_background: string; game_cover?: string | null };
}

interface GamesPageProps {
    setCurrentPage: (page: PAGES) => void;
    games: GridGame[];
    installs: { manifest_id: string }[];
    ratings: GameRatings;
    onlyInstalled: boolean;
    setOnlyInstalled: (value: boolean) => void;
    onSelectGame: (biz: string) => void;
    onOpenTips: (biz: string) => void;
}

export default function GamesPage({ setCurrentPage, games, installs, ratings, onlyInstalled, setOnlyInstalled, onSelectGame, onOpenTips }: GamesPageProps) {
    const [query, setQuery] = useState("");

    const installed = useMemo(() => new Set(installs.map(i => i.manifest_id)), [installs]);
    const newGames = useMemo(() => getNewGames(games.map(g => g.biz)), [games]);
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
                    <div className="grid gap-5 grid-cols-[repeat(auto-fill,minmax(190px,1fr))]">
                        {visible.map(game => {
                            const isInstalled = installed.has(game.manifest_id);
                            return (
                                <div key={game.biz} className="min-w-0">
                                    <button
                                        onClick={() => onSelectGame(game.biz)}
                                        aria-label={game.display_name}
                                        className="relative block w-full aspect-[2/3] rounded-lg overflow-hidden bg-zinc-800 ring-1 ring-white/10 shadow-lg shadow-black/40 outline-none transition duration-200 hover:scale-[1.03] hover:ring-2 hover:ring-purple-500 focus-visible:ring-2 focus-visible:ring-purple-500"
                                    >
                                        <GameCover biz={game.biz} name={game.display_name} cover={game.assets.game_cover} background={game.assets.game_background} icon={game.assets.game_icon} />
                                        {isLinux && <span className="absolute top-2 left-2 drop-shadow-md"><ProtonBadge rating={ratings[game.biz]} /></span>}
                                        {newGames.has(game.biz) && (
                                            <span className="absolute top-2 right-2 px-2 py-0.5 rounded-md bg-yellow-400 text-zinc-900 text-xs font-bold uppercase shadow-md shadow-black/40 animate-new-badge">
                                                {translate("games_page.new_badge")}
                                            </span>
                                        )}
                                    </button>
                                    <div className="flex items-center gap-2 mt-2">
                                        <div className="min-w-0 flex-1">
                                            <p className="text-sm font-semibold text-white truncate" title={game.display_name}>{game.display_name}</p>
                                            <p className={`text-xs ${isInstalled ? "text-emerald-400" : "text-white/50"}`}>
                                                {translate(isInstalled ? "games_page.installed_label" : "games_page.not_installed_label")}
                                            </p>
                                        </div>
                                        {isLinux && (
                                            <button
                                                onClick={() => onOpenTips(game.biz)}
                                                title={translate("games_page.tips_button")}
                                                aria-label={`${translate("games_page.tips_button")}: ${game.display_name}`}
                                                className="p-2 rounded-lg text-purple-300 hover:text-white hover:bg-purple-500/20 transition-colors flex-shrink-0"
                                            >
                                                <Lightbulb className="w-4 h-4" />
                                            </button>
                                        )}
                                    </div>
                                </div>
                            );
                        })}
                    </div>
                )}
            </div>
        </div>
    );
}
