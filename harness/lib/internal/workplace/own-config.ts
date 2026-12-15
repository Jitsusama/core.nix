/**
 * The home folder's own package config, for the keys whose answer a
 * fenced command must never be able to change: the host the fence asks
 * a token for, and the command a host runs as the person, outside
 * every fence.
 *
 * Two rules make it a file no fenced command wrote. It is the home's
 * own, `~/.config/pi/agentic-harness.pi/config.json`, whatever config
 * home a pi or a host was started with: the fence keeps the home's
 * settings entry read-only whole on both systems, and keeps far less
 * of a config home named elsewhere. And it is read only where the
 * file, every link on the way followed, truly lies under that entry:
 * the fence keeps the entry and not where a link in it leads, so a
 * config reached out of it is one a command may have written. Such a
 * config tells nothing here, which costs its machine a token or a key
 * and never hands one out, and what reports a key says why.
 *
 * The places a machine hides are read from the same file by the
 * fence's own reader (`../fence/fence-hidden.ts`), which refuses to
 * run anything where a link strays; this one refuses nothing.
 */

import { existsSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { join, sep } from "node:path";
import {
	type ConfigLoadResult,
	loadPackageConfigSync,
} from "../config/loader.ts";
import { packageConfigPath } from "../paths.ts";

/** The home folder's entry the fence keeps read-only whole. */
const SETTINGS = ".config";

/**
 * Why a config reached out of the home's settings tells nothing, in
 * fixed words a model may read, with what mends it.
 */
export const STRAYED =
	"this machine's own package config is reached through a link out of the home folder's settings, where a fenced command could have written it (the file itself, laid under the home folder's .config, mends it)";

/** Where the home folder's own config lies, under `home`. */
export function ownConfigPath(home: string = homedir()): string {
	return packageConfigPath({}, home);
}

/**
 * Whether `file`, every link on the way followed, lies under the
 * settings entry of `home` as that truly lies; not where either can't
 * be resolved.
 */
function liesUnderSettings(file: string, home: string): boolean {
	try {
		const settings = join(realpathSync(home), SETTINGS);
		return realpathSync(file).startsWith(settings + sep);
	} catch {
		return false;
	}
}

/**
 * The home folder's own config as it loads now. One that is there but
 * reached out of the home's settings reads as a config that didn't
 * load, {@link strayed} of it true. A file that isn't there, a link
 * that leads nowhere among them, is a machine that names nothing.
 */
export function ownConfig(home: string = homedir()): ConfigLoadResult {
	const path = ownConfigPath(home);
	if (existsSync(path) && !liesUnderSettings(path, home)) {
		return { ok: false, path, how: "read", error: STRAYED };
	}
	return loadPackageConfigSync(path);
}

/** Whether `loaded` is {@link ownConfig}'s answer for a config reached out of the settings. */
export function strayed(loaded: ConfigLoadResult): boolean {
	return !loaded.ok && loaded.error === STRAYED;
}
