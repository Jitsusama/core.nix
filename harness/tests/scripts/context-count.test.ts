/**
 * A day's count of context found through the network against context
 * questions put to a hub, read from what a machine's mesh keeps.
 */

import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import type { Message } from "../../lib/mesh/message.ts";
import { needsFile } from "../../lib/mesh/need-route.ts";
import { keepRecall, type RecallKept } from "../../lib/mesh/recall-kept.ts";
import {
	asksFor,
	type ContextDay,
	contextSection,
	countContext,
	formatContext,
	HUB_ASKERS,
} from "../../scripts/context-count.ts";

const DAY = "2026-12-15";
const at = (clock: string) => Date.parse(`${DAY}T${clock}Z`);

let stamped = 0;

/** A message stamped at `clock` on the day, from `from` to `to`. */
function said(
	clock: string,
	from: string,
	to: readonly string[],
	text: string,
	over: Partial<Message> = {},
): Message {
	stamped += 1;
	const when = at(clock);
	return {
		v: 1,
		id: `${when}-${from}-1-${stamped.toString(16).padStart(8, "0")}`,
		at: new Date(when).toISOString(),
		from,
		to,
		intent: "question",
		text,
		pid: 1,
		...over,
	};
}

/** A recall asked at `clock`, found in one record with `cells` on it. */
function recalled(clock: string, cells: readonly string[]): RecallKept {
	return {
		asker: "7M6JKG",
		at: at(clock),
		words: ["night", "repack"],
		found: [{ hypha: "QEST-20261025-KESTRL", cells }],
		read: 12,
		by: "recall",
	};
}

/** A day holding `messages`, with 5HJZ8Z the steward 7M6JKG's presence names. */
function day(
	messages: readonly Message[],
	over: Partial<ContextDay> = {},
): ContextDay {
	return {
		messages,
		above: new Map([["7M6JKG", ["5HJZ8Z"]]]),
		needs: [],
		recalls: [],
		...over,
	};
}

beforeEach(() => {
	stamped = 0;
});

describe("what a question asks for, by its words", () => {
	it("takes a yes or an errand before context, so neither passes for it", () => {
		expect(
			[
				"May I merge it? Who holds the gate?",
				"Please run it at home and say what it shows.",
				"Who holds the night repack?",
				"Why was the repack stopped?",
				"Here is the diff.",
			].map(asksFor),
		).toEqual(["yes", "errand", "context", "context", "other"]);
	});

	// Read by hand on 16 December 2026: of 300 questions one machine
	// counted as context put to a hub, 189 asked how a thing stands now,
	// and most of the rest offered a head to a gate or asked a yes.
	it("takes how a thing stands now as state, and an offer or a yes in other words as a yes", () => {
		expect(
			[
				"Is it merged, and which head?",
				"Say whether the laptop holds it.",
				"Will you take it at 0f6b5d3c? The reason to wait changed.",
				"Do you hold anything against that?",
				"The reason is in the README.",
			].map(asksFor),
		).toEqual(["state", "state", "yes", "yes", "other"]);
	});

	// Read by hand on 17 December 2026: a question on the mesh is a
	// report that ends in what it asks, and of 191 one machine counted
	// as context put to a hub the day before, 77 said the cue only in
	// the report: a landing's lines, a quoted line of the person's.
	it("reads what a report asks, not what it tells or quotes", () => {
		expect(
			[
				"The pusher is a person who holds no grant. Will you lay it again?",
				"He typed «why was i sent to this cell?» twice. Shall I end?",
				'It answers "why did you ask me?", said twice. Shall I end?',
				"Merged at 0f6b5d3c, his words kept. Who holds the gate now?",
				"The head is laid. Say who holds the gate.",
			].map(asksFor),
		).toEqual(["other", "other", "other", "context", "context"]);
	});
});

