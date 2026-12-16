/**
 * A line the person's page said is no line of theirs for who is
 * behind a session: it starts the session's turn and reads to the
 * model as their words, and nothing is posted or done in their name
 * on it alone. Every other line of theirs reads as it did.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import { steerText } from "../../../../extensions/mesh-workflow/steer.ts";
import { keptCarry } from "../../../../host/engine/kept-carry.ts";
import {
	APPROVED_ENTRY,
	DISMISSED,
	takenBackOf,
	WITHDRAWN_ENTRY,
} from "../../../../lib/internal/session/approvals.ts";
import { isPersonsOwnText } from "../../../../lib/internal/session/driven.ts";
import {
	personBehind,
	personSpokeAfter,
	personSpokeIn,
	personsNewestLine,
	SPOKE_CARRY,
} from "../../../../lib/internal/session/person-behind.ts";
import type { Entry } from "../../../../lib/internal/session/rollover.ts";
import type { PersonAsked } from "../../../../lib/mesh/started-own.ts";
import { type Steer, steerFrom } from "../../../../lib/mesh/steer.ts";
import { steerJudged, type Vouching } from "../../../../lib/mesh/steer-vouch.ts";

const AT = 1_797_442_000_000;

/** What a node says of a steer it proved came from `surface`, typed or not. */
const vouched = (surface: string | undefined, typed = false): Vouching => ({
	kind: "vouched",
	vouch: { ...(surface === undefined ? {} : { surface }), at: AT, typed },
});

/** A node from before the word, so the steer is read by its file's name. */
const BY_NAME: Vouching = { kind: "older" };

/** The words a session is given for his talk `words`, as its node answered `vouching`. */
function given(words: string, vouching: Vouching, busy = false): string {
	const raw = JSON.stringify({ text: words, from: "joel" });
	const steer: Steer | undefined = steerFrom(raw, "1-a.json");
	if (steer === undefined) throw new Error("not a steer");
	return steerText(steerJudged(steer, vouching, raw), { busy });
}

let entries = 0;
/** A log entry holding `text` as a user's. */
const said = (text: string) => {
	entries += 1;
	return {
		type: "message",
		id: `entry-${entries}`,
		parentId: null,
		timestamp: "2026-12-16T04:19:46.000Z",
		message: { role: "user", content: text },
	};
};

/** A log entry of the session's own, under `customType`. */
const kept = (customType: string, data: unknown) => {
	entries += 1;
	return {
		type: "custom",
		id: `entry-${entries}`,
		parentId: null,
		timestamp: "2026-12-16T04:19:46.000Z",
		customType,
		data,
	};
};

/** The record a rolled log opens with, carrying `carried` across. */
const rolled = (carried: Record<string, unknown>) => ({
	type: "custom",
	customType: "session-rollover",
	data: { parentSession: "/logs/old.jsonl", parentLeaf: "leaf-1", carried },
});

/** A session of its own, so no case reads what another kept. */
let sessions = 0;
const session = () => {
	sessions += 1;
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	return {
		sessionManager: { getSessionId: () => `page-line-${sessions}` },
	};
};

const NODE = { MYCELIUM_WORKER_SOCKET: "/run/node/worker.sock" };
const ASKED: PersonAsked = { at: 1, words: "c".repeat(64), from: "home" };

const WORDS = "approve morgan's change";
const FROM_PAGE = given(WORDS, vouched("page"));

afterEach(() => vi.unstubAllEnvs());

