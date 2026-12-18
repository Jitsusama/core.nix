/**
 * What a look carries of the file it names to a machine the file is
 * not on, and what its pointing session is told of that: its words,
 * scrubbed and bounded, its size, and where the whole of it is kept
 * in a quest's record (../look-copy.ts). Read by the want a look is
 * raised as (../look-want.ts), which says these parts on the want's
 * look and these words to the session.
 */

import { resolve } from "node:path";
import { scrubSecrets } from "../../../lib/internal/secrets/secrets.ts";
import {
	LOOK_TEXT_CHARS,
	namesFile,
} from "../../../lib/internal/session/wants.ts";
import type { LookCopy } from "../../../lib/mesh/looks/copy.ts";
import type { Look } from "../../../lib/mesh/looks/looks.ts";
import { launcherPlace } from "../../../lib/mesh/looks/target.ts";
import {
	headOfText,
	type LookText,
	lookFileOf,
} from "../../../lib/mesh/looks/text.ts";
import { type Keeping, type Kept, keptCopy, LOOKS_KEPT } from "../look-copy.ts";

/**
 * How far past the bound a file is read before its text is scrubbed,
 * so a secret the bound falls inside is still whole when it is looked
 * for. Longer than any key the scrub knows; a secret longer still,
 * begun before the bound, would cross as far as the bound.
 */
const SCRUB_MARGIN_CHARS = 8_192;

/**
 * `read` as a look carries it: scrubbed, then cut, and whether the
 * scrub marked anything out of it.
 */
function scrubbedHead(read: LookText): { text: LookText; marked: boolean } {
	const scrubbed = scrubSecrets(read.text).text;
	const text = headOfText(scrubbed, LOOK_TEXT_CHARS);
	return {
		text: { text, cut: read.cut || text.length < scrubbed.length },
		marked: scrubbed !== read.text,
	};
}

/**
 * What of the file a look names goes with it to another machine: its
 * words, whole or only their start, or why none go; its size; and
 * where the whole of it is kept in a quest's record, or why it is not.
 */
export interface Carried {
	readonly text?: LookText;
	/** Set where what reads as a secret was marked out of its words. */
	readonly marked?: true;
	/** Why no words go, where none do. */
	readonly wordless?: string;
	readonly bytes?: number;
	readonly binary?: true;
	/**
	 * Where the whole file is kept, or why nowhere. Words that go whole
	 * need no copy on their want, and still have one kept: a look list
	 * read on another machine carries no words.
	 */
	readonly kept?: Kept;
}

/**
 * What goes with `look` of the file it names, or nothing where it
 * names none. A file's path names a file of this machine alone, so its
 * text goes with it: a launcher on another machine opens the words.
 * The file is read only where `mayRead` says the session may read it,
 * since this read is pi's own, outside the fence, and what it reads is
 * said to every peer; and it is kept in a quest's record only where
 * `keeping` says how.
 */
export function carriedBy(
	look: Pick<Look, "kind" | "target">,
	mayRead: (path: string) => boolean,
	keeping: Keeping | undefined,
): Carried | undefined {
	if (!namesFile(look.kind, look.target)) return undefined;
	if (!mayRead(look.target)) {
		return { wordless: "this session may not read the file" };
	}
	// Folded as the session's own tools fold it, which is the path
	// `mayRead` judged: a link and then `..` would be opened elsewhere.
	const at = resolve(look.target);
	const file = lookFileOf(at, LOOK_TEXT_CHARS + SCRUB_MARGIN_CHARS);
	if (file === undefined) {
		return { wordless: "no file is there that can be read" };
	}
	if (file.bytes === 0 && file.text === undefined) {
		return { wordless: "the file is empty", bytes: 0 };
	}
	// A size read as nothing beside words that were read says nothing.
	const bytes = file.bytes === 0 ? undefined : file.bytes;
	const sized = bytes === undefined ? {} : { bytes };
	const head = file.text === undefined ? undefined : scrubbedHead(file.text);
	const text = head?.text;
	const kept = keeping === undefined ? undefined : keptCopy(at, keeping);
	const more = { ...sized, ...(kept === undefined ? {} : { kept }) };
	if (text === undefined) {
		return { wordless: "the file is not text", binary: true, ...more };
	}
	return { text, ...(head?.marked === true ? { marked: true } : {}), ...more };
}

/** The parts of a want's look that say what `carried` holds. */
export function carriedParts(carried: Carried | undefined) {
	if (carried === undefined) return {};
	const { text, bytes, binary } = carried;
	// Words that go whole need no copy on their want to be read whole.
	const copy = text?.cut === false ? undefined : copyOf(carried);
	return {
		...(text === undefined ? {} : { text: text.text }),
		...(text?.cut === true ? { cut: true } : {}),
		...(bytes === undefined ? {} : { bytes }),
		...(binary === true ? { binary: true as const } : {}),
		...(copy === undefined ? {} : { copy }),
	};
}

