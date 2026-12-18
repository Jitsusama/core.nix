/**
 * One session takes a version first, and the rest wait on its coming
 * back.
 *
 * Every session that follows an install hears it move within seconds
 * of every other, and each reloads on its turn (turn.ts). A turn
 * lapses whether or not its holder's reload landed, so a version that
 * loads in no session was taken by each in its turn, two minutes
 * apart, and each was left as the first was. So the first session to
 * call pi's reload onto a version says so here, in a file the
 * machine's sessions share, and says again once its new runtime has
 * started or its reload has failed. A session that finds another went
 * first and has not come back waits, {@link FIRST_BACK_MS} at most
 * from when that one went; past that, or where the first said it
 * failed, it keeps the code it runs, until the first has come back or
 * its install has another version. The first itself may go again, as
 * a conversation whose host failed its reload does, and the rest go
 * once it is back, by whatever reload of its own lands. A first whose
 * reload was left before it was tried, as one its host refuses under
 * a move, takes its go back, and the next to ask goes first. A
 * reload somebody asked for is theirs to judge and reads none of
 * this. Nothing bounds the stay: a first that never comes back keeps
 * the rest on the code they run until the next version.
 */

import { createHash, randomUUID } from "node:crypto";
import {
	linkSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	realpathSync,
	renameSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { headFromFiles } from "./head.ts";

/** How long the rest wait on the first to come back, from when it went. */
export const FIRST_BACK_MS = 2 * 60_000;

/** The first session to take a version, and what became of it. */
export interface First {
	/** The version it went for, as {@link versionLaid} names it. */
	readonly version: string;
	readonly session: string;
	/** When it called pi's reload, epoch ms. */
	readonly went: number;
	/** When its new runtime had started, epoch ms. */
	readonly back?: number;
	/** That its reload failed, when and why. */
	readonly failed?: { readonly at: number; readonly why: string };
}

/**
 * Where a session stands to a version: it goes `first`; it may `go`,
 * since the first came back; it is to `wait` on the first; or it is
 * to `stay` on the code it runs, with why.
 */
export type Standing =
	| { readonly is: "first" | "go" }
	| { readonly is: "wait"; readonly first: First }
	| { readonly is: "stay"; readonly first: First; readonly why: string };

/** What a standing is read and written with; all but the folder for tests. */
export interface FirstOptions {
	/** Where the machine's sessions keep who went first. */
	readonly folder?: string;
	/** The time, epoch ms. */
	readonly now?: number;
	/** How long the rest wait on the first. */
	readonly withinMs?: number;
}

/** Where the machine's sessions keep who went first onto each version. */
export function firstsFolder(): string {
	return join(stateDir("reload-turns"), "first");
}

/**
 * What the installs at `roots` have now, in one word a version: each
 * root's commit where its files say one, else the name of the folder
 * it leads to, as an install names a version. Empty where no root is
 * known, which is no version to go first onto.
 */
export function versionLaid(roots: readonly string[]): string {
	return [...roots]
		.sort()
		.map((root) => {
			let folder = root;
			try {
				folder = realpathSync(root);
			} catch {
				// A link that leads nowhere just now is named as it stands.
			}
			return `${root}=${headFromFiles(root) ?? basename(folder)}`;
		})
		.join(" ");
}

function placeOf(version: string, folder: string): string {
	const name = createHash("sha256").update(version).digest("hex").slice(0, 16);
	return join(folder, `${name}.json`);
}

function firstAt(path: string): First | undefined {
	let read: unknown;
	try {
		read = JSON.parse(readFileSync(path, "utf8"));
	} catch {
		// No first yet, or words nobody can read, which name none.
		return undefined;
	}
	if (!isRecord(read)) return undefined;
	const { version, session, went, back, failed } = read;
	if (
		typeof version !== "string" ||
		typeof session !== "string" ||
		typeof went !== "number"
	) {
		return undefined;
	}
	const said =
		isRecord(failed) &&
		typeof failed.at === "number" &&
		typeof failed.why === "string"
			? { at: failed.at, why: failed.why }
			: undefined;
	return {
		version,
		session,
		went,
		...(typeof back === "number" ? { back } : {}),
		...(said ? { failed: said } : {}),
	};
}

/** Where `session` stands to `first`, who went before it, at `now`. */
function behind(
	first: First,
	session: string,
	now: number,
	withinMs: number,
): Standing {
	if (first.back !== undefined) return { is: "go" };
	// Its own earlier go, failed or with no word of how it went: it is
	// here to go again, so it goes first again, and the rest go once
	// it is back.
	if (first.session === session) return { is: "first" };
	if (first.failed !== undefined) {
		return { is: "stay", first, why: first.failed.why };
	}
	if (Math.abs(now - first.went) < withinMs) return { is: "wait", first };
	return {
		is: "stay",
		first,
		why: `it had not come back ${Math.round(withinMs / 60_000)} minutes after it went`,
	};
}

/**
 * Where `session` stands to `version`, read and nothing written: for
 * a follower that has yet to ask for its reload. With nobody gone
 * first it may go, and becomes the first as it calls pi's reload
 * ({@link goFirst}). No version, or a folder that can't be read,
 * holds nobody.
 */
export function standingTo(
	version: string,
	session: string,
	{
		folder = firstsFolder(),
		now = Date.now(),
		withinMs = FIRST_BACK_MS,
	}: FirstOptions = {},
): Standing {
	if (version === "") return { is: "go" };
	const first = firstAt(placeOf(version, folder));
	return first === undefined
		? { is: "go" }
		: behind(first, session, now, withinMs);
}

/**
 * Say that `session` calls pi's reload onto `version` now, as the
 * first to, where nobody has; where another went first, where it
 * stands to that one. Only one of several that ask at once goes
 * first: the file is made whole under another name and linked into
 * place. The firsts of other versions are cleared, since nothing
 * takes a version its install has left. A folder that can't be
 * written holds nobody.
 */
export function goFirst(
	version: string,
	session: string,
	options: FirstOptions = {},
): Standing {
	if (version === "") return { is: "go" };
	const {
		folder = firstsFolder(),
		now = Date.now(),
		withinMs = FIRST_BACK_MS,
	} = options;
	const place = placeOf(version, folder);
	try {
		mkdirSync(folder, { recursive: true });
		const standing = firstAt(place);
		const was =
			standing === undefined
				? undefined
				: behind(standing, session, now, withinMs);
		if (was !== undefined && was.is !== "first") return was;
		const mine = join(folder, `${randomUUID()}.going`);
		writeFileSync(mine, JSON.stringify({ version, session, went: now }));
		try {
			// Its own earlier go is written over; a place nobody holds is
			// linked, which only one of several can do.
			if (was?.is === "first") renameSync(mine, place);
			else linkSync(mine, place);
		} catch {
			// Another session went first in the same instant.
			const other = firstAt(place);
			return other === undefined
				? { is: "go" }
				: behind(other, session, now, withinMs);
		} finally {
			try {
				unlinkSync(mine);
			} catch {
				// Renamed into place, or never made.
			}
		}
		for (const name of readdirSync(folder)) {
			if (!name.endsWith(".json") || join(folder, name) === place) continue;
			try {
				unlinkSync(join(folder, name));
			} catch {
				// Cleared by another session already.
			}
		}
		return { is: "first" };
	} catch {
		return { is: "go" };
	}
}

/**
 * Write what became of the go `session` made first, where it made
 * one; `of` answers nothing for a go whose word stands.
 */
function became(
	session: string,
	folder: string,
	of: (first: First) => First | undefined,
): void {
	try {
		for (const name of readdirSync(folder)) {
			if (!name.endsWith(".json")) continue;
			const place = join(folder, name);
			const first = firstAt(place);
			if (first === undefined || first.session !== session) continue;
			const now = of(first);
			if (now === undefined) continue;
			const whole = `${place}.became`;
			writeFileSync(whole, JSON.stringify(now));
			renameSync(whole, place);
		}
	} catch {
		// Unwritten, the rest wait out the bound and then stay.
	}
}

/**
 * Say that the runtime the first's reload started has started: over
 * an earlier word that it failed too, since a later reload of its
 * own that lands shows the version loads.
 */
export function cameBack(
	session: string,
	{ folder = firstsFolder(), now = Date.now() }: FirstOptions = {},
): void {
	became(session, folder, ({ failed: _failed, ...first }) =>
		first.back === undefined ? { ...first, back: now } : undefined,
	);
}

/**
 * Take back the go `session` made first, where it has said nothing of
 * how it went: its reload was left before it was tried, which says
 * nothing of whether the version loads, so the next to ask goes first.
 */
export function wentNowhere(
	session: string,
	{ folder = firstsFolder() }: FirstOptions = {},
): void {
	try {
		for (const name of readdirSync(folder)) {
			if (!name.endsWith(".json")) continue;
			const first = firstAt(join(folder, name));
			if (first?.session !== session) continue;
			if (first.back !== undefined || first.failed !== undefined) continue;
			unlinkSync(join(folder, name));
		}
	} catch {
		// Left standing, the rest wait out the bound and then stay.
	}
}

/** Say that the first's reload failed, and why, so the rest stay at once. */
export function didNotComeBack(
	session: string,
	why: string,
	{ folder = firstsFolder(), now = Date.now() }: FirstOptions = {},
): void {
	became(session, folder, (first) =>
		first.back === undefined && first.failed === undefined
			? { ...first, failed: { at: now, why } }
			: undefined,
	);
}
