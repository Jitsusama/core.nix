/**
 * An ended session's folder that holds more than a capture keeps, at
 * the sweep's pass: set aside whole with its note, listed there, its
 * git work kept at the first pass that finds it with none kept, taken
 * only once its quiet days have passed and never at the pass that
 * first kept it, its days begun again where something stands in it,
 * and none of it while the pass stands down.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type AsideKeeping,
	asideGoes,
	asideKept,
	GOES_MARK,
	noteAt,
	noteRead,
	QUIET_FOR_MS,
} from "../../../../lib/internal/room/lane-aside.ts";
import { LINKED_WITHIN } from "../../../../lib/internal/room/lane-aside-door.ts";
import type { AsideWork } from "../../../../lib/internal/room/lane-aside-work.ts";
import { laneGoes } from "../../../../lib/internal/room/lane-goes.ts";
import {
	type LanesPassAsk,
	lanesLine,
	lanesPass,
} from "../../../../lib/internal/room/lanes-pass.ts";
import { exec, lies, removeAll } from "../carry/support/machines.ts";
import { ENDED, listed, pass, type Room, roomIn } from "./support/pass.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A room of this file's own, removed after its test. */
const room = () => roomIn(made);

describe("an ended session's folder that holds more than a capture keeps, at the sweep's pass", () => {
	const MOVED = Date.parse("2026-12-18T12:00:00Z");

	/**
	 * A pass at `now` whose capture keeps no file, so the ended folder
	 * is one it refuses, with a place for such; `work` is what keeping
	 * the git work of a folder set aside answers, none to keep unless said.
	 */
	function passOver(
		at: Room,
		now: number,
		over: Partial<LanesPassAsk> = {},
		work: AsideWork | string = { files: 1, bytes: 4096, repositories: 0 },
	) {
		const place = join(at.trees, ".pi-work", ".lanes-aside");
		const journey: string[] = [];
		const journal = (_record: string, line: string) => {
			journey.push(line);
			return true;
		};
		const asked: string[] = [];
		const keeping: AsideKeeping = {
			place,
			work: async (folder) => {
				asked.push(folder);
				return work;
			},
			journal,
			now: () => now,
		};
		const { ask } = pass(at, {
			now: () => now,
			take: (lane) =>
				laneGoes({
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
					journal,
					staysUnsaid: true,
					now: () => new Date(now),
					bounds: { files: 0 },
					overAside: {
						place,
						goes: "once seven quiet days have passed",
						back: (name) => `A living session asks for ${name}.`,
						...(lane.bytes === undefined ? {} : { bytes: lane.bytes }),
					},
				}),
			asides: {
				place,
				keeps: (row) => asideKept(keeping, row),
				goes: (row) =>
					asideGoes(
						{
							...keeping,
							standsIn: async () => undefined,
							remove: (from, name) => removeAll([join(from, name)]),
						},
						row,
					),
			},
			...over,
		});
		const set = join(place, basename(at.ended));
		return { ask, place, set, journey, asked };
	}

	/** A pass a day over the room for `days` days after `from`, each finding nothing standing in what is set aside. */
	async function passedDaily(
		at: ReturnType<typeof room>,
		from: number,
		days: number,
	) {
		for (let day = 1; day <= days; day += 1) {
			await lanesPass(passOver(at, from + (day * QUIET_FOR_MS) / 7).ask);
		}
	}

	it("is set aside whole with its note, and listed so, in place of staying at every pass", async () => {
		const at = room();
		const { ask, place, set } = passOver(at, MOVED);

		const passed = await lanesPass(ask);

		const note = noteAt(place, basename(at.ended));
		expect(lies(at.ended)).toBe("gone");
		expect(readFileSync(join(set, "notes.md"), "utf8")).toBe(
			`only in ${basename(at.ended)}\n`,
		);
		expect(noteRead(note)).toMatchObject({ stood: at.ended, session: ENDED });
		expect(listed(at).get(basename(at.ended))?.at(-1)).toMatch(
			new RegExp(
				`^set aside whole at ${set}, its note at ${note}: more than 0 files lie in it`,
			),
		);
		expect(passed).toMatchObject({
			ended: 1,
			taken: 0,
			asided: 1,
			asidedBytes: 4096,
			kept: 0,
			asideStood: 0,
		});
		expect(lanesLine(passed)).toContain(
			"1 set aside whole with a note, holding 4096 bytes; 0 kept by their take;",
		);
	});

	it("is listed among the folders set aside at the passes after, and stays until seven days have passed", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		await passedDaily(at, MOVED, 6);
		const { ask, set } = passOver(at, MOVED + QUIET_FOR_MS - 1);

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("there");
		expect(passed).toMatchObject({ ended: 0, asideStood: 1, asideGone: 0 });
		const text = readFileSync(ask.listAt, "utf8");
		expect(text).toContain(
			[
				set,
				"set aside",
				"4096 bytes",
				`whose: session ${ENDED}'s, stood at ${at.ended}, moved 2026-12-18T12:00:00.000Z since more than 0 files lie in it`,
			].join("\t"),
		);
		expect(text).toContain("quiet 6 of the 7 days it goes after");
	});

	it("goes whole once seven quiet days have passed, said in its hypha's Journey and counted with its bytes", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		await passedDaily(at, MOVED, 6);
		const { ask, place, set, journey } = passOver(at, MOVED + QUIET_FOR_MS);

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("gone");
		expect(lies(noteAt(place, basename(at.ended)))).toBe("gone");
		expect(journey.at(-1)).toContain("is taken whole now");
		expect(passed).toMatchObject({
			asideStood: 1,
			asideGone: 1,
			asideGoneBytes: 4096,
		});
		expect(lanesLine(passed)).toContain(
			"1 set aside before this pass (0 with git work kept whole now, in 0 bytes; 0 whose git work couldn't be kept, 0 of them for a tree no git reads until the folder is given back; 1 gone now after their quiet days, holding 4096 bytes)",
		);
		expect(readFileSync(ask.listAt, "utf8")).toContain("\tgone: quiet 7 of");
	});

	it("has its git work kept whole at the first pass that finds it with none kept, said in its note, the list and the pass's line, and at no pass after until it goes", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const keep = {
			at: join(at.trees, ".pi-work", ".lanes-kept", "a-keep"),
			held: 1,
			bytes: 512,
			noneBefore: "2027-01-17T13:00:00.000Z",
		};
		const work = { files: 1, bytes: 4096, repositories: 2, keep };
		const first = passOver(at, MOVED + 3_600_000, {}, work);
		const next = passOver(at, MOVED + 7_200_000, {}, work);

		const passed = await lanesPass(first.ask);
		const said = readFileSync(first.ask.listAt, "utf8");
		const after = await lanesPass(next.ask);

		expect(passed).toMatchObject({
			asideStood: 1,
			asideKept: 1,
			asideKeptBytes: 512,
			asideUnkept: 0,
			asideGone: 0,
		});
		expect(noteRead(noteAt(first.place, basename(at.ended)))?.kept).toEqual({
			on: "2026-12-18T13:00:00.000Z",
			repositories: 2,
			...keep,
		});
		expect(first.journey.at(-1)).toContain(`is kept whole at ${keep.at}`);
		expect(said).toContain(
			`\tthe work 1 of its 2 repositories held that no remote has is kept at ${keep.at}, 512 bytes\tits git work is kept whole at ${keep.at}, 512 bytes\n`,
		);
		expect(lanesLine(passed)).toContain(
			"1 set aside before this pass (1 with git work kept whole now, in 512 bytes; 0 whose git work couldn't be kept, 0 of them for a tree no git reads until the folder is given back; 0 gone now",
		);
		expect([first.asked, next.asked]).toEqual([[first.set], []]);
		expect(after).toMatchObject({ asideKept: 0, asideUnkept: 0 });
	});

	it("stays aside, said with why and its bytes at each pass, where its git work can't be kept, its quiet days passed or not", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const why = "the repository at clone couldn't be asked for a stash";
		for (let day = 1; day < 7; day += 1) {
			await lanesPass(
				passOver(at, MOVED + (day * QUIET_FOR_MS) / 7, {}, why).ask,
			);
		}
		const { ask, set } = passOver(at, MOVED + QUIET_FOR_MS, {}, why);

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("there");
		expect(passed).toMatchObject({
			asideUnkept: 1,
			asideKept: 0,
			asideGone: 0,
		});
		expect(readFileSync(ask.listAt, "utf8")).toContain(
			`\tquiet 7 of the 7 days it goes after, since 2026-12-18T12:00:00.000Z\tits git work is not kept yet\tkept aside: its git work isn't kept: ${why}; it holds 4096 bytes\n`,
		);
		expect(lanesLine(passed)).toContain(
			"0 with git work kept whole now, in 0 bytes; 1 whose git work couldn't be kept, 0 of them for a tree no git reads until the folder is given back; 0 gone now",
		);
	});

	it("is counted apart where what keeps it aside is a tree linked to a store in the same folder, which no pass will read, as its work is first asked for and as it comes to go", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const why = `no git of the sweep reads the repository at src: ${LINKED_WITHIN}, and its .git names that store where the folder stood`;

		const first = await lanesPass(passOver(at, MOVED + 3_600_000, {}, why).ask);
		await passedDaily(at, MOVED, 6);
		const going = await lanesPass(
			passOver(at, MOVED + QUIET_FOR_MS, {}, why).ask,
		);

		expect(first).toMatchObject({ asideUnkept: 1, asideUnkeptForGood: 1 });
		expect(going).toMatchObject({
			asideUnkept: 1,
			asideUnkeptForGood: 1,
			asideGone: 0,
		});
		expect(lanesLine(first)).toContain(
			"1 whose git work couldn't be kept, 1 of them for a tree no git reads until the folder is given back; 0 gone now",
		);
	});

	it("is counted as unkept where its git work was kept at a pass before and can't be as it comes to go", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		await passedDaily(at, MOVED, 6);
		const why = "the disk it lies on is 91% full";
		const { ask, set } = passOver(at, MOVED + QUIET_FOR_MS, {}, why);

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("there");
		expect(passed).toMatchObject({ asideUnkept: 1, asideGone: 0 });
		expect(readFileSync(ask.listAt, "utf8")).toContain(
			`\tkept aside: its git work isn't kept: ${why}; it holds 4096 bytes\n`,
		);
	});

	it("doesn't go at the pass that first asks for its git work, though its quiet days have passed: it goes at the next", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		// Its days counted by the passes of a harness that kept no git work.
		for (let day = 1; day < 7; day += 1) {
			const { ask, place } = passOver(at, MOVED + (day * QUIET_FOR_MS) / 7);
			const goes =
				ask.asides?.goes ?? (async () => ({ went: false, came: "" }));
			await lanesPass({ ...ask, asides: { place, goes } });
		}
		const first = passOver(at, MOVED + QUIET_FOR_MS);
		const next = passOver(at, MOVED + QUIET_FOR_MS + 3_600_000);

		const passed = await lanesPass(first.ask);
		const said = readFileSync(first.ask.listAt, "utf8");
		const stood = lies(first.set);
		const after = await lanesPass(next.ask);

		expect(first.asked).toEqual([first.set]);
		expect([passed.asideGone, stood]).toEqual([0, "there"]);
		expect(said).toContain(
			"\tits quiet days have passed, and it goes at a pass after this one, the first to ask for its git work\n",
		);
		expect([after.asideGone, lies(first.set)]).toEqual([1, "gone"]);
	});

	it("doesn't go at the pass that keeps its git work anew as it comes to go, unlike the keep before: it goes at the next", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const keep = (name: string) => ({
			at: join(at.trees, ".pi-work", ".lanes-kept", name),
			held: 1,
			bytes: 512,
			noneBefore: "2027-01-17T13:00:00.000Z",
		});
		const kept = (name: string) => ({
			files: 1,
			bytes: 4096,
			repositories: 1,
			keep: keep(name),
		});
		for (let day = 1; day < 7; day += 1) {
			const on = MOVED + (day * QUIET_FOR_MS) / 7;
			await lanesPass(passOver(at, on, {}, kept("before")).ask);
		}
		mkdirSync(keep("anew").at, { recursive: true });
		const due = passOver(at, MOVED + QUIET_FOR_MS, {}, kept("anew"));
		const next = passOver(
			at,
			MOVED + QUIET_FOR_MS + 3_600_000,
			{},
			kept("anew"),
		);

		const passed = await lanesPass(due.ask);
		const said = readFileSync(due.ask.listAt, "utf8");
		const stood = lies(due.set);
		const after = await lanesPass(next.ask);

		expect([passed.asideGone, stood]).toEqual([0, "there"]);
		expect(said).toContain(
			`\tits git work is kept whole at ${keep("anew").at}, 512 bytes; that keep was written now, unlike any before, so it goes at a pass after this one\n`,
		);
		expect([after.asideGone, lies(due.set)]).toEqual([1, "gone"]);
	});

	it("stays, however old its note, at the first pass after its machine stood stopped: only days a pass counted make it due", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const { ask, set } = passOver(at, MOVED + 2 * QUIET_FOR_MS);

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("there");
		expect(passed).toMatchObject({ asideStood: 1, asideGone: 0 });
		expect(readFileSync(ask.listAt, "utf8")).toContain(
			"quiet 1 of the 7 days it goes after",
		);
	});

	it("stays, its quiet days begun again, where a process stands in it as they pass", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const due = MOVED + QUIET_FOR_MS;
		const stood = passOver(at, due);

		await lanesPass({ ...stood.ask, busy: async () => new Set([stood.set]) });
		await passedDaily(at, due, 6);
		const before = await lanesPass(passOver(at, due + QUIET_FOR_MS - 1).ask);
		const after = await lanesPass(passOver(at, due + QUIET_FOR_MS).ask);

		expect([before.asideGone, after.asideGone]).toEqual([0, 1]);
		expect(lies(stood.set)).toBe("gone");
	});

	it("clears a note and a removal's mark whose folder went whole as a pass was cut short", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const { ask, place, set } = passOver(at, MOVED + 1);
		removeAll([set]);
		writeFileSync(`${set}${GOES_MARK}`, "going\n");

		await lanesPass(ask);

		expect(readdirSync(place).filter((name) => name.startsWith("abc"))).toEqual(
			[],
		);
	});

	it("stays where the pass couldn't read which processes stand where", async () => {
		const at = room();
		await lanesPass(passOver(at, MOVED).ask);
		const { ask, set } = passOver(at, MOVED + QUIET_FOR_MS, {
			busy: async () => undefined,
		});

		const passed = await lanesPass(ask);

		expect(lies(set)).toBe("there");
		expect(passed.asideGone).toBe(0);
	});

	it("neither sets one aside nor takes one set aside while it stands down", async () => {
		const at = room();
		const down = { standsDown: async () => "the person is on a call" };

		const first = await lanesPass(passOver(at, MOVED, down).ask);
		await lanesPass(passOver(at, MOVED).ask);
		const later = passOver(at, MOVED + QUIET_FOR_MS, down);
		const second = await lanesPass(later.ask);

		expect(first).toMatchObject({ asided: 0, ended: 1 });
		expect(second).toMatchObject({ asideStood: 1, asideGone: 0 });
		expect(later.asked).toEqual([]);
		expect(lies(later.set)).toBe("there");
	});

	it("leaves a folder in that place that no note names, however old, and lists it so", async () => {
		const at = room();
		const { ask, place } = passOver(at, MOVED + 400 * QUIET_FOR_MS, {
			take: async () => ({ kind: "none" }),
		});
		const unnoted = join(place, "abc123-1207060905-9d93446a");
		mkdirSync(unnoted, { recursive: true });
		const long = new Date("2020-01-01T00:00:00Z");
		utimesSync(unnoted, long, long);

		const passed = await lanesPass(ask);

		expect(lies(unnoted)).toBe("there");
		expect(passed).toMatchObject({ asideStood: 1, asideGone: 0 });
		expect(readFileSync(ask.listAt, "utf8")).toContain(
			"so it never goes by its days",
		);
	});
});
