/**
 * A line the person's page said is no line of theirs for who is
 * behind a session: it starts the session's turn and reads to the
 * model as their words, and nothing is posted or done in their name
 * on it alone. Every other line of theirs reads as it did.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import {
	lateAnswerText,
	lookAnswerText,
	steerText,
} from "../../../../extensions/mesh-workflow/steer.ts";
import { keptCarry } from "../../../../host/engine/kept-carry.ts";
import { automatedText } from "../../../../lib/internal/automated.ts";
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
	personWroteIn,
	SPOKE_CARRY,
	WROTE_CARRY,
} from "../../../../lib/internal/session/person-behind.ts";
import type { Entry } from "../../../../lib/internal/session/rollover.ts";
import type { Look } from "../../../../lib/mesh/looks/looks.ts";
import type { PersonAsked } from "../../../../lib/mesh/started-own.ts";
import { type Steer, steerFrom } from "../../../../lib/mesh/steer.ts";
import {
	steerJudged,
	type Vouching,
} from "../../../../lib/mesh/steer-vouch.ts";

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

/** What a start that handed the session nothing wrote to its log. */
const START = kept("session-start-handed", { files: false, later: [] });

/** A look the person answered by a pick, as its record says it. */
const PICKED = {
	title: "The reply to Sam",
	choices: [{ value: "Posted", label: "Posted" }],
	answer: "Posted",
} as unknown as Look;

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
		expect(isPersonsOwnText(FROM_PAGE), "reads as their words").toBe(true);
	});

	it.each([
		["idle", false],
		["read into a run under way", true],
	])("is no line of theirs for who is behind it, %s", (_how, busy) => {
		const log = [said(given(WORDS, vouched("page"), busy))];

		expect(personSpokeIn(log, []), "they spoke in it").toBe(false);
		expect(personsNewestLine(log, [], false)).toBeUndefined();
		expect(personSpokeAfter(log, 0, [], false), "they spoke after").toBe(false);
	});

	// The log keeps its start, so its first line is read and not
	// doubted as a start's words.
	it("leaves nobody behind a session whose node says nothing of its start", async () => {
		expect(
			await personBehind(session(), {
				branch: [START, said(WORDS)],
				env: NODE,
				args: [],
				ask: async () => ({ none: "nobody" }),
			}),
			"a typed line there is theirs",
		).toEqual({ behind: { by: "line" } });
		expect(
			await personBehind(session(), {
				branch: [START, said(FROM_PAGE)],
				env: NODE,
				args: [],
				ask: async () => ({ none: "nobody" }),
			}),
		).toEqual({ none: { node: "said-none" } });
	});

	it("takes nothing from a session its node says they started", async () => {
		expect(
			await personBehind(session(), {
				branch: [said(FROM_PAGE)],
				env: NODE,
				args: [],
				ask: async () => ({ who: ASKED }),
			}),
		).toEqual({ behind: { by: "start", from: "home" } });
	});

	it("is none either where a page answered a look, on their list or after it left", () => {
		const answers = [lookAnswerText, lateAnswerText];

		expect(
			answers.map((text) =>
				personSpokeIn([said(text(PICKED, "joel", true))], []),
			),
		).toEqual([false, false]);
		expect(
			answers.map((text) => personSpokeIn([said(text(PICKED, "joel"))], [])),
			"an answer from their launcher is theirs, as before",
		).toEqual([true, true]);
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

		expect(personSpokeIn([said(typed)], []), "they spoke in it").toBe(true);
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

		expect(personSpokeIn([said(WORDS)], []), "a typed line alone").toBe(true);
		expect(personSpokeIn(log, []), "a typed line beside a page's").toBe(true);
		expect(personsNewestLine(log, [], false)).toBe(WORDS);
		expect(
			[0, 1, 2].map((place) => personSpokeAfter(log, place, [], false)),
		).toEqual([true, true, false]);
	});

	// Known and kept: a steer read by the name its file claims says no
	// surface, a page's among them where the page's words were sent
	// with none, so it reads as their own line as it did before.
	it("is theirs where no node says which surface asked it", () => {
		expect(
			personSpokeIn([said(given(WORDS, BY_NAME))], []),
			"they spoke in it",
		).toBe(true);
	});
});

describe("what a roll or a held log carries of a line a page said", () => {
	it("is that the person did not speak, where a page's line is all the log holds of theirs", () => {
		const page = [said(FROM_PAGE)] as unknown as Entry[];
		const typed = [said(FROM_PAGE), said(WORDS)] as unknown as Entry[];

		expect([page, typed].map((log) => keptCarry(log, [])[SPOKE_CARRY])).toEqual(
			[false, true],
		);
	});

	// A seal held for their word, and a hypha kept at a quit, read
	// their writing to hold something back, so a page's line still
	// counts there: it may be theirs.
	it("still counts where their writing holds something back for their word", () => {
		const turn = automatedText("background work is reporting", "Done.");

		expect(
			[[said(FROM_PAGE)], [said(WORDS)], [said(turn)], []].map((log) =>
				personWroteIn(log, [], false),
			),
		).toEqual([true, true, false, false]);
	});

	it("is carried so across a roll, and across a second one", () => {
		const page = [said(FROM_PAGE)] as unknown as Entry[];
		const carried = keptCarry(page, []);
		const fresh = [rolled(carried)];
		const again = [rolled(keptCarry(fresh as unknown as Entry[], []))];

		expect(carried).toMatchObject({
			[SPOKE_CARRY]: false,
			[WROTE_CARRY]: true,
		});
		expect([fresh, again].map((log) => personWroteIn(log, [], false))).toEqual([
			true,
			true,
		]);
		expect([fresh, again].map((log) => personSpokeIn(log, []))).toEqual([
			false,
			false,
		]);
		expect(
			keptCarry([said(WORDS)] as unknown as Entry[], []),
			"a log they typed in carries one word, as before",
		).not.toHaveProperty(WROTE_CARRY);
	});

	it("is read by the fresh log as the roll said it", () => {
		const carried = { [SPOKE_CARRY]: personSpokeIn([said(FROM_PAGE)], []) };

		expect(personSpokeIn([rolled(carried)], []), "the rolled log alone").toBe(
			false,
		);
		expect(
			personSpokeIn([rolled(carried), said(WORDS)], []),
			"a line typed after the roll",
		).toBe(true);
	});
});
