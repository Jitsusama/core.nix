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
 * of a config home named elsewhere. And it is read only where no link
 * on the way to it strays, by the one rule the fence's reader of the
 * same file holds to (`config-links.ts`): the fence keeps the entry
 * and not where a link in it leads, so a config reached out of it, or
 * back into it by a second link, is one a command may have written,
 * a link that leads nowhere is a place a command may lay one, and one
 * that climbs back out of a folder it names, or can't be followed,
 * leads where nothing here can tell. Such
 * a config tells nothing here, which costs its machine a token or a
 * key and never hands one out, and what reports a key says why.
 *
 * The places a machine hides are read from the same file by the
 * fence's own reader (`../fence/fence-hidden.ts`), which refuses to
 * run anything where a link strays; this one refuses nothing.
 */

import { homedir } from "node:os";
import {
	type ConfigLoadResult,
	loadPackageConfigSync,
} from "../config/loader.ts";
import { packageConfigPath } from "../paths.ts";
import { LINKS_ON_DISK, type LinkReader, strayedLink } from "./config-links.ts";

/**
 * Why a config reached through a link that strays tells nothing, in
 * fixed words a model may read, with what mends it.
 */
export const STRAYED =
	"this machine's own package config is reached through a link that leads out of the home folder's settings, back into them by a second link, up out of a folder it names or nowhere, or that can't be followed, where a fenced command could have written it (the file itself, laid plain in plain folders under the home folder's .config, mends it)";

/** Where the home folder's own config lies, under `home`. */
export function ownConfigPath(home: string = homedir()): string {
	return packageConfigPath({}, home);
}

/**
 * Whether a reading found a config that said anything: one that named
 * a section, or one that opened and couldn't be read as a config. A
 * file that isn't there, and one that names nothing, said nothing.
 */
function saidAnything(loaded: ConfigLoadResult): boolean {
	return loaded.ok
		? Object.keys(loaded.config.sections).length > 0
		: loaded.how !== "read";
}

/**
 * The home folder's own config as it loads now. One reached through a
 * link that strays reads as a config that didn't load, {@link strayed}
 * of it true, and is never opened. The links are judged again once the
 * file is read, a config that said anything counted as standing though
 * it is gone since: a link moved, or a config laid, while it was read
 * is one the first look didn't judge. A file that isn't there, with no
 * link left where it goes, is a machine that names nothing. `links`
 * tells the links on the way, unless the disk itself, and `load`
 * reads the file, unless the loader itself.
 */
export function ownConfig(
	home: string = homedir(),
	links: LinkReader = LINKS_ON_DISK,
	load: (path: string) => ConfigLoadResult = loadPackageConfigSync,
): ConfigLoadResult {
	const path = ownConfigPath(home);
	const untrusted: ConfigLoadResult = {
		ok: false,
		path,
		how: "read",
		error: STRAYED,
	};
	if (strayedLink(path, home, links) !== undefined) return untrusted;
	const loaded = load(path);
	const after = strayedLink(path, home, links, saidAnything(loaded));
	return after === undefined ? loaded : untrusted;
}

/** Whether `loaded` is {@link ownConfig}'s answer for a config reached out of the settings. */
export function strayed(loaded: ConfigLoadResult): boolean {
	return !loaded.ok && loaded.error === STRAYED;
}
