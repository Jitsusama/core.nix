/**
 * A scratch on the machine a session runs on and the same hypha's
 * on the machine it would land on, with the passes sent ahead of
 * its carry between them as a node's road brings them
 * (lib/internal/carry/scratch-ahead-packed.ts, scratch-ahead-laid.ts
 * and scratch-ahead-placed.ts), for the tests of a scratch sent
 * ahead.
 */

import { cpSync, mkdirSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach } from "vitest";
import {
	aheadFileOf,
	aheadNamedIn,
} from "../../../../../lib/internal/carry/scratch-ahead.ts";
import { layPass } from "../../../../../lib/internal/carry/scratch-ahead-laid.ts";
import {
	type Last,
	lastPass,
	passAhead,
	passLanded,
} from "../../../../../lib/internal/carry/scratch-ahead-packed.ts";
import {
	lastNamedIn,
	placeAhead,
} from "../../../../../lib/internal/carry/scratch-ahead-placed.ts";
import { folder, removeAll } from "./machines.ts";
import { placesIn, wrote } from "./scratch-archive.ts";

export const SESSION = "01a19111-ahead";
export const QUEST = "QEST-20261218-AHEAD";

/** The machine the session runs on, and the one it would land on. */
export const LEFT = "skiff";
export const LANDS = "osprey";

/** What a part is closed at here, so a few thousand bytes make two. */
const PART = { bytes: 8192, entries: 16 };

/** A disk with room for any case's parts. */
const ROOMY = async () => ({ used: 1_000_000, free: 99_000_000 });

/** Every scratch here is worth a pass, whatever it holds. */
export const how = { limits: { part: PART, disk: ROOMY }, worth: () => true };

/** A scratch on the machine left, and the same hypha's on the landing. */
function ends(made: string[]) {
	const left = placesIn(folder(made, "left"), QUEST);
	const landing = join(folder(made, "landing"), QUEST);
	mkdirSync(landing);
	const passing = {
		scratch: left.scratch,
		quest: QUEST,
		session: SESSION,
		machine: LEFT,
		to: LANDS,
	};
	const lands = { scratch: landing, from: LEFT, session: SESSION };
	return { ...left, landing, passing, lands };
}

export type Ends = ReturnType<typeof ends>;

/** A scratch of two files past a part's bytes together, and a note. */
function filled(made: string[]): Ends {
	const at = ends(made);
	wrote(at.scratch, "labs/a.bin", "a".repeat(5000));
	wrote(at.scratch, "labs/b.bin", "b".repeat(5000));
	wrote(at.scratch, "notes.md", "read\n");
	return at;
}

/** The folder the passes are laid in at the landing. */
export const laidIn = (at: Ends) =>
	join(at.landing, "bulk", LEFT, `${SESSION}.ahead`);

/** The parts' folder of the machine left, under `scratch`. */
export const partsIn = (scratch: string) => join(scratch, "bulk", LEFT);

/** Each file under `at` by its path, with what it holds. */
export function heldUnder(at: string, path = ""): Record<string, string> {
	const held: Record<string, string> = {};
	for (const entry of readdirSync(join(at, path), { withFileTypes: true })) {
		const said = path === "" ? entry.name : `${path}/${entry.name}`;
		if (entry.isDirectory()) Object.assign(held, heldUnder(at, said));
		else held[said] = readFileSync(join(at, said), "utf8");
	}
	return held;
}

/** What a scratch holds of its session's own, the harness's names apart. */
export function ownIn(scratch: string): Record<string, string> {
	const own = Object.entries(heldUnder(scratch)).filter(
		([path]) => !/^(bulk|handover|arrivals)\//.test(path),
	);
	return Object.fromEntries(own);
}

/**
 * Brings the parts of the pass the machine left last wrote to the
 * landing, as a node's road does; the pass, as its ahead file names it.
 */
export function crossed(at: Ends) {
	const file = join(at.scratch, "handover", LEFT, aheadFileOf(SESSION));
	const said = aheadNamedIn(JSON.parse(readFileSync(file, "utf8")), SESSION);
	if (typeof said === "string") throw new Error(said);
	cpSync(partsIn(at.scratch), partsIn(at.landing), { recursive: true });
	return said;
}

/**
 * Brings the pass the machine left last wrote to the landing and
 * lays it there; what the laying answers.
 */
export function brought(at: Ends) {
	return layPass({ ...at.lands, said: crossed(at), now: Date.now() });
}

/** Asks a pass, brings it, and tells the machine left that it landed. */
export async function passed(at: Ends) {
	const wrote = await passAhead(at.passing, how);
	if (!("pass" in wrote)) throw new Error(JSON.stringify(wrote));
	const laid = brought(at);
	if ("pass" in laid && laid.whole) passLanded(at.passing, laid.pass);
	return { wrote, laid };
}

/** When the carry of every case here left, as its done file says it. */
export const LEFT_AT = "2026-12-18T06:00:00.000Z";

/** What the last pass `packed` says, as the done file of its carry. */
export function doneOf(packed: Last | undefined) {
	const scratch = packed?.said;
	return { session: SESSION, quest: QUEST, cwd: "", trees: [], scratch };
}

/** What an arrival places `packed` by: its done file's word, and its archive. */
export function placingOf(at: Ends, packed: Last | undefined) {
	const said = lastNamedIn(doneOf(packed));
	if (said === undefined || typeof said === "string") throw new Error(said);
	const [name] = packed?.placed ?? [];
	const archive = name === undefined ? undefined : join(at.into, name);
	return { ...at.lands, said, archive, now: Date.now(), carry: LEFT_AT };
}

/**
 * Packs the last pass of the scratch as its session leaves, after
 * the pass numbered `stands`: what the carry packed, or why it
 * packed none and goes whole.
 */
export async function lastOf(
	at: Ends,
	stands: number,
	limits: Parameters<typeof lastPass>[3] = how.limits,
) {
	const packed = await lastPass(at.passing, at.into, stands, limits);
	return typeof packed === "string"
		? { packed: undefined, why: packed }
		: { packed, why: undefined };
}

/**
 * Carries the scratch as its session leaves, after the pass
 * numbered `stands`, and arrives with it: what the carry packed and
 * what the arrival says.
 */
export async function carried(at: Ends, stands: number) {
	const { packed, why } = await lastOf(at, stands);
	if (packed === undefined) return { packed, why, laid: undefined };
	return { packed, why, laid: placeAhead(placingOf(at, packed)) };
}

/** A scratch whose first pass landed, changed since, and its last pass packed. */
async function leaving(made: string[]) {
	const at = filled(made);
	await passed(at);
	wrote(at.scratch, "notes.md", "read at the last\n");
	const { packed } = await lastOf(at, 1);
	return { at, packed, placing: placingOf(at, packed) };
}

/**
 * What a test file makes its scratches by, each in folders taken
 * away after the test that made them: `made` holds those folders,
 * for one more a test makes itself.
 */
export function aheadMade() {
	const made: string[] = [];
	afterEach(() => removeAll(made));
	return {
		made,
		ends: () => ends(made),
		filled: () => filled(made),
		leaving: () => leaving(made),
	};
}
