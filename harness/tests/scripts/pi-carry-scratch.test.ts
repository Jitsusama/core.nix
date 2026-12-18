/**
 * pi-carry arriving, run as it stands, with a done file that names an
 * archive of its quest's scratch: it lays it, and both of its records
 * say what was laid. `pi-carry lays` then takes the archive away, and
 * an arrival asked again reads that from the record.
 */

import { existsSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { packScratch } from "../../lib/internal/carry/scratch-packed.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { wrote } from "../lib/internal/carry/support/scratch-archive.ts";
import {
	leavingWith,
	linesOf,
	machineIn,
	piCarry,
	piCarrySaid,
} from "./support/carry-machines.ts";

const QUEST = "QEST-20261215-CARRY9";
const SESSION = "01a19111-pi-carry-scratch";
const ARCHIVE = `${SESSION}.scratch.tar`;
/** What names a machine a room: its node's worker socket. */
const ROOM = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock" };

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A session of QUEST carried off a machine, its done file then made
 * to name the archive of a scratch holding one lab's output, as its
 * own carry writes one; answers the quest's scratch where it lands.
 */
async function carriedWithScratch(cache: string): Promise<string> {
	const from = await leavingWith(made, cache, QUEST, SESSION);
	const carried = await piCarry(from.env, QUEST, "--to", "elsewhere-machine");
	expect(carried.code, "it was carried").toBe(0);
	const scratch = join(
		cache,
		"pi",
		"agentic-harness.pi",
		"quest-workspace",
		QUEST,
	);
	const handover = join(scratch, "handover", thisMachine());
	const left = join(folder(made, "left"), QUEST);
	wrote(left, "labs/out.txt", "ran\n");
	wrote(left, ".env", "TOKEN=1\n");
	const said = await packScratch({
		scratch: left,
		into: handover,
		name: ARCHIVE,
		taken: [],
	});
	const file = join(handover, `${SESSION}.done.json`);
	const done = JSON.parse(readFileSync(file, "utf8"));
	writeFileSync(file, JSON.stringify({ ...done, scratch: said }));
	return scratch;
}

/** What a room sharing `cache` runs pi-carry with. */
function roomOn(cache: string) {
	const room = machineIn(made, "room", cache);
	return { ...room.env, ...ROOM, PI_QUESTS_ROOT: join(room.home, "quests") };
}

/** What pi-carry is asked, to arrive with the session from this machine. */
const asked = () => [
	"arrive",
	QUEST,
	"--from",
	thisMachine(),
	"--session",
	SESSION,
];

/** pi-carry arriving with the session on the room that runs it with `env`. */
const arrivingOn = (env: ReturnType<typeof roomOn>) =>
	piCarrySaid(env, ...asked());

/** pi-carry arriving with the session on a room sharing `cache`. */
const arriving = (cache: string) => arrivingOn(roomOn(cache));

/** What the arrival's record at `file` says of the scratch. */
const scratchIn = (file: string) =>
	JSON.parse(readFileSync(file, "utf8")).scratch;

describe("pi-carry arriving with an archive of its quest's scratch", () => {
	it("lays it, and says what was laid in its record and in the word it sends home", async () => {
		const cache = folder(made, "cache");
		const scratch = await carriedWithScratch(cache);

		const arrived = await arriving(cache);

		expect(arrived.code, "it arrived").toBe(0);
		expect(readFileSync(join(scratch, "labs", "out.txt"), "utf8")).toBe(
			"ran\n",
		);
		const laid = {
			laid: true,
			files: 1,
			bytes: 4,
			stayed: [],
			stayedNeeded: 1,
			packed: {
				stayed: [
					{ path: ".env", why: "a hidden name", needed: true, bytes: 8 },
				],
				stayedNeededBytes: 8,
			},
		};
		expect(
			scratchIn(join(scratch, "arrivals", `${SESSION}.json`)),
			"in the record the session's start reads",
		).toEqual(laid);
		expect(
			scratchIn(join(scratch, "handover", "outbox", `${SESSION}.arrival.json`)),
			"in the word its node takes home",
		).toEqual(laid);
		expect(arrived.stderr).not.toContain("scratch");
	}, 60_000);

	it("arrives whole and says the scratch wasn't laid where the archive that came doesn't hold up", async () => {
		const cache = folder(made, "cache");
		const scratch = await carriedWithScratch(cache);
		const handover = join(scratch, "handover", thisMachine());
		writeFileSync(join(handover, ARCHIVE), "no archive\n");

		const arrived = await arriving(cache);

		expect(arrived.code, "it still arrived").toBe(0);
		const record = JSON.parse(
			readFileSync(join(scratch, "arrivals", `${SESSION}.json`), "utf8"),
		);
		expect(record.whole, "the arrival ended whole").toBe(true);
		expect(record.scratch).toMatchObject({ laid: false, files: 0, bytes: 0 });
		expect(arrived.stderr).toMatch(
			new RegExp(
				`^pi-carry: its hypha's scratch wasn't laid whole: ${ARCHIVE} \\(entry 1 of the archive can't be laid .*\\); what wasn't laid is on ${thisMachine()} while that machine stands$`,
				"m",
			),
		);
		expect(existsSync(join(scratch, "labs")), "laid").toBe(false);
	}, 60_000);

	// A launcher asks an arrival at each start of a session: one asked
	// once the archive is gone would take it for one that never came,
	// wait a minute for it, and write over the record of the taking.
	it("has the archive it laid taken away by `pi-carry lays`, and asked again says the scratch as it was laid and keeps the record of the taking", async () => {
		const cache = folder(made, "cache");
		const scratch = await carriedWithScratch(cache);
		const archive = join(scratch, "handover", thisMachine(), ARCHIVE);
		const bytes = statSync(archive).size;
		const record = () =>
			JSON.parse(
				readFileSync(join(scratch, "arrivals", `${SESSION}.json`), "utf8"),
			);
		const env = roomOn(cache);

		const arrived = await arrivingOn(env);
		const laid = await piCarrySaid(env, "lays", "--session", SESSION);
		const stood = existsSync(archive);
		const { scratchTaken: taken, scratchArchive: held } = record();
		const began = Date.now();
		const again = await arrivingOn(env);

		expect(arrived.code, arrived.stderr).toBe(0);
		expect(laid.code, laid.stderr).toBe(0);
		expect(linesOf(laid.stdout)).toEqual([
			{ kind: "archive", session: SESSION, taken: true, bytes },
		]);
		expect(stood, "the archive, once `pi-carry lays` ended").toBe(false);
		expect(taken).toMatchObject({ file: ARCHIVE, bytes });
		expect(again.code, again.stderr).toBe(0);
		expect(
			Date.now() - began,
			"milliseconds the arrival asked again took, which waits a minute for an archive it lacks",
		).toBeLessThan(30_000);
		expect(record()).toMatchObject({
			whole: true,
			scratch: { laid: true, files: 1, bytes: 4, stayed: [] },
			scratchArchive: held,
			scratchTaken: taken,
		});
		expect(again.stderr).not.toContain("wasn't laid");
		expect(readFileSync(join(scratch, "labs", "out.txt"), "utf8")).toBe(
			"ran\n",
		);
	}, 120_000);
});
