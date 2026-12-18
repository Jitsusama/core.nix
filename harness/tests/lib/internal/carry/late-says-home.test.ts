/**
 * Whether a late laying says home what it laid: a room's node asks
 * `pi-carry lays` by a run that names no worker socket, so a laying
 * is held to the word the session's own arrival put in its hypha's
 * outbox, which stands only where an arrival said home.
 */

import { mkdirSync, renameSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivalHomeOf,
	sayArrivalHome,
	sayArriving,
} from "../../../../lib/internal/carry/arrival-home.ts";
import { recordArrival } from "../../../../lib/internal/carry/arrival-record.ts";
import { lateSaysHome } from "../../../../lib/internal/carry/late-says-home.ts";
import { folder, removeAll } from "./support/machines.ts";

const QUEST = "QEST-20261216-LATEHM";
const OTHER = "QEST-20261216-OTHERQ";
const SESSION = "01a19111-late-says-home";
const CAME = Date.parse("2026-12-16T12:00:00.000Z");
const NOW = CAME + 5 * 60_000;
const iso = (at: number) => new Date(at).toISOString();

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
	const says = (room = false, session: string | undefined = SESSION) =>
		lateSaysHome(workspaces, session, room, NOW);
	return { workspaces, says, ...cameUnder(workspaces, QUEST) };
}

describe("whether a late laying says home what it laid", () => {
	it("does on a room, whatever stands in its workspaces", () => {
		const workspaces = folder(made, "workspaces");

		const says = lateSaysHome(workspaces, SESSION, true, NOW);

		expect(says, "on a room with no arrival recorded").toBe(true);
	});

	it("doesn't where the session's arrival said no word home, nor where none is recorded", () => {
		const one = cameOn();

		expect(one.says(), "an arrival that said nothing home").toBe(false);
		expect(
			one.says(false, "01a19111-came-nowhere"),
			"a session no arrival is recorded of",
		).toBe(false);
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

	it("doesn't asked of no session, or of a name that is no session's", () => {
		const one = cameOn();
		sayArrivalHome(one.scratch, SESSION, one.arrival, []);

		const unnamed = lateSaysHome(one.workspaces, undefined, false, NOW);

		expect(unnamed, "no session named").toBe(false);
		expect(one.says(false, `../${QUEST}/x`), "a path for a name").toBe(false);
	});
});
