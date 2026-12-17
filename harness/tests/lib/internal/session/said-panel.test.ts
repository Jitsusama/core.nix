/**
 * A panel said whole: made from what a panel draws, each line plain
 * and as written, held to its bound; read from outside whole or not at
 * all; and scrubbed, as the rest of its want is, on the way to the bus.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	PANEL_BODY_CHARS,
	PANEL_TITLE_CHARS,
	panelFrom,
	panelSaid,
} from "../../../../lib/internal/session/said-panel.ts";
import {
	createWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";

describe("a panel made from what it draws", () => {
	it("says each line plain: no colour, no escape, nothing unseen", () => {
		const panel = panelSaid("\u001b[1mCommit\u001b[22m", [
			"\u001b[32m+ added\u001b[39m",
			"\u001b]8;;https://tern.example\u0007a link\u001b]8;;\u0007",
			"turned\u202e round",
			"\tindented by a tab",
			// Half a pair alone is an escape a strict reader refuses, the
			// presence with it; a whole pair is a character like any other.
			"half \ud83d a pair, and \ud83d\ude00 whole",
		]);

		expect(panel).toEqual({
			title: "Commit",
			body: [
				"+ added",
				"a link",
				"turned round",
				"\tindented by a tab",
				"half  a pair, and \ud83d\ude00 whole",
			],
		});
	});

	it("keeps a line's indent and its blank lines, and drops what trails", () => {
		expect(
			panelSaid(undefined, ["  indented   ", "", "last", "", "   "]),
		).toEqual({ body: ["  indented", "", "last"] });
	});

	it("reads a string of several lines as that many", () => {
		expect(panelSaid(undefined, ["one\ntwo\r\nthree"]).body).toEqual([
			"one",
			"two",
			"three",
		]);
	});

	it("says its title on one line, cut where it is past its bound", () => {
		expect(panelSaid("Roll\nit back?", []).title).toBe("Roll it back?");
		const long = panelSaid("x".repeat(PANEL_TITLE_CHARS + 1), []).title;
		expect(long).toHaveLength(PANEL_TITLE_CHARS);
		expect(long).toMatch(/\u2026$/);
		const pair = `${"x".repeat(PANEL_TITLE_CHARS - 2)}\ud83d\ude00 and on`;
		expect(panelSaid(pair, []).title, "cut before a pair, not in it").toBe(
			`${"x".repeat(PANEL_TITLE_CHARS - 2)}\u2026`,
		);
		expect(panelSaid("  ", []), "one that says nothing").toEqual({ body: [] });
	});

	it("stops at the last line its bound holds, counting what it left", () => {
		const line = "x".repeat(PANEL_BODY_CHARS - 2);
		const panel = panelSaid(undefined, ["a", line, "b", "c"]);

		// "a" and its end are two, so the long line and its end pass by one.
		expect(panel.body).toEqual(["a"]);
		expect(panel.cut).toBe(3);
		expect(
			panelSaid(undefined, ["a", "b"], 3).cut,
			"beside what an earlier reading left",
		).toBe(3);
		expect(
			panelSaid(
				undefined,
				Array.from({ length: PANEL_BODY_CHARS + 5 }, () => "x"),
			).body,
			"an empty line's end counts, so no number of lines passes",
		).toHaveLength(PANEL_BODY_CHARS / 2);
	});
});

describe("a panel read from outside", () => {
	it("is kept as said", () => {
		const said = { title: "Commit", body: ["one", "", "\ttwo"], cut: 4 };

		expect(panelFrom(said)).toEqual(said);
		expect(panelFrom({ body: [] })).toEqual({ body: [] });
	});

	it("reads back whole a body its writer filled to the bound", () => {
		// The two count alike: a reader one short would drop the panel.
		const full = panelSaid(
			undefined,
			Array.from({ length: PANEL_BODY_CHARS + 5 }, () => "x"),
		);

		expect(panelFrom(full)).toEqual(full);
	});

	it("is none where its body is not plain lines within the bound", () => {
		for (const body of [
			undefined,
			"one",
			[7],
			["one\ntwo"],
			["\u001b[1mbold"],
			["half \ud83d a pair"],
			["x".repeat(PANEL_BODY_CHARS)],
		]) {
			expect(panelFrom({ body }), JSON.stringify(body)?.slice(0, 20)).toBe(
				undefined,
			);
		}
		expect(panelFrom(["one"]), "a list").toBeUndefined();
		expect(panelFrom(null)).toBeUndefined();
	});

	it("leaves out a title or a count that is out of shape, and stays a panel", () => {
		const read = (more: object) => panelFrom({ body: ["one"], ...more });

		for (const title of [7, "", "two\nlines", "x".repeat(201)]) {
			expect(read({ title })).toEqual({ body: ["one"] });
		}
		for (const cut of [0, -1, 1.5, "3", Number.MAX_VALUE]) {
			expect(read({ cut })).toEqual({ body: ["one"] });
		}
	});
});

describe("a want that carries a panel", () => {
	/** Wants bound to a bus, and what the bus heard of them. */
	function bound() {
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		const wants = createWants(0);
		wants.bind(bus);
		return { wants, heard };
	}
	const ask = { choices: [{ value: "yes", label: "Yes" }], take: () => {} };

	it("puts a credential its panel quotes out of sight", () => {
		const { wants, heard } = bound();
		const token = `ghp_${"aB3dE5fG7hJ9kL1mN2pQ4rS6tU8vW0xY2zA4".slice(0, 36)}`;

		wants.raise("approval", "Push", undefined, {
			...ask,
			panel: { title: `Push with ${token}`, body: ["git push", token], cut: 2 },
		});

		const said = heard[0] && "panel" in heard[0] ? heard[0].panel : undefined;
		expect(JSON.stringify(said)).not.toContain(token);
		expect(said?.body[0]).toBe("git push");
		expect(said?.body, "a line stays a line").toHaveLength(2);
		expect(said?.cut).toBe(2);
	});

	it("says the panel only while its ask is the one the want says", () => {
		const { wants, heard } = bound();
		const lower = wants.raise("approval", "Push", undefined, {
			...ask,
			panel: { body: ["git push"] },
		});
		const over = wants.raise("approval", "Pull", undefined, ask);

		expect(heard.at(-1), "an ask raised over it says its own choices").toEqual(
			expect.objectContaining({ said: "Pull", ask: expect.anything() }),
		);
		expect(heard.at(-1), "and no panel of another's").not.toHaveProperty(
			"panel",
		);
		over();
		expect(heard.at(-1)).toMatchObject({ panel: { body: ["git push"] } });
		lower();
	});
});
