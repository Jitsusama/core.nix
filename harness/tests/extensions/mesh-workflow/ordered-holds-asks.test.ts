/**
 * A session that waits on its person for something the machine it
 * would be carried to would not ask again holds its carry, saying so,
 * whoever chose the carry. What a landing says again holds nothing: a
 * question or a `Blocked:` its kept file names, a look, calls held for
 * an absence; nor does a want that only shows the person something.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import {
	type HoldsAt,
	orderedHolds,
} from "../../../extensions/mesh-workflow/peer/ordered-holds.ts";
import {
	type KeptWant,
	keptWantsDir,
	writeKept,
} from "../../../lib/internal/session/kept-wants.ts";
import { SEEN } from "../../../lib/internal/session/wants.ts";
import { createBoard } from "../../../lib/mesh/lease.ts";
import { type Want, wantId } from "../../../lib/mesh/want.ts";

const SESSION = "01a19111-asks";

const ROOM = "skiff";

const SINCE = "2026-12-17T09:00:00.000Z";

const HOUR_MS = 3_600_000;

/** What the hold says of `kinds`, as its node reads it in the refusal. */
const held = (kinds: string, to = ROOM) =>
	`${to} would not ask again what this session waits on the person for (${kinds}), so the carry goes once the person has answered`;

/** An idle session with nothing typed, no messages waiting and no jobs. */
const ctx = {
	hasUI: false,
	isIdle: () => true,
	hasPendingMessages: () => false,
	sessionManager: { getSessionId: () => SESSION },
} as unknown as ExtensionContext;

/** A want as the session's presence says it. */
const want = (
	kind: Want["kind"],
	more: Partial<Omit<Want, "id" | "kind">> = {},
): Want => ({
	id: wantId(kind, SINCE),
	kind,
	since: SINCE,
	said: "Held for your word: merge the change",
	...more,
});

/** The row a guard lays for an act it holds for the person's word. */
const ROW = want("approval", {
	ask: {
		choices: [
			{ value: "yes:0a1b2c3d4e5f", label: "Merge it" },
			{ value: "leave:0a1b2c3d4e5f", label: "Leave it" },
		],
	},
});

/** A look that asks the person to choose, raised as an approval. */
const LOOK = {
	kind: "pr",
	target: "https://example.com/pull/1",
	title: "Which of the two",
};

/** A question as a session's kept file holds one. */
const KEPT: KeptWant = {
	kind: "question",
	said: "Which of the two?",
	since: SINCE,
};

/** What holds an idle session standing so from a carry, after its run. */
function holds(
	at: Partial<Pick<HoldsAt, "wants" | "kept" | "going" | "board">>,
): Promise<string | undefined> {
	const { board, ...rest } = at;
	return orderedHolds(
		{
			ctx,
			events: undefined,
			prompts: 0,
			board: board ?? createBoard(mkdtempSync(join(tmpdir(), "ordered-asks-"))),
			session: SESSION,
			going: { to: ROOM, by: "node@kestrel" },
			...rest,
		},
		true,
	);
}

