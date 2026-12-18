/**
 * That a pass said a folder no record speaks for would be set aside,
 * kept beside the list: a pass forgets every saying before it reads
 * anything else and keeps again at its end those it still holds
 * to, so one stopped anywhere before its end has forgotten them; a
 * pass that stands down neither makes a saying nor brings back one
 * that a whole pass forgot while it ran; one that holds no lock
 * writes nothing of them; and one that can't take them out sets
 * none aside.
 */

import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { knownRead } from "../../../../lib/internal/room/lane-unrecorded.ts";
import { lanesPass } from "../../../../lib/internal/room/lanes-pass.ts";
import { lies, removeAll } from "../carry/support/machines.ts";
import { LONG_UNWRITTEN_MS, passOver, roomIn } from "./support/pass.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const NOW = Date.parse("2026-12-18T12:00:00Z");
const QUARTER_HOUR = 15 * 60 * 1000;
const DAY = 24 * 60 * 60 * 1000;
const SAID = "2026-12-18T12:00:00.000Z";
const NEWEST = "2026-12-10T12:00:00.000Z";

/** What the first pass to find a folder due says of why it isn't set aside now. */
const FIRST =
	"this pass is the first to find it so and only says it, and a pass on a later day (UTC) sets it aside where every pass until then still reads it so";

