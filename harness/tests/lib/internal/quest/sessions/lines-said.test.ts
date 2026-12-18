/**
 * What a machine says beside a hypha's README of the lines the person
 * typed to its sessions, and when a close on another machine believes
 * it: only where every machine listing the session says a word for
 * the process it lists.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type LineSaid,
	linesSaidPath,
	saidElsewhere,
	sayLine,
	sayLineAtClose,
} from "../../../../../lib/internal/quest/sessions/lines-said.ts";
import { seatSessionsPath } from "../../../../../lib/internal/quest/sessions/seat-sessions.ts";
import type { QuestSession } from "../../../../../lib/quest/types.ts";

let quest: string;

beforeEach(() => {
	quest = mkdtempSync(join(tmpdir(), "lines-said-"));
	mkdirSync(join(quest, "attachments"));
	writeFileSync(join(quest, "README.md"), "# A Hypha\n");
});

afterEach(() => {
	rmSync(quest, { recursive: true, force: true });
});

/** A listing of the session `id` by the process `instance` on `machine`. */
function listing(
	machine: string,
	instance: string,
	status: "active" | "detached" = "detached",
	id = "far",
): QuestSession {
	return {
		id,
		status,
		instanceId: instance,
		process: {
			hostId: machine,
			pid: 2,
			startToken: "Fri Dec 18 05:46:18 2026",
		},
	};
}

/** Lay what `machine` lists of the hypha beside its README. */
function seat(machine: string, ...sessions: QuestSession[]): void {
	writeFileSync(
		seatSessionsPath(quest, machine),
		`${JSON.stringify({ sessions, gone: [] })}\n`,
	);
}

/** Lay the words `machine` says beside the README, as it would write them. */
function says(machine: string, ...lines: LineSaid[]): void {
	for (const line of lines) sayLine(quest, line, machine);
}

const AT = {
	early: "2026-12-18T05:46:18.000Z",
	late: "2026-12-18T09:29:10.000Z",
} as const;

/**
 * The session's first process answers early, as osprey says it, and
 * its second leaves a line unanswered late, as skiff says it.
 */
function answersThenLeavesUnanswered(): void {
	says("osprey", {
		id: "far",
		instance: "p1",
		word: "answered",
		since: AT.early,
	});
	says("skiff", {
		id: "far",
		instance: "p2",
		word: "unanswered",
		since: AT.late,
	});
}

describe("saidElsewhere", () => {
	it("believes the one machine that lists the session, for the process it lists", () => {
		seat("osprey", listing("osprey", "p1", "active"));
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "answered",
			since: AT.early,
		});

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			word: "answered",
		});
	});

	it("says an unanswered line as the machine keeping the log says it", () => {
		seat("osprey", listing("osprey", "p1", "active"));
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "unanswered",
			since: AT.early,
		});

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			word: "unanswered",
		});
	});

	it("names the machine to ask where it lists the session and says no word", () => {
		seat("osprey", listing("osprey", "p1"));

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey"],
		});
	});

	it("believes no word said for a process the machine no longer lists", () => {
		seat("osprey", listing("osprey", "p2", "active"));
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "answered",
			since: AT.early,
		});

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey"],
		});
	});

	it("believes the latest process where the session moved between machines", () => {
		seat("osprey", listing("osprey", "p1"));
		seat("skiff", listing("skiff", "p2", "active"));
		answersThenLeavesUnanswered();

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			word: "unanswered",
		});
	});

	it("refuses where one of the machines that list it says no word", () => {
		seat("osprey", listing("osprey", "p1"));
		seat("skiff", listing("skiff", "p2"));
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "answered",
			since: AT.late,
		});

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey", "skiff"],
		});
	});

	it("refuses a tie between two machines' processes", () => {
		seat("osprey", listing("osprey", "p1"));
		seat("skiff", listing("skiff", "p2"));
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "answered",
			since: AT.late,
		});
		says("skiff", {
			id: "far",
			instance: "p2",
			word: "answered",
			since: AT.late,
		});

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey", "skiff"],
		});
	});

	it("counts this machine's own listing, and leaves it out of whom to ask", () => {
		seat("kestrel", listing("kestrel", "p0"));
		seat("osprey", listing("osprey", "p1"));
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "answered",
			since: AT.late,
		});

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey"],
		});
	});

	it("reads a listing the README holds by the machine its process names", () => {
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "never",
			since: AT.early,
		});

		expect(
			saidElsewhere(quest, "far", [listing("osprey", "p1")], "kestrel"),
		).toEqual({ word: "never" });
	});

	it("reads a host named with its domain as the machine of its first label", () => {
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "never",
			since: AT.early,
		});

		expect(
			saidElsewhere(quest, "far", [listing("osprey.example", "p1")], "kestrel"),
		).toEqual({ word: "never" });
	});

	it("refuses two listings that read as one machine's", () => {
		seat("osprey", listing("osprey", "p1"));
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "never",
			since: AT.early,
		});

		expect(
			saidElsewhere(quest, "far", [listing("osprey.example", "p2")], "kestrel"),
		).toEqual({ ask: ["osprey"] });
	});

	it("refuses a listing that names no machine", () => {
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "never",
			since: AT.early,
		});

		expect(
			saidElsewhere(quest, "far", [{ id: "far", instanceId: "p1" }], "kestrel"),
		).toEqual({ ask: [] });
	});

	it("lets a word from a machine that lists nothing outrank an older one", () => {
		seat("osprey", listing("osprey", "p1"));
		answersThenLeavesUnanswered();

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			word: "unanswered",
		});
	});

	it("believes a close's word only of a session listed detached", () => {
		seat("osprey", listing("osprey", "p1", "active"));
		says("osprey", { id: "far", instance: "p1", word: "answered" });

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey"],
		});
	});

	it("believes a close's word only where one machine holds the session", () => {
		seat("osprey", listing("osprey", "p1"));
		seat("skiff", listing("skiff", "p2"));
		says("osprey", { id: "far", instance: "p1", word: "answered" });
		says("skiff", {
			id: "far",
			instance: "p2",
			word: "answered",
			since: AT.late,
		});

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey", "skiff"],
		});
	});

	it("refuses where a machine's words can't be read as words", () => {
		seat("osprey", listing("osprey", "p1"));
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "answered",
			since: AT.early,
		});
		writeFileSync(linesSaidPath(quest, "skiff"), "{ cut short");

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey"],
		});
	});

	it("refuses where a second copy of a machine's words lies beside them", () => {
		seat("osprey", listing("osprey", "p1"));
		says("osprey", {
			id: "far",
			instance: "p1",
			word: "answered",
			since: AT.early,
		});
		writeFileSync(`${linesSaidPath(quest, "osprey")}.from-skiff`, "{}");

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey"],
		});
	});

	it("refuses a word that is none of the three", () => {
		seat("osprey", listing("osprey", "p1"));
		writeFileSync(
			linesSaidPath(quest, "osprey"),
			JSON.stringify({
				lines: [{ id: "far", instance: "p1", word: "fine", since: AT.early }],
			}),
		);

		expect(saidElsewhere(quest, "far", [], "kestrel")).toEqual({
			ask: ["osprey"],
		});
	});
});

