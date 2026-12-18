/**
 * Which sessions a machine's records name for each session folder
 * under a room's trees, once every record was read: the reading the
 * machine's sweep judges a folder by (`lanes-pass.ts`). Whether the
 * records could be read whole is the caller's to say first
 * (`extensions/quest-workflow/sessions/lanes-swept.ts`).
 *
 * The sessions that began in a folder are those a record names with
 * it: a session's own record, by the folder it began or ran in, a
 * hypha's README, by the folder it lists the session with, any
 * session of either whose id ends in the eight characters the
 * folder's name ends in, since a start names a folder by the end of
 * the name it starts its session under (`lane.ts`), and whoever was
 * given the folder back. Of several records of one session the most
 * living is the one read.
 *
 * A session a record names with a folder under one of those is none
 * of that folder's. It is kept apart, with why a record still speaks
 * for it where one does, for the folder no record speaks for
 * (`lane-unrecorded.ts`).
 */

import { basename } from "node:path";
import { tailOf } from "./lane.ts";
import type { HarnessSaid } from "./lanes-listed.ts";
import type { SessionNamed } from "./lanes-pass.ts";

/** What a machine's records say of sessions and the folders they began in. */
export interface Named {
	/** The sessions that began in each folder asked of. */
	readonly beganIn: Map<string, SessionNamed[]>;
	/** Where each hypha's record is kept, by its id. */
	readonly records: Map<string, string>;
	/** The hyphae that name each session. */
	readonly hyphaeOf: Map<string, { id: string; sealed: boolean }[]>;
	/**
	 * Why a record speaks for a session that began in a folder under
	 * one asked of, by that folder: its own record never closed or
	 * parked, or a hypha not sealed that names it. Such a session is
	 * none of the folder's, and still no folder is set aside from
	 * over it.
	 */
	readonly under: Map<string, string>;
	/** Every session a record names with a folder under one asked of, by that folder. */
	readonly below: Map<string, string[]>;
}

/** A hypha's record, as much of it as names sessions. */
export interface HyphaNaming {
	readonly id: string;
	/** The folder its record is kept in. */
	readonly dir: string;
	readonly sealed: boolean;
	readonly sessions: readonly { readonly id: string; readonly cwd?: string }[];
}

/** A session's own record, as much of it as names a folder and says how it stands. */
export interface RecordNaming {
	readonly sessionId: string;
	readonly cwd?: string;
	readonly ranIn?: string;
	readonly closedAt?: string;
	readonly endReason?: string;
}

/** Every record a machine holds, read whole. */
export interface NamingRead {
	readonly hyphae: Iterable<HyphaNaming>;
	readonly records: Iterable<RecordNaming>;
	/** The sessions that asked for each folder back. */
	readonly back: ReadonlyMap<string, readonly string[]>;
}

/** How a session's own record says it stands, the least living first. */
const BY_LIFE: readonly HarnessSaid["record"][] = ["closed", "parked", "open"];

/** The sessions `read` names for `folders`. */
export function namedFrom(folders: readonly string[], read: NamingRead): Named {
	const ids = new Map<string, Set<string>>();
	const began = (folder: string | undefined, id: string) => {
		if (folder === undefined || !folders.includes(folder)) return;
		ids.set(folder, (ids.get(folder) ?? new Set()).add(id));
	};
	const named: Named = {
		beganIn: new Map(),
		records: new Map(),
		hyphaeOf: new Map(),
		under: new Map(),
		below: new Map(),
	};
	/** The sessions a record names with a folder under one asked of, and that folder. */
	const below = new Map<string, Map<string, string>>();
	const beganUnder = (cwd: string | undefined, id: string) => {
		if (cwd === undefined) return;
		for (const folder of folders) {
			if (!cwd.startsWith(`${folder}/`)) continue;
			below.set(folder, (below.get(folder) ?? new Map()).set(id, cwd));
		}
	};
	for (const { id, dir, sealed, sessions } of read.hyphae) {
		named.records.set(id, dir);
		for (const session of sessions) {
			const of = named.hyphaeOf.get(session.id) ?? [];
			of.push({ id, sealed });
			named.hyphaeOf.set(session.id, of);
			began(session.cwd, session.id);
			beganUnder(session.cwd, session.id);
		}
	}
	const own = new Map<string, HarnessSaid["record"]>();
	for (const record of read.records) {
		const closed = record.endReason === "parked" ? "parked" : "closed";
		const said = record.closedAt === undefined ? "open" : closed;
		const before = own.get(record.sessionId);
		const livelier = BY_LIFE.indexOf(before) > BY_LIFE.indexOf(said);
		own.set(record.sessionId, livelier ? before : said);
		began(record.cwd, record.sessionId);
		began(record.ranIn, record.sessionId);
		beganUnder(record.cwd, record.sessionId);
		beganUnder(record.ranIn, record.sessionId);
	}
	for (const [folder, sessions] of below) {
		named.below.set(folder, [...sessions.keys()].sort());
		for (const [id, cwd] of sessions) {
			const record = own.get(id);
			const open = (named.hyphaeOf.get(id) ?? []).find((one) => !one.sealed);
			const speaks =
				record === "open"
					? "has a record here that was never closed"
					: record === "parked"
						? "has a record here that says it is parked"
						: open === undefined
							? undefined
							: `is named by ${open.id}, a hypha that is not sealed`;
			if (speaks === undefined || named.under.has(folder)) continue;
			named.under.set(
				folder,
				`session ${id}, which began in ${cwd} under it, ${speaks}`,
			);
		}
	}
	const known = new Set([...named.hyphaeOf.keys(), ...own.keys()]);
	for (const folder of folders) {
		const tail = tailOf(basename(folder));
		for (const id of known) if (tailOf(id) === tail) began(folder, id);
		// Whoever was given it back is its session from then on.
		for (const id of read.back.get(folder) ?? []) began(folder, id);
	}
	for (const [folder, of] of ids) {
		named.beganIn.set(
			folder,
			[...of].sort().map((id) => {
				const record = own.get(id);
				const hyphae = named.hyphaeOf.get(id) ?? [];
				return {
					id,
					harness: { hyphae, ...(record === undefined ? {} : { record }) },
				};
			}),
		);
	}
	return named;
}