describe("a day's count", () => {
	it("counts a context question put to the cell above its asker, and not one put to a peer", () => {
		const count = countContext(
			DAY,
			day([
				said("09:00:00", "7M6JKG", ["@5HJZ8Z"], "Why was the repack stopped?"),
				said("09:01:00", "7M6JKG", ["@Q2W3E4"], "Who holds the repack?"),
				said("09:02:00", "7M6JKG", ["@5HJZ8Z"], "Here is the diff."),
				said("09:03:00", "7M6JKG", ["#repo/skiff"], "Who holds the gate?"),
			]),
		);

		expect(count).toMatchObject({
			questions: 4,
			context: 3,
			toHub: 1,
			asked: [["5HJZ8Z", 1]],
		});
	});

	it("takes a cell as a hub once enough cells asked it by address that day", () => {
		const askers = ["A2B3C4", "B2C3D4", "C2D3E4", "D2E3F4", "E2F3G4"];
		const asking = (cells: readonly string[]) =>
			cells.map((from, index) =>
				said(`10:0${index}:00`, from, ["@Q2W3E4"], "Who holds the gate?"),
			);

		expect(askers).toHaveLength(HUB_ASKERS);
		expect(countContext(DAY, day(asking(askers))).toHub).toBe(HUB_ASKERS);
		expect(countContext(DAY, day(asking(askers.slice(1)))).toHub).toBe(0);
	});

	it("times an answer from the first cell other than the asker, and leaves another day's question out", () => {
		const asked = said("09:00:00", "7M6JKG", ["@5HJZ8Z"], "Why is it so?");
		const late = said("09:10:00", "7M6JKG", ["@5HJZ8Z"], "Why was it cut?");
		const count = countContext(
			DAY,
			day([
				asked,
				late,
				said("09:00:10", "7M6JKG", ["@5HJZ8Z"], "And more.", {
					intent: "fyi",
					re: asked.id,
				}),
				said("09:00:40", "5HJZ8Z", ["@7M6JKG"], "By his word.", {
					intent: "fyi",
					re: asked.id,
				}),
				{
					...said("09:00:00", "7M6JKG", ["@5HJZ8Z"], "Why is it so?"),
					id: `${Date.parse("2026-12-16T09:00:00Z")}-7M6JKG-1-0000ffff`,
				},
			]),
		);

		expect(count).toMatchObject({ toHub: 2, answered: 1, half: 40 });
	});

	it("says errands put to a hub apart from context", () => {
		const count = countContext(
			DAY,
			day([said("09:00:00", "7M6JKG", ["@5HJZ8Z"], "Please run it at home.")]),
		);

		expect(count).toMatchObject({ context: 0, toHub: 0, errands: 1 });
	});

	it("says how a thing stands, asked of a hub, apart from context", () => {
		const held = day([
			said("09:00:00", "7M6JKG", ["@5HJZ8Z"], "Is it merged, and which head?"),
		]);
		const count = countContext(DAY, held);

		expect(count).toMatchObject({ context: 0, toHub: 0, state: 1 });
		expect(formatContext(DAY, count)).toContain(
			"how a thing stands now, asked of a hub, which only the cell that holds it can say: 1",
		);
	});

	it("counts a recall a record held as found, a retry once, and the question that followed it", () => {
		const asked = said("11:05:00", "7M6JKG", ["@Q2W3E4"], "Here is my case.");
		const count = countContext(
			DAY,
			day(
				[
					asked,
					said("11:06:00", "Q2W3E4", ["@7M6JKG"], "It was his word.", {
						intent: "fyi",
						re: asked.id,
					}),
				],
				{
					recalls: [
						recalled("11:00:00", ["Q2W3E4"]),
						recalled("11:02:00", ["Q2W3E4"]),
						{ ...recalled("12:00:00", []), by: "need" },
						{ ...recalled("13:00:00", []), found: [] },
					],
				},
			),
		);

		expect(count).toMatchObject({
			recallsSaid: 4,
			recalls: 3,
			recallsByNeed: 1,
			held: 2,
			heldByEnded: 1,
			thenAsked: 1,
			thenHalf: 360,
		});
	});

	it("counts the needs a live cell was found for, and those found by one word", () => {
		const count = countContext(
			DAY,
			day([], {
				needs: [
					{ found: true, words: 1 },
					{ found: true, words: 3 },
					{ found: false, words: 0 },
				],
			}),
		);

		expect(count).toMatchObject({
			needs: 3,
			needsFound: 2,
			needsByOneWord: 1,
		});
	});
});

describe("the section a measure takes", () => {
	it("opens on the two numbers held against each other", () => {
		const count = countContext(
			DAY,
			day([said("09:00:00", "7M6JKG", ["@5HJZ8Z"], "Why was it stopped?")], {
				recalls: [recalled("11:00:00", [])],
			}),
		);

		expect(formatContext(DAY, count)).toContain(
			"On 2026-12-15 UTC, by what this machine's mesh keeps: context found through the network 1 against context questions put to a hub 1.",
		);
	});

	it("reads a day from the folder a mesh keeps, and prints no message's words", async () => {
		const mesh = mkdtempSync(join(tmpdir(), "context-count-"));
		const asked = said("09:00:00", "7M6JKG", ["@5HJZ8Z"], "Why was it so?");
		const answer = said("09:00:20", "5HJZ8Z", ["@7M6JKG"], "By his word.", {
			intent: "fyi",
			re: asked.id,
		});
		mkdirSync(join(mesh, "messages", DAY), { recursive: true });
		mkdirSync(join(mesh, "presence"));
		mkdirSync(join(mesh, "needs"));
		writeFileSync(
			join(mesh, "messages", DAY, `${asked.id}.json`),
			JSON.stringify(asked),
		);
		writeFileSync(
			join(mesh, "messages", `${answer.id}.json`),
			JSON.stringify(answer),
		);
		writeFileSync(
			join(mesh, "presence", "one.json"),
			JSON.stringify({ addresses: ["7M6JKG"], stewardedBy: "5HJZ8Z" }),
		);
		writeFileSync(
			needsFile(mesh, at("00:00:00")),
			`${JSON.stringify({ fit: "Q2W3E4", by: ["repack"] })}\n${JSON.stringify({ fit: null })}\n`,
		);
		await keepRecall(mesh, recalled("11:00:00", []));

		const section = contextSection(DAY, mesh);

		expect(section).toContain(
			"context found through the network 1 against context questions put to a hub 1.",
		);
		expect(section).toContain("To a hub: 1, answered 1, half within 20 s");
		expect(section).toContain(
			"a live cell was found for 1, 1 of them by one shared word alone; lost 1.",
		);
		expect(section).not.toContain("Why was it so");
	});
});