describe("what a pass said of a folder no record speaks for, kept beside the list", () => {
	it("is forgotten as the next pass begins and kept again at its end, so a pass stopped before its end leaves none", async () => {
		const at = roomIn(made);
		const first = passOver(at, NOW);
		await lanesPass(first.ask);
		const { knownAt } = first.unrecorded;
		expect(knownRead(knownAt).get(at.nobodys)).toEqual({
			newest: NEWEST,
			said: SAID,
		});
		const midway: unknown[] = [];
		const again = passOver(at, NOW + QUARTER_HOUR, {
			newest: async () => {
				// What a pass stopped here would leave on the disk.
				midway.push(knownRead(knownAt).get(at.nobodys));
				return { at: NOW - LONG_UNWRITTEN_MS, whole: true };
			},
		});

		await lanesPass(again.ask);

		expect(midway).toEqual([{ newest: NEWEST }, { newest: NEWEST }]);
		expect(knownRead(knownAt).get(at.nobodys)).toEqual({
			newest: NEWEST,
			said: SAID,
		});
	});

	it("is out of the file before the pass reads a session's record, so a pass stopped while it reads them leaves none", async () => {
		const at = roomIn(made);
		const first = passOver(at, NOW);
		await lanesPass(first.ask);
		const { knownAt } = first.unrecorded;
		const seen: unknown[] = [];
		const again = passOver(at, NOW + QUARTER_HOUR);

		await lanesPass({
			...again.ask,
			sessions: async (folders) => {
				seen.push(knownRead(knownAt).get(at.nobodys));
				return again.ask.sessions(folders);
			},
		});

		expect(seen).toEqual([{ newest: NEWEST }]);
	});

	it("is neither made, forgotten nor written over by a pass that holds no lock, whatever it read", async () => {
		const at = roomIn(made);
		const first = passOver(at, NOW);
		await lanesPass(first.ask);
		const { knownAt } = first.unrecorded;
		const before = readFileSync(knownAt, "utf8");
		const down = { standsDown: async () => "it was asked only to list" };
		const listing = passOver(
			at,
			NOW + DAY,
			{ unlocked: true, newest: async () => ({ at: NOW, whole: true }) },
			down,
		);

		const listed = await lanesPass(listing.ask);

		expect(listed).toMatchObject({ unrecordedKept: 2 });
		expect(listed.wouldUnkept).toBeUndefined();
		expect(readFileSync(knownAt, "utf8")).toBe(before);
	});

	it("sets nothing aside at a pass that couldn't take the sayings out of the file as it began", async () => {
		const at = roomIn(made);
		const knownAt = join(at.state, "apart", "known.json");
		mkdirSync(dirname(knownAt));
		await lanesPass(passOver(at, NOW, { knownAt }).ask);
		expect(knownRead(knownAt).get(at.nobodys)?.said).toBe(SAID);
		// Nothing can be staged beside the file, so no write of it lands.
		const staged = join(dirname(knownAt), ".writing");
		rmSync(staged, { recursive: true, force: true });
		writeFileSync(staged, "no folder to stage a write in\n");

		const after = await lanesPass(passOver(at, NOW + DAY, { knownAt }).ask);

		expect(after).toMatchObject({ unrecordedAsided: 0 });
		expect(after.would.map((one) => one.notNow)).toEqual([
			expect.stringContaining(`couldn't be kept in ${knownAt}`),
			expect.stringContaining(`couldn't be kept in ${knownAt}`),
		]);
		expect(lies(at.nobodys)).toBe("there");
	});

	it("is said anew, and nothing set aside, by the pass after one stopped before its end", async () => {
		const at = roomIn(made);
		await lanesPass(passOver(at, NOW).ask);
		let reached = () => {};
		const walking = new Promise<void>((resolve) => {
			reached = resolve;
		});
		// Its first walk never ends, as a pass killed there never does.
		const stopped = passOver(at, NOW + QUARTER_HOUR, {
			newest: () => {
				reached();
				return new Promise(() => {});
			},
		});
		void lanesPass(stopped.ask);
		await walking;

		const after = await lanesPass(passOver(at, NOW + DAY).ask);

		expect(after).toMatchObject({ unrecordedAsided: 0 });
		expect(after.would.map((one) => one.notNow)).toEqual([FIRST, FIRST]);
		expect(lies(at.nobodys)).toBe("there");
	});

	it("is forgotten by a pass that stands down and finds somebody in the folder, so the pass after says it anew", async () => {
		const at = roomIn(made);
		const first = passOver(at, NOW);
		await lanesPass(first.ask);
		const down = {
			standsDown: async () => "the person is on a call",
			busy: async () => new Set([at.nobodys]),
		};

		const stood = await lanesPass(passOver(at, NOW + DAY, {}, down).ask);
		const known = knownRead(first.unrecorded.knownAt);
		const after = await lanesPass(passOver(at, NOW + DAY + QUARTER_HOUR).ask);

		expect(stood).toMatchObject({ unrecordedAsided: 0, unrecordedKept: 1 });
		expect(known.get(at.nobodys)).toEqual({ newest: NEWEST });
		// The one it too found due keeps the day it was first said on.
		expect(known.get(at.unknown)).toEqual({
			newest: "2026-12-11T12:00:00.000Z",
			said: SAID,
		});
		expect(after.would.map((one) => [one.folder, one.notNow])).toEqual([
			[at.nobodys, FIRST],
		]);
		expect(lies(at.nobodys)).toBe("there");
		expect(lies(at.unknown)).toBe("gone");
	});

	it("stays forgotten through a pass that holds no lock while a whole pass forgets it, so the pass after says it anew", async () => {
		const at = roomIn(made);
		await lanesPass(passOver(at, NOW).ask);
		let ran = false;
		const down = { standsDown: async () => "it was asked only to list" };
		const listing = passOver(
			at,
			NOW + QUARTER_HOUR,
			{
				unlocked: true,
				newest: async () => {
					if (!ran) {
						ran = true;
						// The timer's pass runs whole while this one walks, and
						// finds somebody standing in each folder.
						const stoodIn = { standsIn: async () => "a session stands in it" };
						await lanesPass(passOver(at, NOW + QUARTER_HOUR, stoodIn).ask);
					}
					return { at: NOW - LONG_UNWRITTEN_MS, whole: true };
				},
			},
			down,
		);

		const listed = await lanesPass(listing.ask);
		const known = knownRead(listing.unrecorded.knownAt);
		const after = await lanesPass(passOver(at, NOW + DAY).ask);

		expect(listed.would.map((one) => one.notNow)).toEqual([
			"this pass sets none aside (it was asked only to list)",
			"this pass sets none aside (it was asked only to list)",
		]);
		// The file is as the whole pass left it: the listing wrote nothing.
		const whole = { newest: "2026-12-10T12:15:00.000Z" };
		expect(known.get(at.nobodys)).toEqual(whole);
		expect(known.get(at.unknown)).toEqual(whole);
		expect(after).toMatchObject({ unrecordedAsided: 0 });
		expect(after.would.map((one) => one.notNow)).toEqual([FIRST, FIRST]);
		expect(lies(at.nobodys)).toBe("there");
	});

	it("is forgotten by a pass that stands down and wrote no list, what was read of the folder's writes kept", async () => {
		const at = roomIn(made);
		const first = passOver(at, NOW);
		await lanesPass(first.ask);
		rmSync(first.ask.listAt);
		mkdirSync(first.ask.listAt);
		const down = { standsDown: async () => "it was asked only to list" };

		await lanesPass(passOver(at, NOW + QUARTER_HOUR, {}, down).ask);

		expect(knownRead(first.unrecorded.knownAt).get(at.nobodys)).toEqual({
			newest: NEWEST,
		});
	});
});
