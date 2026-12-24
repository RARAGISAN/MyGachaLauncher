import { useEffect, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Check, ExternalLink, Lightbulb } from "lucide-react";
import { PAGES } from "./PAGES";
import PageHeader from "../common/PageHeader";
import ProtonBadge from "../common/ProtonBadge";
import { translate } from "../../utils/i18n";
import { addArg, addEnv, hasArg, hasEnv, removeArg, removeEnv } from "../../utils/launchOptions";
import type { GameRatings, ProtonTips, Suggestion } from "../../types/protondb";
import type { GridGame } from "./GamesPage";

export interface TipsInstall {
    id: string;
    manifest_id: string;
    name: string;
    runner_version: string;
    env_vars: string;
    launch_args: string;
    use_gamemode: boolean;
    use_mangohud: boolean;
    use_gamescope: boolean;
}

interface ProtonTipsPageProps {
    setCurrentPage: (page: PAGES) => void;
    /** Page the back button leads to */
    returnPage: PAGES;
    biz: string;
    onSelectBiz: (biz: string) => void;
    games: GridGame[];
    installs: TipsInstall[];
    ratings: GameRatings;
    appLang?: string;
    /** Reload installs and runners after a tip was applied */
    onInstallChanged: (installId: string) => void;
}

// WebKitGTK draws native selects in the light system theme unless appearance is reset
const SELECT_CLASS = "appearance-none px-3 py-2 rounded-lg bg-zinc-900 [&>option]:bg-zinc-900 [&>option]:text-white border border-white/10 text-sm text-white outline-none focus:border-purple-500/50";

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section>
            <h2 className="text-lg font-semibold text-white mb-3">{title}</h2>
            {children}
        </section>
    );
}

function ApplyButton({ active, disabled, onClick }: { active: boolean; disabled: boolean; onClick: () => void }) {
    return (
        <button
            onClick={onClick}
            disabled={disabled}
            className={`px-3 py-1.5 rounded-lg border text-xs font-medium whitespace-nowrap transition-colors disabled:opacity-40 disabled:cursor-not-allowed ${active ? "border-white/10 text-white/70 hover:text-white hover:bg-white/5" : "bg-purple-500/20 hover:bg-purple-500/30 border-purple-500/30 text-purple-200"}`}
        >
            {translate(active ? "proton_tips.remove" : "proton_tips.apply")}
        </button>
    );
}

