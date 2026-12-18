/**
 * Whether a late laying says home what it laid, and whether one
 * before it left that word unsaid: a room's node asks `pi-carry
 * lays` by a run that names no worker socket, so a laying is held to
 * the word the session's own arrival put in its hypha's outbox,
 * which stands only where an arrival said home.
 */

import {
	chmodSync,
	mkdirSync,
	renameSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { newestArrival } from "../../../../lib/internal/carry/arrival-from.ts";
import {
	arrivalHomeOf,
	sayArrivalHome,
	sayArriving,
} from "../../../../lib/internal/carry/arrival-home.ts";
import {
	type ArrivalRecord,
	recordArrival,
} from "../../../../lib/internal/carry/arrival-record.ts";
import {
	lateSaysHome,
	owesHome,
} from "../../../../lib/internal/carry/late-says-home.ts";
import { lateArchives } from "../../../../lib/internal/carry/scratch-late.ts";
import { folder, removeAll } from "./support/machines.ts";

const QUEST = "QEST-20261216-LATEHM";
const OTHER = "QEST-20261216-OTHERQ";
const SESSION = "01a19111-late-says-home";
const CAME = Date.parse("2026-12-16T12:00:00.000Z");
const NOW = CAME + 5 * 60_000;
const iso = (at: number) => new Date(at).toISOString();

/** A scratch laid late, as a laying writes it in an arrival's record. */
const LAID_LATE = {
	scratch: { laid: true, files: 1, bytes: 4, stayed: [], stayedNeeded: 0 },
	scratchLate: iso(NOW),
};

const made: string[] = [];
afterEach(() => removeAll(made));

/** The session's arrival from kestrel at `at`, recorded under `quest`. */
function cameUnder(workspaces: string, quest: string, at = CAME) {
	const scratch = join(workspaces, quest);
	const arrival = { at: iso(at), from: "kestrel", whole: true, said: [] };
	recordArrival(scratch, SESSION, arrival);
	return { scratch, arrival, word: arrivalHomeOf(scratch, SESSION) };
}

/** A machine's workspaces the session came to, and what is asked of them. */
function cameOn() {
	const workspaces = folder(made, "workspaces");
	const one = cameUnder(workspaces, QUEST);
	const says = (room = false, session: string | undefined = SESSION) =>
		lateSaysHome(workspaces, session, room, NOW);
	/** The arrival's record written anew with `more`, as a late laying does. */
	const records = (more: object) => {
		const anew = { ...one.arrival, ...more } as ArrivalRecord;
		recordArrival(one.scratch, SESSION, anew);
		return anew;
	};
	/** Whether a word home is owed of the arrival, as its record reads now. */
	const owes = () => {
		const newest = newestArrival(SESSION, workspaces, NOW);
		if (newest === undefined) throw new Error("no arrival is recorded");
		return owesHome(newest, workspaces, SESSION);
	};
	return { workspaces, says, records, owes, ...one };
}

describe("whether a late laying says home what it laid", () => {
	it("does on a room, whatever stands in its workspaces", () => {
		const workspaces = folder(made, "workspaces");

		const says = lateSaysHome(workspaces, SESSION, true, NOW);

		expect(says, "on a room with no arrival recorded").toBe(true);
	});

	it("doesn't where the session's arrival said no word home, where none is recorded, or asked of no session", () => {
		const one = cameOn();

		const unnamed = lateSaysHome(one.workspaces, undefined, false, NOW);

		expect(one.says(), "an arrival that said nothing home").toBe(false);
		expect(
			one.says(false, "01a19111-came-nowhere"),
			"a session no arrival is recorded of",
		).toBe(false);
		expect(unnamed, "no session named").toBe(false);
	});

	it("does where the arrival's word stands in its hypha's outbox, under way or ended", () => {
		const ended = cameOn();
		const underWay = cameOn();

		sayArrivalHome(ended.scratch, SESSION, ended.arrival, []);
		sayArriving(underWay.scratch, SESSION, iso(CAME));

		expect(ended.says(), "a word of how it ended").toBe(true);
		expect(underWay.says(), "a word that it is under way").toBe(true);
	});

	it("doesn't for a word that stands under another hypha than its newest arrival's", () => {
		const one = cameOn();
		const before = cameUnder(one.workspaces, OTHER, CAME - 60_000);

		sayArrivalHome(before.scratch, SESSION, before.arrival, []);

		expect(one.says(), "a word of an arrival before its newest").toBe(false);
	});

	it("doesn't where a link or a folder stands in the word's place", () => {
		const linked = cameOn();
		const elsewhere = join(folder(made, "elsewhere"), "word.json");
		writeFileSync(elsewhere, "{}\n");
		mkdirSync(dirname(linked.word), { recursive: true });
		symlinkSync(elsewhere, linked.word);
		const held = cameOn();
		mkdirSync(held.word, { recursive: true });

		expect(linked.says(), "a link to a file").toBe(false);
		expect(held.says(), "a folder").toBe(false);
	});

	it("doesn't where the word is reached through a link, in its outbox's place or its handover's", () => {
		const outbox = cameOn();
		sayArrivalHome(outbox.scratch, SESSION, outbox.arrival, []);
		const aside = join(folder(made, "aside"), "outbox");
		renameSync(dirname(outbox.word), aside);
		symlinkSync(aside, dirname(outbox.word));
		const handover = cameOn();
		sayArrivalHome(handover.scratch, SESSION, handover.arrival, []);
		const kept = join(folder(made, "kept"), "handover");
		renameSync(join(handover.scratch, "handover"), kept);
		symlinkSync(kept, join(handover.scratch, "handover"));

		expect(outbox.says(), "an outbox that is a link").toBe(false);
		expect(handover.says(), "a handover that is a link").toBe(false);
	});

	// Taken for none, the laying would say nothing home and nothing of why.
	it.skipIf(process.getuid?.() === 0)(
		"does where the word is there and can't be looked at",
		() => {
			const one = cameOn();
			sayArrivalHome(one.scratch, SESSION, one.arrival, []);
			const handover = join(one.scratch, "handover");
			chmodSync(handover, 0o000);

			const says = one.says();
			chmodSync(handover, 0o700);

			expect(says, "a handover no look gets past").toBe(true);
		},
	);
});

describe("whether a word home is owed of a session's arrival", () => {
	it("is where its record bears the mark of one, whatever stands in the outbox", () => {
		const one = cameOn();

		one.records({ ...LAID_LATE, scratchOwed: true });

		expect(one.owes(), "a record marked, with no word").toBe(true);
	});

	it("is where its record names a scratch laid late, or a whole log, that the arrival's word doesn't, until the word names it", () => {
		const scratch = cameOn();
		sayArrivalHome(scratch.scratch, SESSION, scratch.arrival, []);
		const parent = cameOn();
		sayArrivalHome(parent.scratch, SESSION, parent.arrival, []);

		const laid = scratch.records(LAID_LATE);
		parent.records({ parentLaid: iso(NOW) });
		const unsaid = scratch.owes();
		sayArrivalHome(scratch.scratch, SESSION, laid, []);

		expect(unsaid, "a scratch laid late the word doesn't name").toBe(true);
		expect(parent.owes(), "a whole log the word doesn't name").toBe(true);
		expect(scratch.owes(), "once the word names it").toBe(false);
	});

	it("isn't where its record names no late laying, whatever the word says", () => {
		const one = cameOn();

		sayArrivalHome(one.scratch, SESSION, one.arrival, []);

		expect(one.owes(), "an arrival nothing was laid late for").toBe(false);
	});

	it("isn't by a word of another arrival, one under way, or none", () => {
		const another = cameOn();
		const later = { ...another.arrival, at: iso(CAME + 60_000) };
		sayArrivalHome(another.scratch, SESSION, later, []);
		another.records(LAID_LATE);
		const underWay = cameOn();
		sayArriving(underWay.scratch, SESSION, iso(CAME + 60_000));
		underWay.records(LAID_LATE);
		const none = cameOn();
		none.records(LAID_LATE);

		expect(another.owes(), "a word stamped as another arrival").toBe(false);
		expect(underWay.owes(), "a word of one under way since").toBe(false);
		expect(none.owes(), "no word, so nothing says a room").toBe(false);
	});

	it("is asked for by the session's pi as a run begins, once, and not where the word names the laying", async () => {
		const unsaid = cameOn();
		sayArrivalHome(unsaid.scratch, SESSION, unsaid.arrival, []);
		unsaid.records(LAID_LATE);
		const said = cameOn();
		sayArrivalHome(said.scratch, SESSION, said.records(LAID_LATE), []);
		const asked: string[] = [];
		const looks = (workspaces: string) =>
			lateArchives({
				workspaces: () => workspaces,
				now: () => NOW,
				lays: async () => {
					asked.push(workspaces);
				},
				heldMs: 0,
			});
		const lagging = looks(unsaid.workspaces);

		await lagging(SESSION, () => true);
		await lagging(SESSION, () => true);
		await looks(said.workspaces)(SESSION, () => true);

		expect(asked).toEqual([unsaid.workspaces]);
	});
});