describe("sayLine", () => {
	it("writes a word once, and again only as it changes", () => {
		const line: LineSaid = {
			id: "s",
			instance: "p",
			word: "never",
			since: AT.early,
		};

		const turned = { ...line, word: "unanswered" } as const;
		expect(sayLine(quest, line, "kestrel"), "a new word was not written").toBe(
			true,
		);
		expect(sayLine(quest, line, "kestrel"), "the same word was written").toBe(
			false,
		);
		expect(sayLine(quest, turned, "kestrel"), "a turned word was not").toBe(
			true,
		);
		expect(
			JSON.parse(readFileSync(linesSaidPath(quest, "kestrel"), "utf8")),
		).toEqual({
			lines: [{ ...line, word: "unanswered" }],
		});
	});

	it("keeps the other sessions' words", () => {
		says(
			"kestrel",
			{ id: "b", instance: "p", word: "never", since: AT.early },
			{ id: "a", instance: "q", word: "answered", since: AT.late },
		);

		const kept = JSON.parse(
			readFileSync(linesSaidPath(quest, "kestrel"), "utf8"),
		);
		expect(kept.lines.map((line: LineSaid) => line.id)).toEqual(["a", "b"]);
	});

	it("writes nothing where the hypha has no folder", () => {
		const line: LineSaid = { id: "s", instance: "p", word: "never" };

		const said = sayLine(join(quest, "gone"), line, "kestrel");

		expect(said, "a word was written with no folder to hold it").toBe(false);
	});
});

describe("sayLineAtClose", () => {
	it("says what a detached session's log held, for the process this machine lists", () => {
		sayLineAtClose(quest, listing("kestrel", "p1"), "answered", "kestrel");

		expect(
			JSON.parse(readFileSync(linesSaidPath(quest, "kestrel"), "utf8")),
		).toEqual({
			lines: [{ id: "far", instance: "p1", word: "answered" }],
		});
	});

	it("says nothing of a session listed active, whose own harness says it", () => {
		const live = listing("kestrel", "p1", "active");

		const said = sayLineAtClose(quest, live, "answered", "kestrel");

		expect(said, "a close said a live session's word").toBe(false);
	});

	it("leaves the word that session's own process said", () => {
		const own: LineSaid = {
			id: "far",
			instance: "p1",
			word: "unanswered",
			since: AT.early,
		};
		says("kestrel", own);

		sayLineAtClose(quest, listing("kestrel", "p1"), "answered", "kestrel");

		expect(
			JSON.parse(readFileSync(linesSaidPath(quest, "kestrel"), "utf8")),
		).toEqual({
			lines: [own],
		});
	});

	it("says nothing of a session another machine lists", () => {
		const far = listing("osprey", "p1");

		const said = sayLineAtClose(quest, far, "answered", "kestrel");

		expect(said, "a close said the word of a far session").toBe(false);
	});
});
