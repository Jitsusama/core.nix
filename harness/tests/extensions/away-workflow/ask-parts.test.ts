/**
 * The labelled lines under a `Needs you:` mark are lifted into the
 * want's parts, and the ask is found however its session spaced them.
 *
 * Of sixty asks read from the week to 15 December 2026 none held
 * every part of a question put whole: six said what led to it and
 * three what it held up. Said in prose, a part can't be shown where
 * the question is shown, nor counted as missing.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { askIn, askPartsIn } from "../../../extensions/away-workflow/asking.ts";
import { hereWants } from "../../../extensions/away-workflow/here.ts";
import { keptWants } from "../../../extensions/away-workflow/kept-wants.ts";
import {
	readKept,
	readTaken,
	writeKept,
} from "../../../lib/internal/session/kept-wants.ts";
import {
	OPTIONS_CHARS,
	PART_CHARS,
} from "../../../lib/internal/session/want-parts.ts";
import {
	createOwnWants,
	createWants,
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";

const PARTS = {
	ledTo: "the two can't both ship this week.",
	options: "the first, which ships Friday; the second, which waits a week.",
	recommended: "the first.",
	holdsUp: "the release notes.",
};

const BLOCK = [
	"Needs you: pick the first or the second.",
	`Led to it: ${PARTS.ledTo}`,
	`Options: ${PARTS.options}`,
	`I'd choose: ${PARTS.recommended}`,
	`Holds up: ${PARTS.holdsUp}`,
].join("\n");

describe("the labelled lines under a mark", () => {
	it("are lifted as the ask's parts, and the mark's line stays the question", () => {
		const reply = `Both build.\n\n${BLOCK}`;

		expect(askIn(reply)).toBe("pick the first or the second.");
		expect(askPartsIn(reply)).toEqual(PARTS);
	});

	it("are read in any order, and only those said", () => {
		const reply = [
			"Needs you: pick the first or the second.",
			"Holds up: the release notes.",
			"Led to it: the two can't both ship.",
		].join("\n");

		expect(askPartsIn(reply)).toEqual({
			ledTo: "the two can't both ship.",
			holdsUp: "the release notes.",
		});
	});

	// Sessions write the labels both ways, and dress them.
	it.each([
		["in lower case", "led to it: a\noptions: b\ni'd choose: c\nholds up: d"],
		["in capitals", "LED TO IT: a\nOPTIONS: b\nI'D CHOOSE: c\nHOLDS UP: d"],
		[
			"with a curly apostrophe",
			"Led to it: a\nOptions: b\nI\u2019d choose: c\nHolds up: d",
		],
		[
			"in bold, the colon inside",
			"**Led to it:** a\n**Options:** b\n**I'd choose:** c\n**Holds up:** d",
		],
		[
			"in bold, the colon outside",
			"**Led to it**: a\n**Options**: b\n**I'd choose**: c\n**Holds up**: d",
		],
		[
			"in italics",
			"_Led to it:_ a\n_Options:_ b\n_I'd choose:_ c\n_Holds up:_ d",
		],
		[
			"as a list",
			"- Led to it: a\n- Options: b\n- I'd choose: c\n- Holds up: d",
		],
		[
			"as a numbered list in bold",
			"1. **Led to it:** a\n2. **Options:** b\n3. **I'd choose:** c\n4. **Holds up:** d",
		],
	])("reads the labels %s", (_how, lines) => {
		expect(askPartsIn(`Needs you: pick one.\n${lines}`)).toEqual({
			ledTo: "a",
			options: "b",
			recommended: "c",
			holdsUp: "d",
		});
	});

	it("takes a line with no label under a label as going on from it", () => {
		const reply = [
			"Needs you: pick the first or the second.",
			"Options:",
			"- the first, which ships Friday",
			"- the second, which waits a week.",
			"  It needs the freeze lifted",
			"I'd choose: the first.",
		].join("\n");

		expect(askPartsIn(reply)).toEqual({
			options:
				"the first, which ships Friday; the second, which waits a week. It needs the freeze lifted",
			recommended: "the first.",
		});
	});

	it("leaves out a label that says nothing", () => {
		expect(
			askPartsIn("Needs you: pick one.\nOptions:\nHolds up: the notes."),
		).toEqual({ holdsUp: "the notes." });
	});

	it("says no parts where the reply says none, as every reply before did", () => {
		expect(askPartsIn("Both build.\n\nNeeds you: pick one.")).toBeUndefined();
		expect(askIn("Both build.\n\nNeeds you: pick one.")).toBe("pick one.");
	});

	it("reads a line with no label under the mark's own line as it always was: no part of the ask's line", () => {
		const reply = "Needs you: pick one.\nBoth are built.\nHolds up: the notes.";

		expect(askIn(reply)).toBe("pick one.");
		expect(askPartsIn(reply)).toEqual({ holdsUp: "the notes." });
	});
});

describe("a mark that stands alone over its lines", () => {
	it("takes the lines with no label as the question and lifts the labelled ones", () => {
		const reply = [
			"Needs you:",
			"Pick the first or the second.",
			"Led to it: the two can't both ship.",
			"Holds up: the release notes.",
		].join("\n");

		expect(askIn(reply)).toBe("Pick the first or the second.");
		expect(askPartsIn(reply)).toEqual({
			ledTo: "the two can't both ship.",
			holdsUp: "the release notes.",
		});
	});

	it("still asks where every line under it has a label: the lines are its line", () => {
		const reply =
			"Needs you:\nOptions: the first or the second.\nHolds up: the notes.";

		expect(askIn(reply)).toBe(
			"Options: the first or the second.; Holds up: the notes.",
		);
		expect(askPartsIn(reply)).toEqual({
			options: "the first or the second.",
			holdsUp: "the notes.",
		});
	});
});

// The mark is looked for in a reply's last two paragraphs, so a block
// spaced into paragraphs would have put it out of reach, and the ask
// on no list at all: the worst outcome there is.
describe("a block its session set blank lines in", () => {
	const SPACED = [
		"Both build.",
		"Needs you: pick the first or the second.",
		`**Led to it:** ${PARTS.ledTo}`,
		`**Options:** ${PARTS.options}`,
		`**I'd choose:** ${PARTS.recommended}`,
		`**Holds up:** ${PARTS.holdsUp}`,
	].join("\n\n");

	it("is found, and its parts lifted, each label a paragraph of its own in bold", () => {
		expect(askIn(SPACED)).toBe("pick the first or the second.");
		expect(askPartsIn(SPACED)).toEqual(PARTS);
	});

	it("is found under a mark that stands alone", () => {
		const reply = "Needs you:\n\nPick one.\nLed to it: a\n\nHolds up: b";

		expect(askIn(reply)).toBe("Pick one.");
		expect(askPartsIn(reply)).toEqual({ ledTo: "a", holdsUp: "b" });
	});

	it("ends at a paragraph of prose: a labelled line after it is prose", () => {
		const reply = [
			"Needs you: pick the first or the second.",
			"Both are built and neither is merged.",
			"Options: listed in the plan.",
		].join("\n\n");

		expect(askIn(reply)).toBe("pick the first or the second.");
		expect(askPartsIn(reply)).toBeUndefined();
	});
});

// A paragraph that opens with a label is joined to the one before it
// wherever it stands, and the mark is looked for in the last two
// paragraphs after that joining, so such a paragraph can bring a mark
// further up within reach. Each of the first two cases asks nothing
// with the joining gone.
describe("a paragraph of the reply's body that opens with a label", () => {
	it("brings a mark three paragraphs up within reach where it ends the reply", () => {
		const reply = [
			"Needs you: pick the first or the second.",
			"Led to it: both are built.",
			"Neither is merged, and the notes wait.",
			"Holds up: nothing else, as far as I can tell.",
		].join("\n\n");

		expect(askIn(reply)).toBe("pick the first or the second.");
		expect(askPartsIn(reply), "only what stands under the mark").toEqual({
			ledTo: "both are built.",
		});
	});

	it("counts two such paragraphs with the prose they follow, and says neither as a part", () => {
		const reply = [
			"Needs you: pick the first or the second.",
			"Both are built and neither is merged.",
			"Led to it: the gate failed twice.",
			"Holds up: the notes.",
		].join("\n\n");

		expect(askIn(reply)).toBe("pick the first or the second.");
		expect(askPartsIn(reply), "they stand under prose").toBeUndefined();
	});

	it("says no part from one that stands above the mark", () => {
		const reply = [
			"Options: we could take the first or the second.",
			"Both are built and neither is merged.",
			"Needs you: pick one.",
		].join("\n\n");

		expect(askIn(reply)).toBe("pick one.");
		expect(askPartsIn(reply)).toBeUndefined();
	});
});

describe("a labelled line that is under no mark", () => {
	it.each([
		"Options: the first or the second.\n\nHolds up: the notes.",
		"Options: the first or the second.\n\nShall I take the first?",
		`${BLOCK}\n\nDone: both merged.`,
		`${BLOCK}\n\nWaiting: the gate, due 14:00.`,
		"Needs you: nothing\nHolds up: nothing either.",
		"> Needs you: pick one.\n> Holds up: the notes.",
	])("asks nothing and says no part: %j", (reply) => {
		expect(askIn(reply)).toBeUndefined();
		expect(askPartsIn(reply)).toBeUndefined();
	});
});

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "ask-parts-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
	forgetWants();
});

/** A session whose wants are said on a bus, each event listed, and kept in `dir`. */
function session() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const all = createWants(0);
	all.bind(bus);
	const make = () => {
		const wants = keptWants(createOwnWants(all), {
			session: () => "sess-1",
			load: (one) => readKept(one, dir) ?? [],
			taken: (one) => readTaken(one, dir),
			save: (one, kept, taken) => writeKept(one, kept, dir, taken),
		});
		return {
			wants,
			here: hereWants(wants, (kind) => all.stands?.(kind) ?? false),
		};
	};
	const ctx = { sessionManager: { getSessionId: () => "sess-1" } };
	let { here } = make();
	return {
		heard,
		/** A run ends on `text`. */
		ends: (text: string) => here.settled(ctx as never, text),
		/** The session starts again, its wants read from its file. */
		starts: () => {
			all.end("question");
			heard.length = 0;
			({ here } = make());
			here.restore();
		},
	};
}

