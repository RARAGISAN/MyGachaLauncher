import { useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Check, Copy, Plus, Sparkles, X } from "lucide-react";
import { translate } from "../../utils/i18n";
import { hasArg, hasEnv, removeArg, removeEnv } from "../../utils/launchOptions";
import { addCustom, applySuggestion, buildCommand, getWrapper, groupArgs, TOOLS, type LaunchOptions, type ParseError, type Tool } from "../../utils/launchCommand";
import type { ProtonTips, Suggestion } from "../../types/protondb";

type Kind = "env" | "args" | "tools";

const EMPTY: LaunchOptions = { env_vars: "", launch_args: "", use_gamemode: false, use_mangohud: false, use_gamescope: false, gamescope_args: "", launch_command: "" };

const TOOL_NAMES: Record<Tool, string> = { gamemode: "GameMode", mangohud: "MangoHud", gamescope: "Gamescope" };

/** Which command stores each setting, and the name of its value */
const SAVE_COMMANDS: { [K in keyof LaunchOptions]: [command: string, param: string] } = {
    env_vars: ["update_install_env_vars", "envVars"],
    launch_args: ["update_install_launch_args", "args"],
    use_gamemode: ["update_install_use_gamemode", "enabled"],
    use_mangohud: ["update_install_use_mangohud", "enabled"],
    use_gamescope: ["update_install_use_gamescope", "enabled"],
    gamescope_args: ["update_install_gamescope_args", "args"],
    launch_command: ["update_install_launch_cmd", "cmd"],
};
const FIELDS = Object.keys(SAVE_COMMANDS) as (keyof LaunchOptions)[];

const pickOptions = (install: LaunchOptions): LaunchOptions => Object.fromEntries(FIELDS.map(f => [f, install[f] ?? EMPTY[f]])) as unknown as LaunchOptions;

const isActive = (options: LaunchOptions, kind: Kind, value: string) =>
    kind === "env" ? hasEnv(options.env_vars, value) : kind === "args" ? hasArg(options.launch_args, value) : options[`use_${value as Tool}`];

const without = (options: LaunchOptions, kind: Kind, value: string): LaunchOptions => {
    if (kind === "env") return { ...options, env_vars: removeEnv(options.env_vars, value) };
    if (kind === "args") return { ...options, launch_args: removeArg(options.launch_args, value) };
    return { ...options, [`use_${value}`]: false };
};

interface LaunchCommandBuilderProps {
    /** Null when the game is not installed: the command can still be built and copied */
    install: (LaunchOptions & { id: string }) | null;
    recommendations: ProtonTips["recommendations"];
    onSaved: (installId: string) => void;
}

