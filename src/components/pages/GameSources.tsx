import {useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import {translate} from "../../utils/i18n";
import {ModernToggle, SettingsCard, SettingsSection} from "../common/SettingsComponents.tsx";

interface GameSourcesProps {
    repos: any[];
    fetchRepositories: () => any;
    autoUpdate: boolean;
    onAutoUpdateChange: (enabled: boolean) => void;
}

export default function GameSources({ repos, fetchRepositories, autoUpdate, onAutoUpdateChange }: GameSourcesProps) {
    const [url, setUrl] = useState("");
    const [isAdding, setIsAdding] = useState(false);
    const [result, setResult] = useState<{ success: boolean; message: string } | null>(null);

    const addRepository = async () => {
        if (isAdding) return;
        setIsAdding(true);
        setResult(null);
        try {
            const added = await invoke<{ github_id: string; games: string[] }>("add_repository", { url });
            setUrl("");
            setResult({ success: true, message: translate("repo_manager.added", { repository: added.github_id, games: added.games.join(", ") }) });
            await fetchRepositories();
        } catch (e: any) {
            console.error("Failed to add repository:", e);
            setResult({ success: false, message: translate(`repo_manager.errors.${e?.code ?? "clone_failed"}`, { detail: e?.detail ?? String(e) }) });
        } finally {
            setIsAdding(false);
        }
    };

    // Runners have their own page
    const sources = repos.filter((r: any) => !r.github_id.endsWith("/runner-manifests"));

    return (
        <>
            <SettingsSection title={translate("repo_manager.add_repo_title")}>
                <SettingsCard>
                    <form className="flex flex-col gap-3" onSubmit={(e) => { e.preventDefault(); addRepository(); }}>
                        <div className="flex flex-col gap-1">
                            <label htmlFor="repository-url" className="text-base font-medium text-white">{translate("repo_manager.url_label")}</label>
                            <span className="text-sm text-zinc-400">{translate("repo_manager.url_description")}</span>
                        </div>
                        <div className="flex gap-2">
                            <input
                                id="repository-url"
                                value={url}
                                disabled={isAdding}
                                placeholder="https://github.com/owner/repository"
                                onChange={(e) => { setUrl(e.target.value); setResult(null); }}
                                className="flex-1 bg-black/40 border border-white/10 rounded-lg px-4 py-2.5 text-white placeholder-zinc-600 focus:outline-none focus:border-purple-500/50 focus:ring-1 focus:ring-purple-500/30 transition-all font-mono text-sm leading-[1.5] [-webkit-line-box-contain:glyphs] disabled:opacity-60"
                            />
                            <button
                                type="submit"
                                disabled={isAdding || url.trim() === ""}
                                className="px-5 bg-purple-600 hover:bg-purple-500 text-white font-medium rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
                            >
                                {translate(isAdding ? "repo_manager.adding" : "repo_manager.add_button")}
                            </button>
                        </div>
                        {result && (
                            <p role={result.success ? "status" : "alert"} className={`text-sm break-words ${result.success ? "text-emerald-400" : "text-red-400"}`}>{result.message}</p>
                        )}
                    </form>
                </SettingsCard>
            </SettingsSection>
            <SettingsSection title={translate("sidebar.repositories")}>
                {sources.map((repo: any) => (
                    <SettingsCard key={repo.id}>
                        <div className="flex flex-col gap-1">
                            <span className="text-base font-medium text-white">{repo.github_id}</span>
                            <span className="text-sm text-zinc-400">{(repo.manifests ?? []).map((m: any) => m.display_name).join(", ")}</span>
                        </div>
                    </SettingsCard>
                ))}
                <ModernToggle
                    label={translate("repo_manager.auto_update.label")}
                    description={translate("repo_manager.auto_update.description")}
                    checked={autoUpdate}
                    onChange={onAutoUpdateChange}
                />
            </SettingsSection>
        </>
    );
}