export default function ProtonTipsPage({ setCurrentPage, returnPage, biz, onSelectBiz, games, installs, ratings, appLang, onInstallChanged }: ProtonTipsPageProps) {
    const [tips, setTips] = useState<ProtonTips | null>(null);
    const [failed, setFailed] = useState(false);
    const [saving, setSaving] = useState(false);
    const [saveFailed, setSaveFailed] = useState(false);
    const [installId, setInstallId] = useState("");

    const game = games.find(g => g.biz === biz);
    const gameInstalls = installs.filter(i => i.manifest_id === game?.manifest_id);
    const install = gameInstalls.find(i => i.id === installId) ?? gameInstalls[0];

    useEffect(() => {
        let cancelled = false;
        setTips(null);
        setFailed(false);
        setSaveFailed(false);
        invoke<ProtonTips | null>("get_protondb_recommendations", { biz })
            .then(r => { if (!cancelled) { setTips(r); setFailed(r === null); } })
            .catch(e => { console.error("Error while loading Proton recommendations: " + e); if (!cancelled) setFailed(true); });
        return () => { cancelled = true; };
    }, [biz]);

    const save = async (command: string, payload: Record<string, unknown>) => {
        if (!install) return;
        setSaving(true);
        setSaveFailed(false);
        try {
            const ok = await invoke<boolean | null>(command, { id: install.id, ...payload });
            if (!ok) setSaveFailed(true);
        } catch (e) {
            console.error(`Error while running ${command}: ${e}`);
            setSaveFailed(true);
        } finally {
            setSaving(false);
            onInstallChanged(install.id);
        }
    };

    const rec = tips?.recommendations;
    const gpu = tips?.hardware.gpus[0];
    const appid = tips?.appid;

    const renderOption = (s: Suggestion, description: string, active: boolean, toggle: () => void, label = s.value) => (
        <div key={s.value} className="flex items-center gap-4 px-4 py-3 rounded-lg bg-zinc-900/80 border border-white/5">
            <div className="min-w-0 flex-1">
                <code className="block text-sm text-purple-200 break-all select-text">{label}</code>
                <p className="text-sm text-white/70 mt-1">{description}</p>
                <p className="text-xs text-white/50 mt-1">
                    {translate("proton_tips.used_by", { count: String(s.reports) })}
                    {s.same_series > 0 && `, ${translate("proton_tips.used_by_series", { count: String(s.same_series) })}`}
                </p>
            </div>
            {install && <ApplyButton active={active} disabled={saving} onClick={toggle} />}
        </div>
    );

    const toolNames: Record<string, string> = { gamemode: "GameMode", mangohud: "MangoHud", gamescope: "Gamescope" };

    return (
        <div className="flex-1 flex flex-col h-full overflow-hidden animate-fadeIn">
            <PageHeader icon={Lightbulb} title={translate("proton_tips.title")} subtitle={game?.display_name} onBack={() => setCurrentPage(returnPage)}>
                <ProtonBadge rating={ratings[biz]} />
                {appid && (
                    <button
                        onClick={() => invoke("open_uri", { uri: `https://www.protondb.com/app/${appid}` })}
                        className="flex items-center gap-1.5 px-3 py-2 rounded-lg text-sm text-white/70 hover:text-white hover:bg-white/5 transition-colors"
                    >
                        <ExternalLink className="w-4 h-4" />
                        {translate("proton_tips.open_protondb")}
                    </button>
                )}
                <select aria-label={translate("proton_tips.select_game")} value={biz} onChange={e => onSelectBiz(e.target.value)} className={SELECT_CLASS}>
                    {games.map(g => <option key={g.biz} value={g.biz}>{g.display_name}</option>)}
                </select>
            </PageHeader>

            <div key={biz} className="flex-1 overflow-y-auto p-8 scrollbar-thin scrollbar-thumb-zinc-700 scrollbar-track-transparent">
                {failed && <p className="text-white/70">{translate("proton_tips.error")}</p>}
                {!failed && !tips && <p className="text-white/70">{translate("proton_tips.loading")}</p>}
                {tips && rec && (
                    <div className="flex flex-col gap-8 max-w-4xl">
                        <Section title={translate("proton_tips.hardware_title")}>
                            <dl className="grid grid-cols-2 gap-x-8 gap-y-3 p-4 rounded-lg bg-zinc-900/80 border border-white/5 text-sm">
                                {[
                                    ["gpu", tips.hardware.gpus.map(g => g.name).join(" + ")],
                                    ["cpu", tips.hardware.cpu],
                                    ["ram", tips.hardware.ram_gb ? `${tips.hardware.ram_gb} GB` : ""],
                                    ["system", [tips.hardware.distro, tips.hardware.kernel, tips.hardware.wayland ? "Wayland" : "X11"].filter(Boolean).join(", ")],
                                ].map(([key, value]) => (
                                    <div key={key} className="min-w-0">
                                        <dt className="text-white/50">{translate(`proton_tips.hardware_${key}`)}</dt>
                                        <dd className="text-white break-words">{value || translate("proton_tips.hardware_unknown")}</dd>
                                    </div>
                                ))}
                            </dl>
                            <p className="text-xs text-white/50 mt-2">{translate("proton_tips.hardware_private")}</p>
                        </Section>

                        {rec.total === 0 ? (
                            <Section title={translate("proton_tips.no_reports_title")}>
                                <p className="text-sm text-white/70">{translate(appid ? "proton_tips.no_reports_yet" : "proton_tips.no_reports_not_on_steam")}</p>
                            </Section>
                        ) : (
                            <>
                                <p className="text-white/80">
                                    {translate("proton_tips.summary", { working: String(rec.working), total: String(rec.total) })}{" "}
                                    {rec.same_series > 0
                                        ? translate("proton_tips.summary_series", { series: gpu?.series ?? "", working: String(rec.same_series_working), total: String(rec.same_series) })
                                        : translate(gpu ? "proton_tips.summary_no_series" : "proton_tips.summary_no_gpu")}
                                </p>

                                {!install && <p className="text-sm text-amber-200">{translate("proton_tips.install_first")}</p>}
                                {gameInstalls.length > 1 && (
                                    <label className="flex items-center gap-3 text-sm text-white/70">
                                        {translate("proton_tips.apply_to")}
                                        <select value={install?.id} onChange={e => setInstallId(e.target.value)} className={SELECT_CLASS}>
                                            {gameInstalls.map(i => <option key={i.id} value={i.id}>{i.name}</option>)}
                                        </select>
                                    </label>
                                )}
                                {saveFailed && <p role="alert" className="text-sm text-red-300">{translate("proton_tips.apply_failed")}</p>}

                                <Section title={translate("proton_tips.proton_title")}>
                                    {tips.required_runner && <p className="text-sm text-amber-200 mb-3">{translate("proton_tips.proton_required", { runner: tips.required_runner })}</p>}
                                    {rec.protons.length === 0 && <p className="text-sm text-white/70">{translate("proton_tips.proton_none")}</p>}
                                    <div className="flex flex-col gap-2">
                                        {rec.protons.slice(0, 5).map((p, index) => (
                                            <div key={p.family} className="flex items-center gap-4 px-4 py-3 rounded-lg bg-zinc-900/80 border border-white/5">
                                                <div className="min-w-0 flex-1">
                                                    <p className="text-sm font-medium text-white">
                                                        {translate(`proton_tips.family_${p.family}`)} {p.version ?? ""}
                                                        {index === 0 && <span className="ml-2 px-2 py-0.5 rounded-md bg-purple-500/20 text-purple-200 text-xs">{translate("proton_tips.proton_best")}</span>}
                                                    </p>
                                                    <p className="text-xs text-white/50 mt-1">
                                                        {translate("proton_tips.proton_reports", { working: String(p.working), failing: String(p.failing) })}
                                                        {p.same_series > 0 && `, ${translate("proton_tips.proton_reports_series", { count: String(p.same_series) })}`}
                                                    </p>
                                                </div>
                                                {p.runner && install?.runner_version === p.runner ? (
                                                    <span className="flex items-center gap-1.5 text-xs text-emerald-400"><Check className="w-3.5 h-3.5" />{translate("proton_tips.proton_in_use")}</span>
                                                ) : p.runner && install ? (
                                                    <button
                                                        disabled={saving}
                                                        onClick={() => save("update_install_runner_version", { version: p.runner })}
                                                        className="px-3 py-1.5 rounded-lg bg-purple-500/20 hover:bg-purple-500/30 border border-purple-500/30 text-purple-200 text-xs font-medium transition-colors disabled:opacity-40"
                                                    >
                                                        {translate("proton_tips.proton_use", { runner: p.runner })}
                                                    </button>
                                                ) : p.runner ? (
                                                    <span className="text-xs text-white/50">{p.runner}</span>
                                                ) : !tips.required_runner ? (
                                                    <span className="text-xs text-white/50">{translate("proton_tips.proton_not_available")}</span>
                                                ) : null}
                                            </div>
                                        ))}
                                    </div>
                                </Section>

                                <Section title={translate("proton_tips.commands_title")}>
                                    {rec.env.length + rec.args.length + rec.tools.length === 0 ? (
                                        <p className="text-sm text-white/70">{translate("proton_tips.commands_none")}</p>
                                    ) : (
                                        <>
                                            <p className="text-sm text-white/70 mb-3">{translate("proton_tips.commands_hint")}</p>
                                            <div className="flex flex-col gap-2">
                                                {rec.env.map(s => {
                                                    const active = !!install && hasEnv(install.env_vars, s.value);
                                                    return renderOption(s, translate(`proton_tips.desc_${s.value.split("=")[0]}`), active, () => save("update_install_env_vars", { envVars: (active ? removeEnv : addEnv)(install!.env_vars, s.value) }));
                                                })}
                                                {rec.args.map(s => {
                                                    const active = !!install && hasArg(install.launch_args, s.value);
                                                    return renderOption(s, translate(`proton_tips.desc_${s.value}`), active, () => save("update_install_launch_args", { args: (active ? removeArg : addArg)(install!.launch_args, s.value) }));
                                                })}
                                                {rec.tools.map(s => {
                                                    const active = !!install?.[`use_${s.value}` as "use_gamemode" | "use_mangohud" | "use_gamescope"];
                                                    return renderOption(s, translate(`proton_tips.tool_${s.value}`), active, () => save(`update_install_use_${s.value}`, { enabled: !active }), toolNames[s.value]);
                                                })}
                                            </div>
                                        </>
                                    )}
                                </Section>
                            </>
                        )}
                        {rec.total > 0 && (
                            <p className="text-xs text-white/50">
                                {translate("proton_tips.attribution", { date: new Date(tips.data_from * 1000).toLocaleDateString((appLang || "en_US").replace(/_/g, "-")) })}
                            </p>
                        )}
                    </div>
                )}
            </div>
        </div>
    );
}
