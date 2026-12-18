/**
 * The steer an arrival gives of a scratch still on its way, taken
 * back from the session's inbox once the session is told what a
 * later reading laid (lib/internal/carry/scratch-steer-back.ts).
 *
 * On 18 December a session moved twice with a scratch in parts read
 * «was laid at 18:13:35.612Z: 1 file, 83886080 bytes» as its first
 * run began, and five seconds on, as that run ended, the steer its
 * arrival had written before the part landed: «This session's carry
 * didn't lay its hypha's scratch whole on this machine, so files it
 * kept there may be missing». The steer was true as it was written
 * and was read last.
 */

import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { PI_CARRY } from "../../../../lib/internal/carry/ordered.ts";
import type { ScratchLaid } from "../../../../lib/internal/carry/scratch-laid.ts";
import { awaitedSteersBack } from "../../../../lib/internal/carry/scratch-steer-back.ts";
import { scratchLacksSaid } from "../../../../lib/internal/carry/scratch-told.ts";
import { sessionAddress } from "../../../../lib/mesh/address.ts";
import { giveSteer, inboxOf } from "../../../../lib/mesh/steer.ts";
import { FROM_MACHINE } from "../../../../lib/mesh/steer-who.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-fff0-70a1-9301-f505d5634bf6";
const OTHER = "01a19111-fff0-70a1-9301-0000aaaa1111";

/** When the arrival wrote its steer, and when a later reading laid the scratch. */
const ARRIVED = "2026-12-18T18:13:35.100Z";
const LAID = "2026-12-18T18:13:35.612Z";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A scratch whose one part is still on its way from kestrel, as its arrival says it. */
const PARTS_FOLLOW: ScratchLaid = {
	laid: false,
	files: 0,
	bytes: 0,
	stayed: [
		{
			path: "bulk/kestrel/",
			why: "its parts aren't all here yet, 1 of them and 80.0 MiB by its done file: kestrel's node sends them once the session has started here, and `pi-carry lays` lays them once all have landed",
			needed: true,
		},
	],
	stayedNeeded: 1,
};

/** A scratch whose archive hadn't landed as its arrival ended. */
const ARCHIVE_FOLLOWS: ScratchLaid = {
	laid: false,
	files: 0,
	bytes: 0,
	stayed: [
		{
			path: `${SESSION}.scratch.tar`,
			why: "the archive isn't here, 2560 bytes by its done file",
			needed: true,
		},
	],
	stayedNeeded: 1,
};

/** A scratch laid but for one file that stayed as it stood here. */
const ONE_STAYED: ScratchLaid = {
	laid: true,
	files: 3,
	bytes: 12,
	stayed: [
		{ path: "notes.md", why: "a name the scratch holds too", needed: true },
	],
	stayedNeeded: 1,
};

/** What lies in `inbox`, but for the folder a steer is written whole through. */
const lying = (inbox: string) =>
	readdirSync(inbox)
		.filter((name) => name !== ".writing")
		.sort();

/** An inbox root, with what lies in the session's inbox by now. */
function inboxes() {
	const root = folder(made, "steers");
	const inbox = inboxOf(root, sessionAddress(SESSION));
	const record = "/scratch/arrivals/s.json";
	return {
		root,
		inbox,
		/** The arrival's steer of `laid`, written at `at`; answers its name. */
		told: (laid: ScratchLaid, at = ARRIVED, session = SESSION) =>
			giveSteer(root, sessionAddress(session), {
				text: scratchLacksSaid(session, laid, "kestrel", record),
				from: FROM_MACHINE,
				by: PI_CARRY,
				at,
			}),
		waits: () => lying(inbox),
	};
}

describe("the steer an arrival gave of a scratch still on its way", () => {
	it("is taken back once the session is told its parts were laid", async () => {
		const { root, told, waits } = inboxes();
		const name = told(PARTS_FOLLOW);

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([name]);
		expect(waits(), "what waits in its inbox").toEqual([]);
	});

	it("is taken back once the session is told its archive was laid", async () => {
		const { root, told, waits } = inboxes();
		const name = told(ARCHIVE_FOLLOWS);

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([name]);
		expect(waits(), "what waits in its inbox").toEqual([]);
	});

	it("stays where it was written after the reading the session is told of", async () => {
		const { root, told, waits } = inboxes();
		// A later arrival's, whose parts are on their way again.
		const name = told(PARTS_FOLLOW, "2026-12-18T18:15:44.040Z");

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([]);
		expect(waits()).toEqual([name]);
	});

	it("stays where it says no time, or one that is none", async () => {
		const { root, inbox, waits } = inboxes();
		const text = scratchLacksSaid(SESSION, PARTS_FOLLOW, "kestrel", "/r.json");
		const from = { text, from: FROM_MACHINE, by: PI_CARRY };
		const timeless = giveSteer(root, sessionAddress(SESSION), from);
		writeFileSync(
			join(inbox, "9-00000000.json"),
			JSON.stringify({ ...from, at: "soon" }),
		);

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([]);
		expect(waits()).toEqual(["9-00000000.json", timeless].sort());
	});
});

