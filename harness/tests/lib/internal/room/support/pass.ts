/**
 * What the tests of the sweep's pass over a room's session folders
 * share: a room with a session folder of each kind and a hypha's
 * record, a pass over it as its records stand with what it said, the
 * reading a pass sets aside a folder no record speaks for by, and
 * the list a pass wrote.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import type { Standing } from "../../../../../lib/core/work/node-stands.ts";
import {
	type LaneGoing,
	laneGoes,
} from "../../../../../lib/internal/room/lane-goes.ts";
import type { LaneJudged } from "../../../../../lib/internal/room/lanes-listed.ts";
import type { LanesPassAsk } from "../../../../../lib/internal/room/lanes-pass.ts";
import { exec, folder } from "../../carry/support/machines.ts";

export const ENDED = "01a24551-25de-7528-af05-ab00eba482f1";
export const LIVING = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
export const UNTOLD = "01a265b6-a8a4-7ac8-b5f3-63cfed0e2a44";
export const HYPHA = "QEST-20261205-ABC123";

/** A room with a session folder of each kind, and a hypha's record, its folders named in `made`. */
export function roomIn(made: string[]) {
	const root = folder(made, "room");
	const trees = join(root, "trees");
	const lane = (name: string) => {
		mkdirSync(join(trees, name), { recursive: true });
		writeFileSync(join(trees, name, "notes.md"), `only in ${name}\n`);
		return join(trees, name);
	};
	const ended = lane("abc123-1205082752-3b885b54");
	const living = lane("abc123-1210011829-92a86aed");
	const unknown = lane("abc123-1211152639-ed0e2a44");
	const nobodys = lane("abc123-1204223130-b3f878c9");
	const other = lane("abc123-gate16");
	const record = join(folder(made, "quests"), HYPHA);
	mkdirSync(record);
	writeFileSync(join(record, "README.md"), "# A hypha\n");
	const state = folder(made, "state");
	const aside = join(trees, ".pi-work", ".lanes-ended");
	return {
		trees,
		ended,
		living,
		unknown,
		nobodys,
		other,
		record,
		state,
		aside,
	};
}
export type Room = ReturnType<typeof roomIn>;

/**
 * What every take of one of the room's folders asks, before what a
 * test adds of its own: where its Journey line goes, a clock, a place
 * for what a capture refuses.
 */
export const taking = (
	at: Room,
	lane: LaneJudged,
): Omit<LaneGoing, "journal"> => ({
	exec,
	folder: lane.folder,
	session: lane.sessions[0]?.id ?? "",
	trees: at.trees,
	aside: at.aside,
	made: () => true,
	record: at.record,
	ended: "the machine's sweep found its session ended",
	machine: "kestrel",
	standsIn: async () => undefined,
	held: () => [],
	staysUnsaid: true,
});

/** A pass over the room as its records stand, with what it said to sessions. */
export function pass(at: Room, over: Partial<LanesPassAsk> = {}) {
	const said: { address: string; text: string }[] = [];
	const journey: string[] = [];
	const node = new Map<string, Standing>([
		[ENDED, "ended"],
		[LIVING, "runs"],
		[UNTOLD, "unknown"],
	]);
	const ask: LanesPassAsk = {
		trees: at.trees,
		listAt: join(at.state, "sweep-lanes.txt"),
		toldAt: join(at.state, "sweep-lanes-told.json"),
		machine: "kestrel",
		sessions: async () =>
			new Map([
				[at.ended, [{ id: ENDED, harness: { hyphae: [] } }]],
				[at.living, [{ id: LIVING, harness: { hyphae: [] } }]],
				[at.unknown, [{ id: UNTOLD, harness: { hyphae: [] } }]],
			]),
		node: async (ids) => new Map([...node].filter(([id]) => ids.includes(id))),
		busy: async () => new Set<string>(),
		standsIn: async () => undefined,
		measured: async () => ({ bytes: 4096, more: false }),
		take: (lane: LaneJudged) =>
			laneGoes({
				...taking(at, lane),
				journal: (_record, line) => {
					journey.push(line);
					return true;
				},
			}),
		say: async (address, text) => {
			said.push({ address, text });
			return undefined;
		},
		standsDown: async () => undefined,
		...over,
	};
	return { ask, said, journey };
}

/** A week and a day: longer than a folder no record speaks for lies unwritten before it is set aside. */
export const LONG_UNWRITTEN_MS = 8 * 24 * 60 * 60 * 1000;

/**
 * What a pass at `now` sets aside a folder no record speaks for by,
 * over the room: every folder last written eight days before,
 * nothing standing in any and the node answering, unless `over`
 * says otherwise; with the Journey lines it wrote and the folders
 * it walked.
 */
export function unrecording(
	at: Room,
	now: number,
	over: Partial<NonNullable<LanesPassAsk["unrecorded"]>> = {},
) {
	const journey: string[] = [];
	const walked: string[] = [];
	const unrecorded: NonNullable<LanesPassAsk["unrecorded"]> = {
		knownAt: join(at.state, "sweep-lanes-unrecorded.json"),
		nodeAnswers: async () => undefined,
		trees: at.trees,
		place: join(at.trees, ".pi-work", ".lanes-aside"),
		machine: "kestrel",
		record: () => at.record,
		standsIn: async () => undefined,
		held: async () => [],
		spokenUnder: () => undefined,
		nodeSpeaks: async () => undefined,
		newest: async (folder) => {
			walked.push(folder);
			return { at: now - LONG_UNWRITTEN_MS, whole: true };
		},
		journal: (_record, line) => {
			journey.push(line);
			return true;
		},
		goes: "once seven quiet days have passed",
		back: (name) => `A living session asks for ${name}.`,
		now: () => now,
		...over,
	};
	return { unrecorded, journey, walked };
}

/**
 * A pass at `now` that takes no ended session's folder and reads the
 * folders no record speaks for as `over` says, each last written
 * eight days before unless it says otherwise.
 */
export function passOver(
	at: Room,
	now: number,
	over: Parameters<typeof unrecording>[2] = {},
	ask: Partial<LanesPassAsk> = {},
) {
	const reading = unrecording(at, now, over);
	const made = pass(at, {
		now: () => now,
		take: async () => ({ kind: "stays", why: "not asked here", said: false }),
		unrecorded: reading.unrecorded,
		...ask,
	});
	return { ...reading, ask: made.ask, said: made.said };
}

/** What a pass says came of the folder at `path`, in its list. */
export const came = (at: Room, path: string) =>
	listed(at).get(basename(path))?.at(-1);

/** The list a pass wrote, a folder's name against the rest of its line. */
export function listed(at: Room): Map<string, string[]> {
	const text = readFileSync(join(at.state, "sweep-lanes.txt"), "utf8");
	return new Map(
		text
			.split("\n")
			.filter((line) => line.startsWith("/"))
			.map((line) => line.split("\t"))
			.map(([path, ...rest]) => [basename(path ?? ""), rest]),
	);
}
