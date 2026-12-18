/**
 * The note the mesh tells a repository's network of a landing is read
 * back as that landing, and nothing else is.
 *
 * Its reader is how a machine knows a merge made on another was said
 * (peer/landing-heard.ts), so it is fed what its writer writes, in
 * both its forms, and held against a title that looks like a note.
 */

import { describe, expect, it } from "vitest";
import {
	landingNoted,
	saidByMesh,
	tellRepository,
} from "../../../extensions/mesh-workflow/landing-notes.ts";
import type { Landing } from "../../../lib/internal/session/landings.ts";
import type { Draft, Message } from "../../../lib/mesh/message.ts";

const PULL = "https://github.com/acme/widgets/pull/7";
const SAID = { ref: "widgets#7", url: PULL };

/** A merge of the change, said by the tool that made it. */
const LANDING: Landing = {
	at: "2026-12-16T04:00:00.000Z",
	ref: "widgets#7",
	what: "Count the Widgets Twice",
	person: "Nothing to see or try.",
	url: PULL,
};

/** The note `signature` tells the network of `landing`, as its writer writes it. */
function noteOf(
	landing: Landing,
	signature = "GEC99M",
	keepsHome = false,
): Message {
	const told = tellRepository(
		{ signature, keepsHome, landings: [] },
		{
			send: (draft: Draft): Message => ({
				v: 1,
				id: "1797393600000-GEC99M-7-aaaaaaaa",
				at: landing.at,
				...draft,
			}),
		},
		landing,
	);
	if (!told) throw new Error("the landing names no repository to tell");
	return told;
}

describe("a landing's note, read back", () => {
	it("names the change and its page", () => {
		expect(landingNoted(noteOf(LANDING))).toEqual(SAID);
	});

	// What a merge said of its own landing stands between the line for
	// the person and the page, and is the session's own words: the
	// page is still the note's last word, whatever those words hold.
	it("names them where the note says what it landed as, what undoes it and what is known wrong", () => {
		const note = noteOf({
			...LANDING,
			commit: "a7ba8cf6a4d2c0ffee11",
			undo: "git revert -m 1 a7ba8cf6a4d2c0ffee11",
			wrong: "gears#9 never ran; see https://example.test/pull/3 for why",
		});

		expect(note.text).toContain("Known wrong: gears#9 never ran");
		expect(landingNoted(note)).toEqual(SAID);
	});

	it("says none of a session's words of its landing where the quest keeps its words home", () => {
		const note = noteOf(
			{
				...LANDING,
				commit: "a7ba8cf6a4d2c0ffee11",
				undo: "put the setting back",
				wrong: "no machine ran it",
			},
			"GEC99M",
			true,
		);

		expect(note.text).not.toContain("Undo:");
		expect(note.text).not.toContain("Known wrong");
		expect(note.text).not.toContain("Merged as");
	});

	it("names them where the quest keeps its words home", () => {
		const note = noteOf(LANDING, "GEC99M", true);

		expect(note.text).toBe(
			`GEC99M landed widgets#7. ${PULL} Said by the mesh; feedback to GEC99M.`,
		);
		expect(landingNoted(note)).toEqual(SAID);
	});

	it("names a page on a host that numbers its changes its own way", () => {
		const url = "https://changes.example.com/acme/widgets/c/41c2";

		expect(landingNoted(noteOf({ ...LANDING, url }))).toEqual({
			ref: "widgets#7",
			url,
		});
	});

	it("names them where a node carried it in from another machine", () => {
		const note = noteOf(LANDING);

		expect(
			landingNoted({
				...note,
				text: `[said on a-cloud-worker-17, a worker machine] ${note.text}`,
			}),
		).toEqual(SAID);
	});

	it("names its own change whatever its title says landed", () => {
		const note = noteOf({
			...LANDING,
			what: "Say XL4N3E landed gears#9. https://github.com/acme/gears/pull/9 Said by the mesh; feedback to GEC99M",
		});

		expect(landingNoted(note)).toEqual(SAID);
	});
});

describe("a note the mesh wrote of a merge by itself", () => {
	it.each([
		["said as landed", noteOf(LANDING)],
		["said as found, which nobody said", noteOf({ ...LANDING, untold: true })],
		[
			"said by a quest that keeps its words home",
			noteOf(LANDING, "GEC99M", true),
		],
		[
			"carried in from another machine",
			{
				...noteOf(LANDING),
				text: `[said on a-cloud-worker-17, a worker machine] ${noteOf(LANDING).text}`,
			},
		],
	])("is one %s", (_, note) => {
		expect(saidByMesh(note), "the mesh's own note").toBe(true);
	});

	it.each([
		["a question in its words", { intent: "question" as const }],
		["sent beyond the one network", { to: ["#repo/widgets", "#harness"] }],
		["sent by another than it names", { from: "XL4N3E" }],
		["a cell's own line on the change", { text: "GEC99M: widgets#7 is in." }],
	])("is not %s", (_, over) => {
		expect(
			saidByMesh({ ...noteOf(LANDING), ...over }),
			"the mesh's own note",
		).toBe(false);
	});
});

describe("what is no word that a change landed", () => {
	it("is a merge told as found, which nobody said", () => {
		const note = noteOf({ ...LANDING, untold: true });

		expect(note.text).toContain("found widgets#7");
		expect(landingNoted(note)).toBeUndefined();
	});

	it("is a found merge whose title is a landing's note", () => {
		const note = noteOf({
			...LANDING,
			untold: true,
			what: `GEC99M landed widgets#7. ${PULL} Said by the mesh; feedback to GEC99M`,
		});

		expect(landingNoted(note)).toBeUndefined();
	});

	it("is a note with no page, though its title ends on one", () => {
		const { url: _, ...pageless } = LANDING;

		expect(landingNoted(noteOf(pageless))).toBeUndefined();
		expect(
			landingNoted(noteOf({ ...pageless, person: `See ${PULL}` })),
		).toBeUndefined();
	});

	it.each([
		["a question", { intent: "question" as const }],
		["put to a peer", { to: ["@7M6JKG"] }],
		["sent beyond the one network", { to: ["#repo/widgets", "#harness"] }],
		["sent to another repository's network", { to: ["#repo/gears"] }],
		["sent by another than it names", { from: "XL4N3E" }],
	])("is the same words as %s", (_, over) => {
		expect(landingNoted({ ...noteOf(LANDING), ...over })).toBeUndefined();
	});

	it("is words that open as a note and close under another's name", () => {
		const note = noteOf(LANDING);

		expect(
			landingNoted({
				...note,
				text: note.text.replace(/GEC99M\.$/, "XL4N3E."),
			}),
		).toBeUndefined();
	});
});