describe("every other steer in the inbox", () => {
	it("stays: the arrival's of a scratch nothing lays later", async () => {
		const { root, told, waits } = inboxes();
		const name = told(ONE_STAYED);

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([]);
		expect(waits()).toEqual([name]);
	});

	it("stays: the same words from the person, or from another program", async () => {
		const { root, waits } = inboxes();
		const text = scratchLacksSaid(SESSION, PARTS_FOLLOW, "kestrel", "/r.json");
		const names = [
			giveSteer(root, sessionAddress(SESSION), {
				text,
				from: "joel",
				at: ARRIVED,
			}),
			giveSteer(root, sessionAddress(SESSION), {
				text,
				from: FROM_MACHINE,
				by: "nix-offload",
				at: ARRIVED,
			}),
			giveSteer(root, sessionAddress(SESSION), {
				text,
				from: FROM_MACHINE,
				at: ARRIVED,
			}),
		];

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([]);
		expect(waits()).toEqual(names.sort());
	});

	// A name a fenced command wrote is said inside other steers of the
	// machine's, backticks and all: such a steer opens otherwise.
	it("stays: another steer of the machine's that holds the same words inside", async () => {
		const { root, waits } = inboxes();
		const text = scratchLacksSaid(SESSION, PARTS_FOLLOW, "kestrel", "/r.json");
		const within = giveSteer(root, sessionAddress(SESSION), {
			text: `An older log of this session stays where it lies: "${text}"`,
			from: FROM_MACHINE,
			by: PI_CARRY,
			at: ARRIVED,
		});

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([]);
		expect(waits()).toEqual([within]);
	});

	it("stays: one longer than any steer an arrival writes, which is never read", async () => {
		const { root, waits } = inboxes();
		const text = scratchLacksSaid(SESSION, PARTS_FOLLOW, "kestrel", "/r.json");
		const long = giveSteer(root, sessionAddress(SESSION), {
			text: `${text}${" ".repeat(2 ** 20)}`,
			from: FROM_MACHINE,
			by: PI_CARRY,
			at: ARRIVED,
		});

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([]);
		expect(waits()).toEqual([long]);
	});

	it("stays: one of another session's scratch, in that session's inbox or in this one", async () => {
		const { root, inbox, told, waits } = inboxes();
		const theirs = told(PARTS_FOLLOW, ARRIVED, OTHER);
		const text = scratchLacksSaid(OTHER, PARTS_FOLLOW, "kestrel", "/r.json");
		const strayed = giveSteer(root, sessionAddress(SESSION), {
			text,
			from: FROM_MACHINE,
			by: PI_CARRY,
			at: ARRIVED,
		});

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([]);
		expect(waits()).toEqual([strayed]);
		expect(lying(inboxOf(root, sessionAddress(OTHER)))).toEqual([theirs]);
		expect(inbox).not.toBe(inboxOf(root, sessionAddress(OTHER)));
	});

	it("stays: a file that is no steer, one being taken, and a folder", async () => {
		const { root, inbox, told, waits } = inboxes();
		const name = told(PARTS_FOLLOW);
		const text = scratchLacksSaid(SESSION, PARTS_FOLLOW, "kestrel", "/r.json");
		const taking = JSON.stringify({
			text,
			from: FROM_MACHINE,
			by: PI_CARRY,
			at: ARRIVED,
		});
		writeFileSync(join(inbox, "1-aaaaaaaa.json"), "{ no steer");
		writeFileSync(join(inbox, "2-bbbbbbbb.json"), '"words"');
		writeFileSync(join(inbox, "3-cccccccc.json.taking"), taking);
		mkdirSync(join(inbox, "4-dddddddd.json"));

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([name]);
		expect(waits()).toEqual([
			"1-aaaaaaaa.json",
			"2-bbbbbbbb.json",
			"3-cccccccc.json.taking",
			"4-dddddddd.json",
		]);
	});
});

describe("a session with no inbox, or one that can't be listed", () => {
	it("has nothing taken back, and nothing made", async () => {
		const root = folder(made, "steers");

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([]);
		expect(readdirSync(root), "no inbox was made").toEqual([]);
	});

	it("has nothing taken back where its inbox is a file", async () => {
		const root = folder(made, "steers");
		writeFileSync(inboxOf(root, sessionAddress(SESSION)), "");

		expect(await awaitedSteersBack(root, SESSION, LAID)).toEqual([]);
	});

	it("stays where the time told isn't written as a late reading's is", async () => {
		const { root, told, waits } = inboxes();
		const name = told(PARTS_FOLLOW);

		// A telling that an archive was kept says its time after a word.
		for (const time of [
			`kept ${LAID}`,
			"kept 2026-12-18 18:13:35Z",
			"2026-12-18 18:13:35Z",
			"2026-12-18T18:13:35Z",
		]) {
			expect(await awaitedSteersBack(root, SESSION, time), time).toEqual([]);
		}
		expect(waits()).toEqual([name]);
	});

	it("has nothing taken back for a time that is none", async () => {
		const { root, told, waits } = inboxes();
		const name = told(PARTS_FOLLOW);

		expect(await awaitedSteersBack(root, SESSION, "then")).toEqual([]);
		expect(waits()).toEqual([name]);
	});
});