describe("a run that ends on a mark with its labelled lines", () => {
	// VV0WMB, 16 December: the case that started the wide reading.
	it("lists the ask and rings, each label a bold paragraph of its own under a blank line", () => {
		const { heard, ends } = session();
		const before = Date.now();

		ends(
			[
				"Both build.",
				"Needs you: pick the first or the second.",
				`**Led to it:** ${PARTS.ledTo}`,
				`**Options:** ${PARTS.options}`,
				`**I'd choose:** ${PARTS.recommended}`,
				`**Holds up:** ${PARTS.holdsUp}`,
			].join("\n\n"),
		);

		expect(heard).toHaveLength(1);
		expect(heard[0]).toMatchObject({
			kind: "question",
			said: "pick the first or the second.",
			parts: PARTS,
		});
		// Begun now, under a start nothing has heard of, which is what rings.
		const since = Date.parse((heard[0] as { since: string }).since);
		expect(since).toBeGreaterThanOrEqual(before);
		expect(since).toBeLessThanOrEqual(Date.now());
	});

	it("says the parts beside the line and the whole reply, and keeps them in its file", () => {
		const { heard, ends } = session();
		const reply = `Both build.\n\n${BLOCK}`;

		ends(reply);

		expect(heard).toEqual([
			{
				kind: "question",
				since: expect.any(String),
				said: "pick the first or the second.",
				asked: reply,
				parts: PARTS,
				// It offers no choice and takes his own words (line-ask.ts).
				ask: { choices: [], allowOther: true, raised: expect.any(Number) },
			},
		]);
		expect(readKept("sess-1", dir)?.[0]).toMatchObject({
			said: "pick the first or the second.",
			parts: PARTS,
		});
	});

	it("says no parts for a reply written as before, and keeps none", () => {
		const { heard, ends } = session();

		ends("Both build.\n\nNeeds you: pick the first or the second.");

		expect(heard[0]).not.toHaveProperty("parts");
		expect(readKept("sess-1", dir)?.[0]).not.toHaveProperty("parts");
	});

	it("says nothing anew for the same ask said whole the same way", () => {
		const { heard, ends } = session();

		ends(`Both build.\n\n${BLOCK}`);
		ends(`A peer wrote; nothing changes.\n\n${BLOCK}`);

		expect(heard).toHaveLength(1);
	});

	// The row is the one he has: it keeps its start, so nothing rings,
	// and says what the newest reply says makes it whole.
	it("says the same line again under its first start where a part changed or came", () => {
		const { heard, ends } = session();

		ends("Both build.\n\nNeeds you: pick the first or the second.");
		ends(`A peer wrote.\n\n${BLOCK}`);
		ends(
			`A peer wrote again.\n\n${BLOCK.replace(PARTS.holdsUp, "the release notes and the tag.")}`,
		);

		expect(heard).toHaveLength(3);
		const since = (heard[0] as { since: string }).since;
		expect(heard[1]).toMatchObject({ since, parts: PARTS });
		expect(heard[2]).toMatchObject({
			since,
			parts: { ...PARTS, holdsUp: "the release notes and the tag." },
		});
		expect(readKept("sess-1", dir)?.[0]?.parts?.holdsUp).toBe(
			"the release notes and the tag.",
		);
	});

	it("says none once the same line is said with no part under it", () => {
		const { heard, ends } = session();

		ends(`Both build.\n\n${BLOCK}`);
		ends("A peer wrote.\n\nNeeds you: pick the first or the second.");

		expect(heard).toHaveLength(2);
		expect(heard[1]).not.toHaveProperty("parts");
		expect(readKept("sess-1", dir)?.[0]).not.toHaveProperty("parts");
	});

	it("says each part on one line, cut where it runs long, with no credential in it", () => {
		const { heard, ends } = session();
		const long = "an option and where it leads, ".repeat(40);
		const key = `ghp_${"a1B2".repeat(9)}`;
		const other = `ghp_${"c3D4".repeat(9)}`;

		ends(
			[
				"Needs you: pick the first or the second.",
				`Led to it: the token ${key} ran out.`,
				// Past what the other parts hold, where the wider bound now keeps it.
				`Options: ${"an option, ".repeat(30)}${other} ${long}`,
			].join("\n"),
		);

		const first = heard[0];
		const parts = first?.said === null ? undefined : first?.parts;
		if (parts === undefined) throw new Error("the ask said no parts");
		expect(parts.options?.length).toBeLessThanOrEqual(OPTIONS_CHARS);
		expect(
			parts.options?.length,
			"past what the other parts hold",
		).toBeGreaterThan(PART_CHARS);
		expect(parts.options?.endsWith("\u2026"), "its cut shows").toBe(true);
		expect(parts.ledTo).not.toContain(key);
		expect(JSON.stringify(heard)).not.toContain(other);
		expect(JSON.stringify(readKept("sess-1", dir))).not.toContain(key);
		expect(JSON.stringify(readKept("sess-1", dir))).not.toContain(other);
	});

	it("says a kept ask again with its parts when the session starts", () => {
		const { heard, ends, starts } = session();
		ends(`Both build.\n\n${BLOCK}`);
		const since = (heard[0] as { since: string }).since;

		starts();

		expect(heard).toEqual([
			expect.objectContaining({
				kind: "question",
				since,
				said: "pick the first or the second.",
				parts: PARTS,
			}),
		]);
	});
});
