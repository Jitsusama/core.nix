/**
 * The places a machine hides from fenced commands of its own, beside
 * those the package's list names for every machine
 * (`data/fence-hidden.json`), as its config tells them:
 *
 *     "sections": { "workplace": { "hidden": [
 *       { "home": "PATH/FROM/HOME/", "route": "ONE LINE" }
 *     ] } }
 *
 * A published list can name only what every machine may hold. What one
 * place of work keeps under a person's home, a tool's logins or work it
 * saved aside, is named by the machine that holds it, and this reader
 * takes the rows as the fence takes its own list's: `home` is a path
 * from the home folder, a folder's ending in `/`, emptied whole. A row's
 * `route` is what a refused read of that place is told beside the
 * refusal, where the place holds no key and has a way back of its own.
 *
 * It is settled as the section's other keys are (`workplace.ts`): on
 * its own, a key spelt another way refused rather than passed over, and
 * a section written beside `sections` told apart from none. One
 * written beside `sections` that names rows is refused here even
 * where the section in place names some: a name told twice is told
 * once, where rows nothing reads would hide nothing and say nothing.
 * The section's own name spelt another way is refused as well, here
 * alone: an unknown section is passed over, so a list under
 * `Workplace` would hide nothing and say nothing. So is the config's
 * own `sections` spelt another way beside it, `Sections` or `section`,
 * which would leave every section under it unread the same way. It
 * differs in what an unread key costs. A machine name that can't be read leaves
 * a sentence without a name; a hide that can't be read would leave a
 * fence hiding less than its machine asked, with nothing to show for
 * it. So whoever lays a fence refuses to, and says why in the fixed
 * words here (`../fence/fence-hidden.ts`).
 *
 * The shape is refused where a machine's config is built by Nix too
 * (core's `modules/pi/harness-settings.nix`), as far as Nix can judge
 * it and over the whole of what the machine declares, so a row out of
 * shape, a name spelt another way or a section beside `sections`
 * fails that build and reaches no machine by it. A config laid any
 * other way, or changed by hand since, is judged here first.
 */

import type { ConfigLoadResult } from "../config/loader.ts";
import { isRecord } from "../record.ts";
import {
	type KeyRead,
	type KeyUnread,
	meant,
	OWN_CONFIG,
	placesOf,
	settledKey,
	WORKPLACE_SECTION,
	whyUnread,
} from "./workplace.ts";

/** One place a machine hides of its own. */
export interface HiddenPlace {
	/** The place, as a path from the home folder; a folder ends in `/`. */
	readonly home: string;
	/** What a refused read of it is told, where it has a way back. */
	readonly route?: string;
}

/** How many places a machine names at most. */
const MOST_HIDDEN = 16;

/** How long a place's path may be. */
const MOST_HOME = 1024;

/** How long a route may be: it is put whole into a refusal a model reads. */
const MOST_ROUTE = 400;

/**
 * Text with nothing unseen in it: no control or format character, none
 * unassigned, and no line's or paragraph's end, so a row is one line
 * wherever it is written.
 */
const SEEN = /^[^\p{C}\p{Zl}\p{Zp}]+$/u;

/** The shape in words, as every sentence about it says. */
const HIDDEN_RULE = `a list of at most ${MOST_HIDDEN} rows, no two naming one place, each holding home, a path from the home folder with no part empty, "." or "..", not opening with "/", "~" or "$", a folder's ending in "/", and, where it has one, route, one line of at most ${MOST_ROUTE} characters`;

/** Whether `value` is one line with no space at either end, at most `most` long. */
function isLine(value: unknown, most: number): value is string {
	return (
		typeof value === "string" &&
		value.length <= most &&
		value.trim() === value &&
		SEEN.test(value)
	);
}

/** A row's path without the stroke that says it is a folder. */
function unstroked(home: string): string {
	return home.endsWith("/") ? home.slice(0, -1) : home;
}

/** Whether `value` is a path from the home folder, in the list's form. */
function isHome(value: unknown): value is string {
	return (
		isLine(value, MOST_HOME) &&
		!/^[/~$]/u.test(value) &&
		unstroked(value)
			.split("/")
			.every((part) => part !== "" && part !== "." && part !== "..")
	);
}

