/**
 * A pick in /needs shows the want whole before it goes anywhere. The
 * list holds each want to a line the node cuts, so he chose a cell on
 * a sentence's start and read the rest only once its window opened.
 * The node's listing carries the ask whole and the answers it offers:
 * a pick shows both, and goes only on his yes.
 */

import { describe, expect, it } from "vitest";
import {
	type NeedsDeps,
	needsCommand,
} from "../../../extensions/mesh-workflow/needs-command.ts";
import { MOST_ASKED, needsFrom } from "../../../lib/mesh/needs.ts";

const NOW = Date.parse("2026-12-16T17:30:00Z");

const WHOLE = [
	"The comparison is finished: 16 is the right number.",
	"",
	"- Speed: no capped run was slower.",
	"- Memory: a quarter of what it was.",
	"",
	"Shall it go to review?",
].join("\n");

/** A cell as the node lists one that needs him. */
function cell(over: Record<string, unknown> = {}): string {
	return JSON.stringify({
		name: "A1B2C3",
		title: "Cap the chains",
		asks: "The comparison is finished: 16 is the right num…",
		asked: WHOLE,
		choices: [
			{ value: "review", label: "Send It to Review" },
			{ value: "park", label: "Keep It Parked" },
		],
		since: "2026-12-16T17:00:00Z",
		machine: "kestrel",
		...over,
	});
}

/** What a run of /needs showed and did. */
interface Ran {
	readonly confirmed: [string, string][];
	readonly opened: string[];
}

/** /needs over `listing`, where he picks the first row and answers `go`. */
async function run(listing: string, go: boolean): Promise<Ran> {
	const confirmed: [string, string][] = [];
	const opened: string[] = [];
	const deps: NeedsDeps = {
		exec: async (command, args) => {
			if (command === "xdg-open") opened.push(args[0] ?? "");
			return {
				stdout: command === "mycelium" && args[0] === "cells" ? listing : "",
				stderr: "",
				code: 0,
				killed: false,
			};
		},
		looks: undefined,
		ui: {
			select: async (_title: string, options: string[]) => options[0],
			confirm: async (title: string, message: string) => {
				confirmed.push([title, message]);
				return go;
			},
			notify: () => {},
		},
		now: () => NOW,
		machine: "osprey",
	};
	await needsCommand(deps);
	return { confirmed, opened };
}

describe("a cell's want, read whole from the node's listing", () => {
	it("keeps the ask's lines and the labels of the answers it offers", () => {
		const [need] = needsFrom(cell());

		expect(need?.asked).toBe(WHOLE);
		expect(need?.choices).toEqual(["Send It to Review", "Keep It Parked"]);
	});

	it("holds each line of the ask to a line, since another session wrote it", () => {
		const [need] = needsFrom(
			cell({ asked: "First\u001b[2J line\r\nSecond\u2028line" }),
		);

		expect(need?.asked).toBe("First [2J line\nSecond line");
	});

	it("says nothing whole of a cell the node lists with a line alone", () => {
		const [need] = needsFrom(cell({ asked: undefined, choices: undefined }));

		expect(need).not.toHaveProperty("asked");
		expect(need).not.toHaveProperty("choices");
	});

	it("cuts an ask past its bound and says so", () => {
		const [need] = needsFrom(cell({ asked: "x".repeat(MOST_ASKED + 50) }));

		expect(need?.asked).toBe(
			`${"x".repeat(MOST_ASKED)}\n(Cut here: the rest is in its window.)`,
		);
	});
});

describe("a pick in /needs", () => {
	it("shows the want whole with its choices, and goes on his yes", async () => {
		const { confirmed, opened } = await run(cell(), true);

		expect(confirmed).toEqual([
			[
				"Go to A1B2C3 (Cap the chains)?",
				`${WHOLE}\n\nIt offers: Send It to Review · Keep It Parked. You answer it in its window.`,
			],
		]);
		expect(opened).toEqual(["mycelium:cell/A1B2C3@kestrel/go"]);
	});

	it("goes nowhere on his no", async () => {
		const { confirmed, opened } = await run(cell(), false);

		expect(confirmed).toHaveLength(1);
		expect(opened).toEqual([]);
	});

	it("shows an ask that offers no choice without a line of choices", async () => {
		const { confirmed } = await run(cell({ choices: [] }), true);

		expect(confirmed[0]?.[1]).toBe(
			`${WHOLE}\n\nYou answer it in its window.`,
		);
	});

	it("goes straight to a cell whose want the node gave only a line of", async () => {
		const { confirmed, opened } = await run(
			cell({ asked: undefined, choices: undefined }),
			false,
		);

		expect(confirmed).toEqual([]);
		expect(opened).toEqual(["mycelium:cell/A1B2C3@kestrel/go"]);
	});
});