describe("a line the person's page said, in a session's log", () => {
	it("still reads as the person's words, which start its turn", () => {
		expect(FROM_PAGE.endsWith(`\n\n${WORDS}`), FROM_PAGE).toBe(true);
		expect(isPersonsOwnText(FROM_PAGE)).toBe(true);
	});

	it.each([
		["idle", false],
		["read into a run under way", true],
	])("is no line of theirs for who is behind it, %s", (_how, busy) => {
		const log = [said(given(WORDS, vouched("page"), busy))];

		expect(personSpokeIn(log, [])).toBe(false);
		expect(personsNewestLine(log, [], false)).toBeUndefined();
		expect(personSpokeAfter(log, 0, [], false)).toBe(false);
	});

	it("leaves nobody behind a session whose node says nothing of its start", async () => {
		expect(
			await personBehind(session(), {
				branch: [said(FROM_PAGE)],
				env: NODE,
				args: [],
				ask: async () => undefined,
			}),
		).toBeUndefined();
	});

	it("takes nothing from a session its node says they started", async () => {
		expect(
			await personBehind(session(), {
				branch: [said(FROM_PAGE)],
				env: NODE,
				args: [],
				ask: async () => ASKED,
			}),
		).toEqual({ by: "start", from: "home" });
	});

	it("frees no approval they took back", () => {
		const change = "https://example.test/pull/3212";
		const approved = "2026-12-16T08:00:00.000Z";
		const back = "2026-12-16T08:05:00.000Z";
		const log = [
			said("approve it"),
			kept(APPROVED_ENTRY, {
				at: approved,
				ref: "pull 3212 review 77",
				what: "approved",
				approval: { change },
			}),
			kept(WITHDRAWN_ENTRY, { approval: approved, at: back, how: DISMISSED }),
		];

		expect(takenBackOf([...log, said(FROM_PAGE)], change)).toBe(back);
		expect(
			takenBackOf([...log, said("approve it again")], change),
		).toBeUndefined();
	});
});

describe("every other line of the person's, beside one a page said", () => {
	// A line typed at a program of theirs in a terminal window is
	// laid by the node as typed, under that program's surface and
	// never a page's.
	it("is theirs where the node says they typed it at a terminal program of theirs", () => {
		const typed = given(WORDS, vouched("portal", true));

		expect(personSpokeIn([said(typed)], [])).toBe(true);
		expect(personsNewestLine([said(FROM_PAGE), said(typed)], [], false)).toBe(
			typed,
		);
	});

	it("is theirs where the node says their launcher or their own login asked it", () => {
		expect(
			[vouched("launcher"), vouched(undefined)].map((vouching) =>
				personSpokeIn([said(given(WORDS, vouching))], []),
			),
		).toEqual([true, true]);
	});

	it("is theirs where they typed it in the session's own window", () => {
		const log = [said(FROM_PAGE), said(WORDS)];

		expect(personSpokeIn([said(WORDS)], [])).toBe(true);
		expect(personSpokeIn(log, [])).toBe(true);
		expect(personsNewestLine(log, [], false)).toBe(WORDS);
		expect(
			[0, 1, 2].map((place) => personSpokeAfter(log, place, [], false)),
		).toEqual([true, true, false]);
	});

	// Known and kept: a steer read by the name its file claims says no
	// surface, a page's among them where the page's words were sent
	// with none, so it reads as their own line as it did before.
	it("is theirs where no node says which surface asked it", () => {
		expect(personSpokeIn([said(given(WORDS, BY_NAME))], [])).toBe(true);
	});
});

describe("what a roll or a held log carries of a line a page said", () => {
	it("is that the person did not speak, where a page's line is all the log holds of theirs", () => {
		const page = [said(FROM_PAGE)] as unknown as Entry[];
		const typed = [said(FROM_PAGE), said(WORDS)] as unknown as Entry[];

		expect(
			[page, typed].map((log) => keptCarry(log, [])[SPOKE_CARRY]),
		).toEqual([false, true]);
	});

	it("is read by the fresh log as the roll said it", () => {
		const carried = { [SPOKE_CARRY]: personSpokeIn([said(FROM_PAGE)], []) };

		expect(personSpokeIn([rolled(carried)], [])).toBe(false);
		expect(personSpokeIn([rolled(carried), said(WORDS)], [])).toBe(true);
	});
});
