// Installs store environment variables as "A=1;B=2" and launch arguments as "-a -b"

const envName = (entry: string) => entry.split("=")[0].trim();
const splitEnv = (raw: string) => raw.split(";").map(e => e.trim()).filter(Boolean);
const splitArgs = (raw: string) => raw.split(/\s+/).filter(Boolean);

export const hasEnv = (raw: string, entry: string) => splitEnv(raw).includes(entry);

/** Adds the variable, replacing any other value it had */
export const addEnv = (raw: string, entry: string) => [...splitEnv(raw).filter(e => envName(e) !== envName(entry)), entry].join(";");

export const removeEnv = (raw: string, entry: string) => splitEnv(raw).filter(e => e !== entry).join(";");

export const hasArg = (raw: string, arg: string) => splitArgs(raw).includes(arg);

export const addArg = (raw: string, arg: string) => hasArg(raw, arg) ? raw : `${raw.trim()} ${arg}`.trim();

export const removeArg = (raw: string, arg: string) => splitArgs(raw).filter(a => a !== arg).join(" ");
