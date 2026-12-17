/**
 * Where a line the person typed may be carried, as the package's
 * config says it:
 *
 *     "sections": { "line-needs": { "realms": ["NAME"], "judge": "PROVIDER/MODEL-ID" } }
 *
 * A need carries the person's words to other machines of the session's
 * realm, so which realms' lines travel is the machine's to say and is
 * never guessed here: a line typed in a realm the list leaves out goes
 * nowhere. With no list, a line is carried only from a room, a worker
 * machine lent to one realm, where a session's lines already stand on
 * that realm's machine; on a machine a person sits at, which may be in
 * two realms, nothing is carried until its config names them.
 *
 * A listed realm is not enough on a machine a person sits at: every
 * session started there with no realm asked lands in the machine's
 * first realm, a session of the person's own among them. So there a
 * line is carried only where its session is shown to be of its realm
 * as well (`shown.ts`), by a starter's word in its own presence. A
 * room is lent to one realm and holds no session of another, so
 * there the list alone settles it, as before.
 *
 * `judge` names the model that reads every line first; left out, it is
 * the cheapest model of the session's provider. `off` set true stops
 * the judging and the carrying both.
 */

import {
	type ConfigLoadResult,
	getSection,
	loadPackageConfig,
	type SectionParse,
} from "../../lib/internal/config/loader.ts";
import { isRealmName } from "../../lib/internal/machine/realm.ts";
import { isRecord } from "../../lib/internal/record.ts";
import type { Shown } from "./shown.ts";

/** The section of the package's config the settings are in. */
export const LINE_NEEDS_SECTION = "line-needs";

/** What the section holds. */
export interface LineNeedsSettings {
	/** The realms whose lines are carried; unset, a room's own alone. */
	readonly realms?: readonly string[];
	/** The model that reads every line first, as a provider and an id. */
	readonly judge?: { readonly provider: string; readonly model: string };
	/** Whether lines are neither judged nor carried. */
	readonly off: boolean;
}

/** Read the section, absent or not. */
export const parseLineNeedsSettings: SectionParse<LineNeedsSettings> = (
	value,
) => {
	if (value === undefined) return { ok: true, value: { off: false } };
	const refused = (error: string) => ({
		ok: false as const,
		error: `${LINE_NEEDS_SECTION}${error}`,
	});
	if (!isRecord(value)) return refused(" must be an object");
	const { realms, judge, off } = value;
	if (off !== undefined && typeof off !== "boolean") {
		return refused(".off must be true or false");
	}
	if (
		realms !== undefined &&
		!(
			Array.isArray(realms) &&
			realms.every(
				(realm): realm is string =>
					typeof realm === "string" && isRealmName(realm),
			)
		)
	) {
		return refused(".realms must be a list of realm names");
	}
	const slash = typeof judge === "string" ? judge.indexOf("/") : -1;
	if (
		judge !== undefined &&
		(typeof judge !== "string" || slash <= 0 || slash === judge.length - 1)
	) {
		return refused(
			".judge must be a provider and a model id with a slash between",
		);
	}
	return {
		ok: true,
		value: {
			off: off === true,
			...(realms !== undefined && { realms }),
			...(typeof judge === "string" && {
				judge: {
					provider: judge.slice(0, slash),
					model: judge.slice(slash + 1),
				},
			}),
		},
	};
};

/** The settings a machine's config gives, or why they can't be read. */
export type SettledLineNeeds =
	| { readonly settings: LineNeedsSettings }
	| { readonly unread: string };

/**
 * The settings the package's config names. A config that can't be
 * read, a section that is misshapen, and a section written beside
 * `sections` rather than in it, which the loader drops, settle
 * nothing: a guess at which realms carry would be a guess at where the
 * person's words go, and a dropped `off` would read as on.
 */
export async function settledLineNeeds(
	load: () => Promise<ConfigLoadResult> = loadPackageConfig,
): Promise<SettledLineNeeds> {
	const loaded = await load();
	if (!loaded.ok) return { unread: loaded.error };
	if (loaded.strays?.includes(LINE_NEEDS_SECTION)) {
		return {
			unread: `${LINE_NEEDS_SECTION} is written beside sections, not in it`,
		};
	}
	const section = getSection(
		loaded.config,
		LINE_NEEDS_SECTION,
		parseLineNeedsSettings,
	);
	return section.warning === undefined
		? { settings: section.value }
		: { unread: section.warning };
}

/** Whether a session's lines may be carried, or why not. */
export type Carries =
	| { readonly carried: true }
	| {
			readonly carried: false;
			readonly why: string;
			/**
			 * Whether the line is counted as one that went unjudged: not
			 * where the machine said on purpose that it stays.
			 */
			readonly counted: boolean;
	  };

/** Why nothing is carried where what shows a session was never read. */
const UNSHOWN = "nothing was read that shows this session to be of its realm";

/**
 * Whether lines typed to a session in the realm named `realm`, on a
 * room or not, may be carried under `settled`. `shown` is whether the
 * session is shown to be of that realm, asked only off a room in a
 * realm the config lists; left out, nothing shows it.
 */
export function carriesIn(
	settled: SettledLineNeeds,
	realm: string | undefined,
	onRoom: boolean,
	shown?: Shown,
): Carries {
	if ("unread" in settled) {
		return {
			carried: false,
			why: `the config can't be read: ${settled.unread}`,
			counted: true,
		};
	}
	const { settings } = settled;
	if (settings.off) {
		return { carried: false, why: "switched off", counted: false };
	}
	if (realm === undefined) {
		return {
			carried: false,
			why: "the session names no realm",
			counted: true,
		};
	}
	if (settings.realms !== undefined) {
		if (!settings.realms.includes(realm)) {
			return {
				carried: false,
				why: `the realm ${realm} carries no lines`,
				counted: false,
			};
		}
		// Counted: the machine said this realm's lines travel, so one
		// that stays for want of a sign of whose its session is may be
		// the realm's own work unshown, which only its reason tells.
		if (onRoom || shown?.shown === true) return { carried: true };
		return { carried: false, why: shown?.why ?? UNSHOWN, counted: true };
	}
	return onRoom
		? { carried: true }
		: {
				carried: false,
				why: `this machine's config names no realm whose lines are carried (${LINE_NEEDS_SECTION}.realms)`,
				counted: true,
			};
}
