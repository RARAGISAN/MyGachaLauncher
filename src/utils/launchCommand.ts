import { addArg, addEnv } from "./launchOptions";

/** The launch settings of an install that make up its launch command */
export interface LaunchOptions {
    env_vars: string;
    launch_args: string;
    use_gamemode: boolean;
    use_mangohud: boolean;
    use_gamescope: boolean;
    gamescope_args: string;
    launch_command: string;
}

export const TOOLS = ["gamemode", "mangohud", "gamescope"] as const;
export type Tool = typeof TOOLS[number];

export type ParseError = "syntax" | "semicolon" | "wrapper";

const COMMAND = "%command%";
const ENV_ENTRY = /^([A-Za-z_][A-Za-z0-9_]*)=(.*)$/s;

/** Splits like a shell does, but keeps the quotes. Returns null when it holds shell syntax other than quoting. */
function tokenize(line: string): string[] | null {
    const tokens: string[] = [];
    let token = "";
    let quote = "";
    for (const c of line) {
        // Commands run through a shell, so a pasted line must not be able to start anything else
        if (c === "`" || (c === "$" && quote !== "'")) return null;
        if (quote) {
            if (c === quote) quote = "";
            token += c;
        } else if (c === "'" || c === '"') {
            quote = c;
            token += c;
        } else if (/\s/.test(c)) {
            if (token) tokens.push(token);
            token = "";
        } else if (";|&<>()".includes(c)) {
            return null;
        } else {
            token += c;
        }
    }
    if (quote) return null;
    if (token) tokens.push(token);
    return tokens;
}

const unquote = (text: string) => text.replace(/'([^']*)'|"([^"]*)"/g, (_, single, double) => single ?? double);

const shellQuote = (value: string) => /^[\w@%+=:,./-]*$/.test(value) ? value : `'${value.replace(/'/g, `'\\''`)}'`;

/** Groups arguments with the values that follow them, so "-w 1920 -f" is two options */
export function groupArgs(raw: string): string[] {
    const groups: string[] = [];
    for (const token of raw.match(/(?:'[^']*'|"[^"]*"|\S)+/g) ?? []) {
        if (groups.length && !/^['"]?[-+/]/.test(token)) groups[groups.length - 1] += ` ${token}`;
        else groups.push(token);
    }
    return groups;
}

/** The wrapper in front of %command%, or null when the launch command replaces the default one altogether */
export function getWrapper(launchCommand: string): string | null {
    const command = launchCommand.trim();
    if (!command) return "";
    return command.endsWith(COMMAND) ? command.slice(0, -COMMAND.length).trim() : null;
}

/**
 * Adds what the user typed or pasted: variables, game arguments, or a whole Steam launch line with %command%.
 * Known tools turn on their own launcher setting, any other wrapper goes to the launch command.
 */
export function addCustom(options: LaunchOptions, input: string): LaunchOptions | ParseError {
    const tokens = tokenize(input);
    if (!tokens?.length) return "syntax";

    const next = { ...options };
    const split = tokens.indexOf(COMMAND);
    const before = split === -1 ? tokens : tokens.slice(0, split);
    let args = split === -1 ? [] : tokens.slice(split + 1);
    if (args.includes(COMMAND)) return "syntax";

    let index = before[0] === "env" ? 1 : 0;
    for (; index < before.length; index++) {
        const match = unquote(before[index]).match(ENV_ENTRY);
        if (!match) break;
        // Installs store variables separated by ";" and drop double quotes when the game starts
        if (/[;"]/.test(match[2])) return "semicolon";
        next.env_vars = addEnv(next.env_vars, `${match[1]}=${match[2]}`);
    }

    const rest = before.slice(index);
    if (split === -1) {
        if (rest.length && !/^['"]?[-+/]/.test(rest[0])) return "wrapper";
        args = rest;
    } else {
        const wrapper: string[] = [];
        for (let i = 0; i < rest.length; i++) {
            if (rest[i] === "gamemoderun") next.use_gamemode = true;
            else if (rest[i] === "mangohud") next.use_mangohud = true;
            else if (rest[i] === "gamescope") {
                const end = rest.indexOf("--", i);
                if (end === -1) return "syntax";
                next.use_gamescope = true;
                next.gamescope_args = rest.slice(i + 1, end).join(" ");
                i = end;
            } else wrapper.push(rest[i]);
        }
        if (wrapper.length) {
            if (getWrapper(options.launch_command) === null) return "wrapper";
            next.launch_command = `${wrapper.join(" ")} ${COMMAND}`;
        }
    }
    for (const arg of groupArgs(args.join(" "))) {
        if (!groupArgs(next.launch_args).includes(arg)) next.launch_args = `${next.launch_args.trim()} ${arg}`.trim();
    }
    return next;
}

export function applySuggestion(options: LaunchOptions, kind: "env" | "args" | "tools", value: string): LaunchOptions {
    if (kind === "env") return { ...options, env_vars: addEnv(options.env_vars, value) };
    if (kind === "args") return { ...options, launch_args: addArg(options.launch_args, value) };
    return { ...options, [`use_${value}`]: true };
}

/** One line in the format of Steam's launch options, in the order the launcher runs it */
export function buildCommand(options: LaunchOptions): string {
    const env = options.env_vars.split(";").map(e => e.trim()).filter(Boolean).map(entry => {
        const [name, ...value] = entry.split("=");
        return `${name}=${shellQuote(value.join("=").replace(/"/g, ""))}`;
    });
    return [
        ...env,
        getWrapper(options.launch_command) ?? "",
        options.use_gamescope ? `gamescope ${options.gamescope_args.trim()} --`.replace(/ +/g, " ") : "",
        options.use_gamemode ? "gamemoderun" : "",
        options.use_mangohud ? "mangohud" : "",
        COMMAND,
        options.launch_args.trim(),
    ].filter(Boolean).join(" ");
}