/** One row as it is written, or nothing where it isn't in the shape read. */
function placeIn(row: unknown): HiddenPlace | undefined {
	if (!isRecord(row)) return undefined;
	const slipped = Object.keys(row).some(
		(key) => meant("home", key) || meant("route", key),
	);
	const { home, route } = row;
	if (slipped || !isHome(home)) return undefined;
	if (route === undefined) return { home };
	return isLine(route, MOST_ROUTE) ? { home, route } : undefined;
}

/**
 * `hidden` as `section` tells it, untold where it names none. The
 * option core's secret asks take the same places by is the likeliest
 * slip, and is refused with the spellings `meant` knows: a list written
 * under it would otherwise hide nothing here and say nothing.
 */
function hiddenIn(
	section: Record<string, unknown>,
): KeyRead<readonly HiddenPlace[]> {
	const slipped = (key: string) =>
		meant("hidden", key) || key === "alsoHidden" || meant("alsoHidden", key);
	if (Object.keys(section).some(slipped)) return { ok: false };
	const { hidden } = section;
	if (hidden === undefined) return { ok: true, value: undefined };
	if (!Array.isArray(hidden) || hidden.length > MOST_HIDDEN) {
		return { ok: false };
	}
	const places = hidden.map(placeIn);
	const named = new Set(places.map((place) => place && unstroked(place.home)));
	return places.every((place) => place !== undefined) &&
		named.size === places.length
		? { ok: true, value: places }
		: { ok: false };
}

/**
 * How a config's hidden places went unread: as any of the section's
 * keys does, or because a section's own name is this one's spelt
 * another way, in `sections` or beside it, or the config's `sections`
 * itself is. An unknown section is passed over, and so is an unknown
 * key at the config's root, so a list under `Workplace`, or under
 * `Sections`, would otherwise hide nothing and say nothing, as one
 * under `Hidden` would.
 */
export type HiddenUnread = KeyUnread | "spelling" | "sections";

/** The config's key that holds its sections. */
const SECTIONS = "sections";

/** Whether a key at a config's root is `sections` spelt another way, or as one. */
function meantSections(key: string): boolean {
	return meant(SECTIONS, key) || key === "section" || meant("section", key);
}

/**
 * The places a config settles: those it names, none where it names
 * none, or how the key went unread where it tried to name some.
 */
export type SettledHidden =
	| { readonly places: readonly HiddenPlace[]; readonly unread?: undefined }
	| { readonly unread: HiddenUnread };

/** The places `loaded` settles, as the section's other keys are settled. */
export function settledHidden(loaded: ConfigLoadResult): SettledHidden {
	if (!loaded.ok) return { unread: "config" };
	if ((loaded.strays ?? []).some(meantSections)) return { unread: "sections" };
	const named = [
		...Object.keys(loaded.config.sections),
		...(loaded.strays ?? []),
	];
	if (named.some((name) => meant(WORKPLACE_SECTION, name))) {
		return { unread: "spelling" };
	}
	const places = placesOf(loaded);
	const key = settledKey(places, hiddenIn);
	if (key.unread !== undefined) return { unread: key.unread };
	if (key.value !== undefined && namesRows(places.stray)) {
		return { unread: "second" };
	}
	return { places: key.value ?? [] };
}

/**
 * Whether a section written beside `sections` names rows, in shape or
 * not, or isn't an object to be seen not to.
 */
function namesRows(stray: { readonly value: unknown } | undefined): boolean {
	if (stray === undefined) return false;
	if (!isRecord(stray.value)) return true;
	const beside = hiddenIn(stray.value);
	return !beside.ok || beside.value !== undefined;
}

/**
 * Why the config left its hidden places unread, in fixed words a model
 * may read: what failed and what would mend it, with nothing of the
 * config's own text. `config` is what the file is called, where it
 * isn't the machine's own.
 */
export function whyUnhidden(
	how: HiddenUnread,
	config: string = OWN_CONFIG,
): string {
	if (how === "sections") {
		return `"${SECTIONS}" is written in ${config} in another case, with its letters parted or as one section, where nothing reads what it holds`;
	}
	if (how === "spelling") {
		return `a section of ${config} is named ${WORKPLACE_SECTION} in another case or with its letters parted, where nothing reads it`;
	}
	return how === "shape"
		? `the ${WORKPLACE_SECTION} section of ${config} isn't in the shape read, where hidden, spelt so, is ${HIDDEN_RULE}`
		: whyUnread(how, [], config);
}