describe("an ask of the person's no landing says again", () => {
	it("holds the carry of a session a guard's row stands on, saying so", async () => {
		expect(await holds({ wants: [ROW] })).toBe(held("an approval"));
	});

	it("holds a carry the session asked of itself as one its node chose", async () => {
		const said = await holds({
			wants: [ROW],
			going: { to: ROOM, by: "ABC1234", itself: true },
		});

		expect(said).toBe(held("an approval"));
	});

	it("holds a carry an orchestrator ordered", async () => {
		const said = await holds({
			wants: [ROW],
			going: { to: ROOM, by: "ORCH123" },
		});

		expect(said).toBe(held("an approval"));
	});

	it("names no machine where nothing says where the carry goes", async () => {
		const said = await holds({ wants: [ROW], going: undefined });

		expect(said).toBe(held("an approval", "the machine it lands on"));
	});

	it("holds a question its kept file doesn't name", async () => {
		const said = await holds({ wants: [want("question")], kept: () => [] });

		expect(said).toBe(held("a question"));
	});

	it("holds a question whose kept file can't be read", async () => {
		const said = await holds({
			wants: [want("question")],
			kept: () => undefined,
		});

		expect(said).toBe(held("a question"));
	});

	it("holds a question that offers choices over one its file names", async () => {
		const asked = want("question", {
			ask: { choices: [{ value: "a", label: "The first" }] },
		});

		expect(await holds({ wants: [asked], kept: () => [KEPT] })).toBe(
			held("a question"),
		);
	});

	it("holds a question said with its panel, which no file keeps", async () => {
		const said = want("question", {
			ask: { choices: [], allowOther: true },
			panel: { title: "Which of the two", body: ["The first or the second"] },
		});

		expect(await holds({ wants: [said], kept: () => [KEPT] })).toBe(
			held("a question"),
		);
	});

	it("holds a secret ask sent home", async () => {
		const said = await holds({ wants: [want("secret-ask")] });

		expect(said).toBe(held("a secret ask"));
	});

	it("names each kind that holds, and none that doesn't", async () => {
		const said = await holds({
			wants: [want("question"), ROW, want("secret-ask")],
			kept: () => [KEPT],
		});

		expect(said).toBe(held("an approval, a secret ask"));
	});

	it("is named beside whatever else holds the session", async () => {
		const board = createBoard(mkdtempSync(join(tmpdir(), "ordered-asks-")));
		board.hold({
			session: SESSION,
			leases: [
				{
					kind: "heavy",
					subject: "nix-build",
					since: new Date(Date.now() - HOUR_MS).toISOString(),
					until: new Date(Date.now() + HOUR_MS).toISOString(),
				},
			],
		});

		const said = await holds({ wants: [ROW], board });

		expect(said).toContain("heavy on nix-build");
		expect(said).toContain(held("an approval"));
	});
});

describe("what a landing says again", () => {
	it("goes where the session waits on its person for nothing", async () => {
		expect(await holds({ wants: [] })).toBeUndefined();
	});

	it("goes where nothing says what it waits on", async () => {
		expect(await holds({})).toBeUndefined();
	});

	it("goes with a question its kept file names", async () => {
		const said = await holds({
			wants: [want("question", { ask: { choices: [], allowOther: true } })],
			kept: () => [KEPT],
		});

		expect(said).toBeUndefined();
	});

	it("goes with a Blocked its kept file names", async () => {
		const said = await holds({
			wants: [want("blocked")],
			kept: () => [{ ...KEPT, kind: "blocked" }],
		});

		expect(said).toBeUndefined();
	});

	it("holds a Blocked where its file names a question alone", async () => {
		const said = await holds({ wants: [want("blocked")], kept: () => [KEPT] });

		expect(said).toBe(held("a Blocked"));
	});

	it("goes with a look that asks the person to choose", async () => {
		const look = want("approval", {
			ask: {
				choices: [
					{ value: "first", label: "The first" },
					{ value: "second", label: "The second" },
				],
				look: LOOK,
			},
		});

		expect(await holds({ wants: [look] })).toBeUndefined();
	});

	it("goes with calls held until the person is back", async () => {
		const said = await holds({ wants: [want("approval", { held: true })] });

		expect(said).toBeUndefined();
	});

	it("goes with a want that only shows the person something", async () => {
		const shown = want("approval", {
			ask: { choices: [{ value: SEEN, label: "Seen" }] },
		});

		expect(await holds({ wants: [shown] })).toBeUndefined();
	});
});

describe("the session's own kept file, read as its carry reads it", () => {
	afterEach(() => rmSync(keptWantsDir(), { recursive: true, force: true }));

	it("goes with the question the file names", async () => {
		writeKept(SESSION, [KEPT]);

		expect(await holds({ wants: [want("question")] })).toBeUndefined();
	});

	it("holds a question where the session has kept no file", async () => {
		expect(await holds({ wants: [want("question")] })).toBe(held("a question"));
	});

	it("reads no file where no question and no Blocked stands", async () => {
		const read: string[] = [];

		await holds({
			wants: [ROW],
			kept: (session) => {
				read.push(session);
				return [];
			},
		});

		expect(read).toEqual([]);
	});
});
