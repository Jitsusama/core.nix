/**
 * A scratch whose one session was carried away, in the tests of what
 * the machine it left lets go of it: the machine, the scratch and its
 * carry's done file, and what the landing's node hands of it.
 */

import { createHash } from "node:crypto";
import * as disk from "node:fs";
import { join } from "node:path";
import {
	doneFileOf,
	type Handover,
	readHandover,
} from "../../../../../lib/internal/carry/handover.ts";
import { folder } from "./machines.ts";
import { archiveOf, type RawEntry } from "./scratch-archive.ts";
import { carriedAway, SESSION } from "./settling.ts";

/** The hypha whose scratch is left, unless a test names another. */
export const A = "QEST-20261116-A";

/** The name the session's archive of its scratch has. */
export const ARCHIVE = `${SESSION}.scratch.tar`;

/** A machine: a home, a root of scratches and the record its settles keep. */
export function machine(made: string[]) {
	return {
		home: folder(made, "home"),
		root: folder(made, "scratches"),
		state: join(folder(made, "state"), "carry-settle"),
	};
}
export type Machine = ReturnType<typeof machine>;

/**
 * The scratch of `hypha` on the machine kestrel, its one session
 * carried away: a note of 5 bytes and a run's log of 4 that went, a
 * folder of build output of 1 and a temporary folder that stayed,
 * with what `more` writes in it before it is packed.
 */
export async function left(
	at: Machine,
	hypha = A,
	more: (scratch: string) => void = () => {},
) {
	const scratch = join(at.root, hypha);
	for (const [path, holds] of [
		["notes.md", "kept\n"],
		["runs/one/log.txt", "ran\n"],
		["node_modules/x/i.js", "x"],
		["tmp/build/out.o", "built"],
	] as const) {
		disk.mkdirSync(join(scratch, path, ".."), { recursive: true });
		disk.writeFileSync(join(scratch, path), holds);
	}
	more(scratch);
	const from = join(scratch, "handover", "kestrel");
	await carriedAway({ home: at.home, from }, hypha, [], scratch);
	return { scratch, from };
}

/** The done file of `session`'s carry in `from`, as it is read. */
export function doneIn(from: string, session = SESSION): Handover {
	const done = readHandover(doneFileOf(from, session));
	if (done === undefined) throw new Error("no done file was written");
	return done;
}

/**
 * The done file in `from` written anew as `change` makes it, under
 * the name of `session` where another than the carried one is named.
 */
export function doneAnew(
	from: string,
	change: (done: Record<string, unknown>) => Record<string, unknown>,
	session = SESSION,
): void {
	const done = JSON.parse(disk.readFileSync(doneFileOf(from, SESSION), "utf8"));
	disk.writeFileSync(doneFileOf(from, session), JSON.stringify(change(done)));
}

/**
 * What the node of osprey hands of the carry in `from`: its arrival
 * there whole, a second after the done file was written, the scratch
 * laid whole and the archive taken by its bytes and sum, but for what
 * `over` says of that arrival.
 */
export function landed(from: string, over: Record<string, unknown> = {}) {
	const packed = disk.readFileSync(join(from, ARCHIVE));
	const at = new Date(Date.parse(String(doneIn(from).at)) + 1000).toISOString();
	return {
		on: "osprey",
		arrival: {
			session: SESSION,
			at,
			whole: true,
			from: "kestrel",
			scratch: { laid: true, files: 2, stayed: [] as object[] },
			scratchTaken: {
				file: ARCHIVE,
				bytes: packed.length,
				sha256: createHash("sha256").update(packed).digest("hex"),
				at,
			},
			...over,
		},
	};
}
export type Handed = ReturnType<typeof landed>;

/** The name part `n` of the session's scratch has, counted from one. */
export const partOf = (n: number) => `${SESSION}.scratch.${n}.tar`;

/** What the two parts of a scratch left in parts hold: the note, and the run's log. */
export const IN_PARTS: readonly (readonly RawEntry[])[] = [
	[{ path: "notes.md", holds: "kept\n" }],
	[{ path: "runs/one/log.txt", holds: "ran\n" }],
];

/** A part as a done file names one. */
interface PartSaid {
	readonly file: string;
	readonly bytes: number;
	readonly sha256: string;
}

/**
 * Writes `held` as part `n` in the parts' folder `into`, over what
 * lay there; what a done file says of it.
 */
export function partIn(
	into: string,
	n: number,
	held: readonly RawEntry[],
): PartSaid {
	const file = partOf(n);
	const bytes = disk.readFileSync(archiveOf(join(into, file), held));
	const sha256 = createHash("sha256").update(bytes).digest("hex");
	return { file, bytes: bytes.length, sha256 };
}

/**
 * The scratch {@link left} leaves on kestrel, gone in parts and not
 * in one archive: its done file names the parts `held` and no
 * archive, none stands beside it, and the parts lie where a carry
 * packs them, `bulk/kestrel/` right in the scratch.
 */
export async function leftInParts(
	at: Machine,
	hypha = A,
	held: readonly (readonly RawEntry[])[] = IN_PARTS,
	more: (scratch: string) => void = () => {},
) {
	const { scratch, from } = await left(at, hypha, more);
	disk.rmSync(join(from, ARCHIVE));
	const into = join(scratch, "bulk", "kestrel");
	disk.mkdirSync(into, { recursive: true });
	const parts = held.map((entries, n) => partIn(into, n + 1, entries));
	doneAnew(from, (done) => {
		const { file: _file, ...scratch } = done.scratch as Record<string, unknown>;
		return { ...done, scratch: { ...scratch, parts } };
	});
	return { scratch, from, into, parts };
}

/**
 * The parts the done file in `from` names as one sum, counted here
 * by hand: how many, their bytes, and the SHA-256 over each part's
 * name, bytes and own sum in order.
 */
export function partsSaid(from: string) {
	const { parts } = doneIn(from).scratch as { parts: PartSaid[] };
	const lines = parts.map(
		(part) => `${part.file}\u0000${part.bytes}\u0000${part.sha256}\n`,
	);
	return {
		parts: parts.length,
		bytes: parts.reduce((sum, part) => sum + part.bytes, 0),
		sha256: createHash("sha256").update(lines.join("")).digest("hex"),
	};
}

/**
 * What the node of osprey hands of the carry in `from`, whose
 * scratch went in parts: its arrival there whole, a second after the
 * done file was written, the scratch laid whole and every part taken,
 * as the one sum of the parts that done file names, but for what
 * `over` says of that arrival.
 */
export function landedInParts(
	from: string,
	over: Record<string, unknown> = {},
) {
	const at = new Date(Date.parse(String(doneIn(from).at)) + 1000).toISOString();
	return {
		on: "osprey",
		arrival: {
			session: SESSION,
			at,
			whole: true,
			from: "kestrel",
			scratch: { laid: true, files: 2, stayed: [] as object[] },
			scratchPartsTaken: { ...partsSaid(from), at },
			...over,
		},
	};
}

/** What was `handed` with its arrival saying `change` over what it said. */
export function saidOver(handed: Handed, change: Record<string, unknown>) {
	return { on: handed.on, arrival: { ...handed.arrival, ...change } };
}
