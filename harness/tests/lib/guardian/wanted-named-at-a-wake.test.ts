/**
 * A row that holds an act for the person's word stands at a wake
 * under the name its park left, whichever approval of its session
 * the waking process raises first.
 *
 * A session's approvals share one want, named by the start of the
 * first of them raised and told apart by their counts, and the
 * person's daemon knows an ask by that start and its count. A park
 * names each row by both, and their pick names both back. Extensions
 * start in no promised order, so a look laid on disk may be raised
 * before the rows: until 17 December the row then stood under the
 * look's start, the name the park left matched nothing, and the
 * answer that woke the session was taken by nothing. So a row raised
 * again through a start is said under the start its want was kept
 * under, and an ask that stood before it keeps the start it was said
 * under: each ask has one name for as long as it stands.
 */

import { rmSync, statSync, utimesSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import { keptRowsDir } from "../../../lib/guardian/kept-rows.ts";
import {
	answerWanted,
	backForTheirPress,
	forgetWanted,
	noteWanted,
	raiseKeptRows,
	restRows,
	tellHeldThrough,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import {
	type createWants,
	SEEN,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { rowsAt } from "../../support/heard-wants.ts";

const NOON = 1_800_000_000_000;
const MINUTE = 60_000;

/** When the look was laid: half an hour after the act was held. */
const LAID = NOON + 30 * MINUTE;

const SESSION = {
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "s-1" },
} as unknown as ExtensionContext;

/** What the session was told of a pick. */
const heardOfPick: string[] = [];

/** The time a pick is taken at, and a start looks at its rows. */
let clock = NOON + MINUTE;

/** A process's wants, made at the clock's time. */
const rows = () => rowsAt(clock);

type Wants = ReturnType<typeof createWants>;

/** Hold the close of a hypha on a row of `wants`, since noon. */
const holdsClose = (wants: Wants, asks?: string) =>
	noteWanted(SESSION, "seal:conclude:H1", "concluding Calm Water", NOON, {
		yes: "Conclude It",
		leave: "Keep It Open",
		typed: asks !== undefined,
		wants,
		now: () => clock,
		...(asks === undefined ? {} : { asks }),
	});

/** A row as its want says it while it stands. */
type Row = ReturnType<ReturnType<typeof rows>["standing"]>;

/** The id and the count a reader of presences knows `standing` by. */
const nameOf = (standing: Row) => ({
	want: wantId("approval", standing?.since ?? ""),
	raised: standing?.ask?.raised ?? Number.NaN,
});

/**
 * Raise a look of the session on `wants`, dated from when it was
 * laid, as a start raises one that lies on disk: one that asks for a
 * pick, or with `shows` one that asks nothing back. Answers what
 * lowers it.
 */
function looks(wants: Wants, shows = false): () => void {
	const lower: () => void = wants.raise(
		"approval",
		"Look: the room's page",
		new Date(LAID),
		{
			choices: shows
				? [{ value: SEEN, label: "Seen" }]
				: [
						{ value: "go", label: "Merge It" },
						{ value: "wait", label: "Leave It" },
					],
			look: {
				kind: "page",
				target: "https://example.test/tour",
				title: "The room's page",
			},
			take: () => lower(),
		},
	);
	return lower;
}

/**
 * The session parks holding the close on a row, and its process is
 * gone. Answers the row as it stood, which is what the park named.
 */
function parked(): Row {
	const before = rows();
	holdsClose(before.wants);
	const was = before.standing();
	restRows(SESSION, () => {});
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:held-for-the-persons-word")
	];
	clock += 10_000;
	return was;
}

/** The waking process raises what its session's file keeps on `wants`. */
function raisesRows(wants: Wants): void {
	tellHeldThrough(SESSION, (text) => heardOfPick.push(text));
	raiseKeptRows(SESSION, { wants, now: () => clock });
}

beforeEach(() => {
	forgetWanted(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
	heardOfPick.length = 0;
	clock = NOON + MINUTE;
	tellHeldThrough(SESSION, (text) => heardOfPick.push(text));
});

describe("a row held for the person's word, where a look is raised before it at a wake", () => {
	it("stands as the ask the park named, under the start it was kept under and its count", () => {
		const was = parked();
		const { wants, standing } = rows();
		looks(wants);

		raisesRows(wants);

		expect(standing(), "it stood under the look's start").toEqual(was);
		expect(nameOf(standing()).want).toBe(
			wantId("approval", new Date(NOON).toISOString()),
		);
	});

	it("takes the answer that woke its session, which names what the park named", () => {
		const was = parked();
		const { wants } = rows();
		looks(wants);
		raisesRows(wants);

		const taken = wants.answer?.(
			nameOf(was).want,
			{ value: was?.ask?.choices[0]?.value ?? "" },
			nameOf(was).raised,
		);

		expect(taken, "the pick that woke it was taken by nothing").toBe(true);
		expect(yesTo(SESSION, "seal:conclude:H1", clock)).toContain("Conclude It");
		expect(heardOfPick.at(-1)).toContain("do it now");
	});

	it("leaves the look the name it was said under, which comes up again once the row is answered", () => {
		parked();
		const { wants, standing, pick } = rows();
		looks(wants);
		const look = standing();

		raisesRows(wants);
		pick("Keep It Open");

		expect(standing(), "the look came up as another ask").toEqual(look);
		expect(look?.since).toBe(new Date(LAID).toISOString());
	});

	it("takes no answer that names the look's own start while the row stands over it, and lowers neither", () => {
		const was = parked();
		const { wants, standing } = rows();
		looks(wants);
		const look = standing();
		raisesRows(wants);

		const taken = wants.answer?.(
			nameOf(look).want,
			{ value: "go" },
			nameOf(look).raised,
		);

		expect(taken, "an answer to the look was given to the row").toBe(false);
		expect(standing(), "the row was lowered").toEqual(was);
	});

	it("stands over a look that asks nothing back, under the start it was kept under", () => {
		const was = parked();
		const { wants, standing } = rows();
		looks(wants, true);
		const look = standing();

		raisesRows(wants);

		expect(standing(), "it stood under the look's start").toEqual(was);
		expect(look?.since).toBe(new Date(LAID).toISOString());
	});

	it("gives an ask raised after it the start it stands under, kept once the row is answered", () => {
		parked();
		const { wants, standing, pick } = rows();
		looks(wants);
		raisesRows(wants);
		const row = standing();
		clock += MINUTE;
		wants.raise("approval", "Run a command?", new Date(clock), {
			choices: [{ value: "run", label: "Run It" }],
			take: () => {},
		});
		const gate = standing();

		pick("Keep It Open", row);

		expect(gate?.since, "the gate began a start of its own").toBe(row?.since);
		expect(standing(), "the gate's name moved under it").toEqual(gate);
	});

	it("moves nothing where the look was laid at the start the row was kept under", () => {
		const was = parked();
		const { wants, standing } = rows();
		const lower: () => void = wants.raise(
			"approval",
			"Look: the room's page",
			new Date(NOON),
			{ choices: [{ value: "go", label: "Merge It" }], take: () => lower() },
		);
		const look = standing();

		raisesRows(wants);
		const row = standing();
		lower();
		lower();

		expect(row).toEqual(was);
		expect(look?.since).toBe(was?.since);
	});
});

describe("the file a session's rows are kept in, at a start that raises them as they were kept", () => {
	// A file goes once nothing wrote to it in thirty days, and such a
	// start writes nothing: the rows of a session started each week
	// would go a month after they were last answered or raised anew.
	it("is dated from that start, so it goes only where its session has not started for as long", () => {
		parked();
		const file = join(keptRowsDir(), "s-1.json");
		utimesSync(file, NOON / 1000, NOON / 1000);
		const { wants } = rows();

		raisesRows(wants);

		expect(statSync(file).mtimeMs).toBe(clock);
	});
});

describe("a row put back for their press inside a run", () => {
	it("moves no want that stands: it joins it under the start that want has", () => {
		const { wants, standing } = rows();
		holdsClose(wants, "conclude H1");
		const first = standing();
		answerWanted(SESSION, false, { text: "not yet", at: clock }, false);
		clock += MINUTE;
		wants.raise("approval", "Run a command?", new Date(clock), {
			choices: [{ value: "run", label: "Run It" }],
			take: () => {},
		});
		const gate = standing();

		const line = backForTheirPress(SESSION, "seal:conclude:H1");

		expect(line, "no row was put back").toBe("not yet");
		expect(standing()?.since, "the live want took the row's old start").toBe(
			gate?.since,
		);
		expect(gate?.since).not.toBe(first?.since);
	});
});