/** Mount it with the install id as key, so that edits never carry over to another install */
export default function LaunchCommandBuilder({ install, recommendations, onSaved }: LaunchCommandBuilderProps) {
    const saved = install ? pickOptions(install) : EMPTY;
    const [draft, setDraft] = useState<LaunchOptions | null>(null);
    const [input, setInput] = useState("");
    const [inputError, setInputError] = useState<ParseError | null>(null);
    const [status, setStatus] = useState<"idle" | "saving" | "saved" | "failed">("idle");
    const [copied, setCopied] = useState(false);
    const commandRef = useRef<HTMLElement>(null);

    const options = draft ?? saved;
    const changed = FIELDS.filter(f => options[f] !== saved[f]);
    const wrapper = getWrapper(options.launch_command);
    const command = buildCommand(options);

    const edit = (next: LaunchOptions) => {
        setDraft(next);
        setStatus("idle");
        setCopied(false);
    };

    const suggestions = (["env", "args", "tools"] as const).flatMap(kind => recommendations[kind].map(s => ({ kind, ...s })));
    const recommended = suggestions.filter(s => s.recommended);
    const allRecommendedActive = recommended.every(s => isActive(options, s.kind, s.value));

    // Everything in the command that is not one of the suggestions above
    const suggested = (kind: Kind, value: string) => recommendations[kind].some(s => s.value === value);
    const custom: { key: string; label: string; remove: () => void }[] = [
        ...options.env_vars.split(";").map(e => e.trim()).filter(e => e && !suggested("env", e))
            .map(e => ({ key: `env ${e}`, label: e, remove: () => edit(without(options, "env", e)) })),
        ...(wrapper ? [{ key: "wrapper", label: `${wrapper} %command%`, remove: () => edit({ ...options, launch_command: "" }) }] : []),
        ...TOOLS.filter(t => options[`use_${t}`] && !suggested("tools", t))
            .map(t => ({ key: t, label: TOOL_NAMES[t], remove: () => edit(without(options, "tools", t)) })),
        ...groupArgs(options.launch_args).map((label, index, all) => ({
            key: `arg ${index}`, label, remove: () => edit({ ...options, launch_args: all.filter((_, i) => i !== index).join(" ") }),
        })).filter(a => !suggested("args", a.label)),
    ];

    const add = () => {
        const result = addCustom(options, input);
        if (typeof result === "string") return setInputError(result);
        setInput("");
        setInputError(null);
        edit(result);
    };

    const copy = async () => {
        try {
            await navigator.clipboard.writeText(command);
            setCopied(true);
        } catch {
            // WebKitGTK can refuse the clipboard API, but still copies a selection
            if (commandRef.current) getSelection()?.selectAllChildren(commandRef.current);
            setCopied(document.execCommand("copy"));
        }
    };

    const save = async () => {
        if (!install) return;
        setStatus("saving");
        let ok = true;
        try {
            for (const field of changed) {
                const [name, param] = SAVE_COMMANDS[field];
                if (!await invoke<boolean | null>(name, { id: install.id, [param]: options[field] })) ok = false;
            }
        } catch (e) {
            console.error("Could not save the launch options: " + e);
            ok = false;
        }
        setStatus(ok ? "saved" : "failed");
        // The draft stays until the reloaded install matches it
        setDraft(options);
        onSaved(install.id);
    };

    const renderSuggestion = (s: Suggestion & { kind: Kind }) => {
        const active = isActive(options, s.kind, s.value);
        const description = s.kind === "tools" ? `tool_${s.value}` : `desc_${s.value.split("=")[0]}`;
        return (
            <label key={s.value} className={`relative flex items-start gap-4 px-4 py-3 rounded-lg bg-zinc-900/80 border cursor-pointer transition-colors ${active ? "border-purple-500/40" : "border-white/5 hover:border-white/15"}`}>
                <input
                    type="checkbox"
                    checked={active}
                    onChange={() => edit(active ? without(options, s.kind, s.value) : applySuggestion(options, s.kind, s.value))}
                    className="peer sr-only"
                />
                <span aria-hidden className={`mt-0.5 w-5 h-5 shrink-0 rounded-md border flex items-center justify-center peer-focus-visible:ring-2 peer-focus-visible:ring-purple-400 ${active ? "bg-purple-600 border-purple-500" : "border-white/25"}`}>
                    {active && <Check className="w-3.5 h-3.5 text-white" />}
                </span>
                <span className="min-w-0 flex-1">
                    <span className="flex flex-wrap items-center gap-2">
                        <code className="text-sm text-purple-200 break-all">{s.kind === "tools" ? TOOL_NAMES[s.value as Tool] : s.value}</code>
                        {s.recommended && <span className="px-2 py-0.5 rounded-md bg-purple-500/20 text-purple-200 text-xs">{translate("proton_tips.recommended")}</span>}
                    </span>
                    <span className="block text-sm text-white/70 mt-1">{translate(`proton_tips.${description}`)}</span>
                    <span className="block text-xs text-white/50 mt-1">
                        {translate("proton_tips.used_by", { count: String(s.reports) })}
                        {s.same_series > 0 && `, ${translate("proton_tips.used_by_series", { count: String(s.same_series) })}`}
                    </span>
                </span>
            </label>
        );
    };

    return (
        <div className="flex flex-col gap-5">
            <p className="text-sm text-white/70">{translate("proton_tips.commands_hint")}</p>

            {recommended.length > 0 ? (
                <button
                    onClick={() => edit(recommended.reduce((o, s) => applySuggestion(o, s.kind, s.value), options))}
                    disabled={allRecommendedActive}
                    className="self-start flex items-center gap-2 px-4 py-2 rounded-lg bg-purple-600 hover:bg-purple-500 text-white text-sm font-medium transition-colors disabled:bg-purple-500/20 disabled:text-purple-200"
                >
                    {allRecommendedActive ? <Check className="w-4 h-4" /> : <Sparkles className="w-4 h-4" />}
                    {translate(allRecommendedActive ? "proton_tips.recommendation_in_use" : "proton_tips.use_recommendation")}
                </button>
            ) : (
                <p className="text-sm text-amber-200">{translate("proton_tips.commands_none")}</p>
            )}

            {suggestions.length > 0 && <div className="flex flex-col gap-2">{suggestions.map(renderSuggestion)}</div>}

            <div>
                <h3 className="text-sm font-semibold text-white mb-2">{translate("proton_tips.custom_title")}</h3>
                {custom.length > 0 && (
                    <ul className="flex flex-col gap-2 mb-3">
                        {custom.map(c => (
                            <li key={c.key} className="flex items-center gap-3 pl-4 pr-2 py-2 rounded-lg bg-zinc-900/80 border border-purple-500/40">
                                <code className="min-w-0 flex-1 text-sm text-purple-200 break-all select-text">{c.label}</code>
                                <button aria-label={`${translate("proton_tips.remove")}: ${c.label}`} onClick={c.remove} className="p-1.5 rounded-lg text-white/60 hover:text-white hover:bg-white/10 transition-colors">
                                    <X className="w-4 h-4" />
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
                <form className="flex gap-2" onSubmit={e => { e.preventDefault(); if (input.trim()) add(); }}>
                    <input
                        value={input}
                        onChange={e => { setInput(e.target.value); setInputError(null); }}
                        aria-label={translate("proton_tips.custom_title")}
                        aria-invalid={!!inputError}
                        placeholder="DXVK_HUD=fps %command% -windowed"
                        spellCheck={false}
                        autoComplete="off"
                        className="min-w-0 flex-1 px-3 py-2 rounded-lg bg-zinc-900 border border-white/10 text-sm text-white font-mono placeholder:text-white/30 outline-none focus:border-purple-500/50"
                    />
                    <button type="submit" disabled={!input.trim()} className="flex items-center gap-1.5 px-3 py-2 rounded-lg bg-purple-500/20 hover:bg-purple-500/30 border border-purple-500/30 text-purple-200 text-sm font-medium transition-colors disabled:opacity-40">
                        <Plus className="w-4 h-4" />{translate("proton_tips.custom_add")}
                    </button>
                </form>
                <p role={inputError ? "alert" : undefined} className={`text-xs mt-2 ${inputError ? "text-red-300" : "text-white/50"}`}>
                    {translate(inputError ? `proton_tips.custom_error_${inputError}` : "proton_tips.custom_hint")}
                </p>
            </div>

            {/* Stays in view while the options above are picked */}
            <div className="sticky -bottom-4 p-4 rounded-lg bg-zinc-900 border border-white/10 shadow-lg shadow-black/50">
                <div className="flex items-center justify-between gap-3 mb-2">
                    <h3 className="text-sm font-semibold text-white">{translate("proton_tips.command_title")}</h3>
                    <button onClick={copy} className="flex items-center gap-1.5 px-2 py-1 rounded-lg text-xs text-white/70 hover:text-white hover:bg-white/5 transition-colors">
                        {copied ? <Check className="w-3.5 h-3.5" /> : <Copy className="w-3.5 h-3.5" />}
                        {translate(copied ? "proton_tips.copied" : "proton_tips.copy")}
                    </button>
                </div>
                <code ref={commandRef} data-testid="launch-command" className="block max-h-24 overflow-y-auto text-sm text-purple-200 break-words select-text">{command}</code>
                {wrapper === null && <p className="text-xs text-amber-200 mt-2">{translate("proton_tips.command_replaced")}</p>}
                {install ? (
                    <div className="flex items-center gap-3 mt-3">
                        <button onClick={save} disabled={!changed.length || status === "saving"} className="px-4 py-2 rounded-lg bg-purple-600 hover:bg-purple-500 text-white text-sm font-medium transition-colors disabled:opacity-40 disabled:hover:bg-purple-600">
                            {translate("proton_tips.save")}
                        </button>
                        {changed.length > 0 && status !== "saving" && (
                            <button onClick={() => { setDraft(null); setStatus("idle"); setCopied(false); }} className="px-3 py-2 rounded-lg text-sm text-white/70 hover:text-white hover:bg-white/5 transition-colors">
                                {translate("proton_tips.discard")}
                            </button>
                        )}
                        <span role="status" className={`text-xs ${status === "failed" ? "text-red-300" : "text-white/60"}`}>
                            {status === "failed" ? translate("proton_tips.apply_failed")
                                : status === "saved" && !changed.length ? translate("proton_tips.saved")
                                : changed.length > 0 ? translate("proton_tips.unsaved") : ""}
                        </span>
                    </div>
                ) : (
                    <p className="text-xs text-white/60 mt-2">{translate("proton_tips.install_to_save")}</p>
                )}
            </div>
        </div>
    );
}