/**
 * Where the whole of a look's file is, said to its session as far as
 * this machine can know it: written here, and on the person's machine
 * only once the quest's share has taken it there, which a machine
 * that holds the quest only to read never sees happen.
 */
function liesSaid(copy: LookCopy): string {
	return ` ${placeSaid(copy)}. It reaches the person's machine by that hypha's share, where this machine holds the hypha to write, and their row opens it whole only once it has.`;
}

/** Where the whole of a look's file is in a quest's record here. */
function placeSaid(copy: LookCopy): string {
	const written = copy.path.startsWith(`${LOOKS_KEPT}/`)
		? "A copy of the whole file is written to"
		: "The whole file lies in";
	return `${written} the record of ${copy.quest} here, at ${copy.path}`;
}

/**
 * What a session is told of the whole of a file whose words go whole:
 * a list of looks read on another machine carries no words, so it
 * opens the file only from that machine's copy of the quest's record.
 */
function listSaid(kept: Kept | undefined): string {
	if (kept === undefined) return "";
	return "copy" in kept
		? ` ${placeSaid(kept.copy)}: a list of looks there, which carries no words, opens it from that hypha's record once its share has taken it.`
		: ` The whole file is kept in no hypha's record, since ${kept.none}: a list of looks on another machine, which carries no words, has nothing of it to open.`;
}

/** What an address by https opens on another machine, as it is. */
const HTTPS = /^https:\/\//;

/**
 * A page of a machine's own sites, as the launcher reads one (its
 * LookCopies.js, `SITE`, letter for letter): it names no account,
 * holds no backslash and opens its path with one slash. A launcher
 * opens such a page, or a change named so, from any machine's want,
 * on the machine the row is read on and from that machine's sites.
 */
const SITE = /^http:\/\/sites\.localhost:8484\/(?!\/)[^\s\\@]*$/u;

/**
 * What a session is told of a page of a machine's own sites. Its own
 * machine's page is not what opens, and a press on the row is told to
 * it as seen whatever the browser then shows, so it is told both and
 * what to lay for a page only its machine serves.
 */
const SITE_OPENS =
	" Their launcher opens that address from the own sites of the machine their row is read on, never from this machine's: a page only this machine serves is not among them, and their press is told as seen whatever it shows. Point at such a page's file instead, which carries its words.";

/**
 * What the pointing agent reads of what a look raised as a want gives
 * the person on another machine, after where it stands: nothing more
 * for one their launcher opens as it is named, a page by https or one
 * that is a place of the launcher. The session laid a
 * look and was told it was on the person's list, whatever of it
 * could open there (11 December). A page of a machine's own sites
 * was told it opened nowhere else, which the launcher had opened
 * since that day, so a session that laid the right look laid
 * another in its place (14 December).
 */
export function carriedSaid(look: Look, carried: Carried | undefined): string {
	if (carried === undefined) {
		// A diff named by no path is named by an address, as these are.
		const web = ["pr", "page", "diff"].includes(look.kind);
		const read = look.kind === "page" || look.kind === "pr";
		if (read && SITE.test(look.target)) return SITE_OPENS;
		if (look.kind === "page" && launcherPlace(look.target)) return "";
		return web && !HTTPS.test(look.target)
			? " Its address is not https, which is all a launcher on another machine opens beside a page of its own sites and a place of its own: their row leads only to this session's window."
			: "";
	}
	const { text, kept } = carried;
	const lies = kept !== undefined && "copy" in kept ? liesSaid(kept.copy) : "";
	const unkept =
		kept !== undefined && "none" in kept
			? ` The whole file is kept in no hypha's record, since ${kept.none}.`
			: "";
	if (text !== undefined && !text.cut) {
		const words =
			carried.marked === true
				? " Its words go with it, with what reads as a secret marked out, so a launcher on another machine opens a copy of those."
				: " Its words go with it whole, so a launcher on another machine opens a copy.";
		return `${words}${listSaid(kept)}`;
	}
	if (text !== undefined) {
		const most = LOOK_TEXT_CHARS.toLocaleString("en-CA");
		const of = carried.bytes === undefined ? "" : `, of ${carried.bytes} bytes`;
		// A file shut out for what it holds is not one to lay in a quest.
		const shut = kept !== undefined && "none" in kept && kept.shut === true;
		const rest = lies
			? `${lies} Until then it opens the words that went.`
			: `${unkept} To show the rest, point at ${shut ? "" : "a file within the hypha's folder, or at "}shorter files.`;
		return ` Only its first ${most} characters go with it${of}.${rest}`;
	}
	const leads = "heir row leads only to this session's window.";
	const rest = lies ? `${lies} Until then t${leads}` : `${unkept} T${leads}`;
	return ` None of its words go with it, since ${carried.wordless}.${rest}`;
}

/** Where the whole file of what `carried` holds is kept, if anywhere. */
export function copyOf(carried: Carried | undefined): LookCopy | undefined {
	const kept = carried?.kept;
	return kept !== undefined && "copy" in kept ? kept.copy : undefined;
}
