/**
 * A hypha a cell asked for is held as the person's by the newest line
 * they typed in a session on it only where that line has no finished
 * reply, whether the session is the one that closes it or another:
 * one that has is delivered, and the work is its asker's.
 *
 * A hypha's record names its asker for good, so the closing session's
 * log was read for a line of theirs as it closed, and then the logs
 * of its other sessions, which were read without how each reply
 * ended: any line of their own in one held the close, answered or
 * not (VV0WMB's ruling b20f55a8 cut that to its true part). A
 * session on the hypha whose log is not on this machine can't be
 * read, and what can't be read stays open with no row.
 */

import {
	appendFileSync,
	mkdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import type { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { steerText } from "../../../../extensions/mesh-workflow/steer.ts";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { sessionsDir } from "../../../../lib/internal/paths.ts";
import {
	SPOKE_CARRY,
	START_HANDED,
} from "../../../../lib/internal/session/person-behind.ts";
import {
	ROLLOVER_RECORD,
	sessionFileName,
} from "../../../../lib/internal/session/rollover.ts";
import { sessionAddress } from "../../../../lib/mesh/address.ts";
import { steerFrom } from "../../../../lib/mesh/steer.ts";
import { steerJudged } from "../../../../lib/mesh/steer-vouch.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, refused, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** Why a session says it closes a hypha with something open. */
const WHY = "no longer wanted";

/** Another session on the hypha, by its id. */
const ANOTHER = "0e9a51c2-77aa-4c1d-9d3e-5b6f2a1c8e04";

/** A line the person writes. */
const THEIRS = "and mend the far gate too";

/** The line `words` as a session is given it where the person's page said it. */
function fromTheirPage(words: string): string {
	const raw = JSON.stringify({ text: words, from: "joel" });
	const steer = steerFrom(raw, "1-a.json");
	if (steer === undefined) throw new Error("not a steer");
	const vouch = { surface: "page", at: 1_797_442_000_000, typed: false };
	return steerText(steerJudged(steer, { kind: "vouched", vouch }, raw), {
		busy: false,
	});
}

/** What the harness says to a session under its own header. */
const HARNESS_SAID = automatedText("a peer answered", "the gate is green");

aHomeEachCase("any-session-");

/** The folder each case keeps its hyphae under, made and removed for it. */
const scratch = scratchFolder("any-session-hyphae-");

let root: string;

beforeEach(() => {
	root = scratch();
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	vi.unstubAllEnvs();
});

/**
 * A hypha whose record names a cell as its asker, made and loaded in
 * a session whose own log holds no line of the person's: the verbs
 * asked of that session, the row it raised and the hypha's README.
 */
async function aCellsHypha() {
	const { state, ctx, act, row } = theirSession(root, [], true);
	const made = succeeded(await act({ action: "create", title: "Calm Water" }));
	const readme = (made.details as { path: string }).path;
	writeFileSync(
		readme,
		readFileSync(readme, "utf8").replace(/^id: /mu, "asker: CELL42\nid: "),
	);
	const retire = () =>
		act({ action: "retire", id: state.questId ?? "", reason: WHY });
	/** The id of the session that closes it. */
	const closing = ctx.sessionManager.getSessionId();
	/** Have the log of the session that closes it hold `lines` next. */
	const closingSaid = (lines: readonly (string | Replied)[]) => {
		const log = ctx.sessionManager as SessionManager;
		for (const line of lines) {
			const message =
				typeof line === "string"
					? { role: "user", content: line }
					: {
							role: "assistant",
							stopReason: "stop",
							content: [{ type: "text", text: line.replied }],
						};
			log.appendMessage({
				...message,
				timestamp: Date.now(),
			} as Parameters<SessionManager["appendMessage"]>[0]);
		}
	};
	return { state, act, row, readme, retire, closing, closingSaid };
}

/** Have the README at `readme` list the session `id` among its hypha's. */
function alsoOn(readme: string, id: string = ANOTHER) {
	const kept = readFileSync(readme, "utf8");
	const listed = kept.replace(
		/^sessions:(?: \[\])?\n/mu,
		`sessions:\n  - id: ${id}\n    status: detached\n`,
	);
	expect(listed, "the README lists no sessions to add one to").not.toBe(kept);
	writeFileSync(readme, listed);
}

/**
 * Have the hypha of the README at `readme` list the session `id` as
 * another machine does, in the file it keeps beside the README.
 */
function alsoOnFromAfar(readme: string, id: string = ANOTHER) {
	const beside = join(dirname(readme), "attachments");
	mkdirSync(beside, { recursive: true });
	writeFileSync(
		join(beside, "sessions-from-osprey.json"),
		JSON.stringify({ sessions: [{ id }], gone: [] }),
	);
}

/** Where this machine keeps the log of the session `id`. */
const logOf = (id: string) =>
	join(sessionsDir(), sessionFileName(id, new Date(1_796_763_809_000)));

/** When a kept log's first line was written; each after it a second on. */
const LOGGED_AT = Date.parse("2026-12-17T21:10:00Z");

/** What a session's reply said, as a log's line that is no user's. */
type Replied = { readonly replied: string };

/** A reply that ends asking the person, as a session marks one. */
const ASKED_THEM: Replied = {
	replied: "The gate is red.\n\nNeeds you: which gate to mend first",
};

/**
 * A log's entry holding `content` as a user's message, or as a reply
 * that called no tool where it is what a session replied.
 */
const said = (content: string | Replied, at: number) =>
	`${JSON.stringify({
		type: "message",
		id: `m${at}`,
		timestamp: new Date(LOGGED_AT + at * 1000).toISOString(),
		parentId: at === 0 ? null : `m${at - 1}`,
		message:
			typeof content === "string"
				? { role: "user", content, timestamp: at }
				: {
						role: "assistant",
						stopReason: "stop",
						content: [{ type: "text", text: content.replied }],
						timestamp: at,
					},
	})}\n`;

/**
 * Keep on this machine a log of the session `id` holding `lines`, each
 * its user's or a reply of its own.
 */
function logged(lines: readonly (string | Replied)[], id: string = ANOTHER) {
	const path = logOf(id);
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(
		path,
		`${JSON.stringify({ type: "session", version: 3, id, cwd: root })}\n${lines
			.map(said)
			.join("")}`,
	);
	return path;
}

describe("a cell's hypha the person wrote in another session of", () => {
	it("is held for their word at a retire, which names that session and says their newest line there has no finished reply", async () => {
		const { state, row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		logged([HARNESS_SAID, THEIRS]);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(state.questStatus).not.toBe("retired");
		const told = refused(held).guidance;
		expect(told).toContain(
			"The newest line the person typed in the session of the hypha Calm Water has no finished reply: its run failed, was cut short or never began",
		);
		expect(told).toContain(`that session is ${sessionAddress(ANOTHER)}`);
		expect(row()?.said).toContain("Held for your word");
		expect(row()?.asked).toContain(
			`since the newest line you typed in its session got no finished reply: the session ${sessionAddress(ANOTHER)}`,
		);
	});

	// What is theirs in a cell's session is the line, and it is
	// delivered once the run it began ends on a finished reply.
	it("retires on the session's word where the newest line they typed in the other session had its finished reply", async () => {
		const { state, row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		logged([HARNESS_SAID, THEIRS, { replied: "Mended." }]);

		succeeded(await retire());

		expect(state.questStatus).toBe("retired");
		expect(row(), "a row was raised over a delivered line").toBeUndefined();
	});

	// A reply that called a tool ends no run: the line is read on to
	// the reply that did.
	it("is held where the run their newest line there began called a tool and then failed", async () => {
		const { row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		appendFileSync(
			logged([THEIRS]),
			[
				{
					stopReason: "toolUse",
					content: [{ type: "toolCall", name: "bash" }],
				},
				{ stopReason: "error", content: [] },
			]
				.map((reply) =>
					JSON.stringify({
						type: "message",
						message: { role: "assistant", ...reply },
					}),
				)
				.join("\n"),
		);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.asked).toContain("got no finished reply");
	});

	it("is held for their word at a conclude with an item of its plan unchecked", async () => {
		const { state, act, row, readme } = await aCellsHypha();
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		writeFileSync(
			state.documentPath ?? "",
			"# The plan\n\n## Work\n- [ ] open item\n",
		);
		alsoOn(readme);
		logged([THEIRS]);

		const held = await act({
			action: "conclude",
			id: state.questId ?? "",
			reason: WHY,
		});

		expect(held.ok, "it concluded on the session's word").toBe(false);
		expect(state.questStatus).not.toBe("concluded");
		expect(row()?.asked).toContain("got no finished reply");
	});

	it("is held where the other session is one another machine keeps beside the README", async () => {
		const { row, readme, retire } = await aCellsHypha();
		alsoOnFromAfar(readme);
		logged([THEIRS]);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.asked).toContain("got no finished reply");
	});

	// A session that rolled over is the same session under a new log,
	// which holds none of their words: it is read as the closing
	// session's own is, by the lines typed in it.
	it("retires on the session's word where the other session's log rolled from one they wrote in and holds no line typed since", async () => {
		const { state, row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		appendFileSync(
			logged([HARNESS_SAID]),
			`${JSON.stringify({
				type: "custom",
				customType: ROLLOVER_RECORD,
				data: {
					parentSession: "before.jsonl",
					parentLeaf: "m9",
					carried: { [SPOKE_CARRY]: true },
				},
			})}\n`,
		);

		succeeded(await retire());

		expect(state.questStatus).toBe("retired");
		expect(row(), "a row was raised over a rolled log").toBeUndefined();
	});

	// A log is read a piece at a time, and what a model said is passed
	// over by its bytes: a line of theirs after a long one is still read.
	it("is held by a line of theirs that follows a model's message longer than one read of the log", async () => {
		const { row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		const log = logged([HARNESS_SAID]);
		appendFileSync(
			log,
			`${JSON.stringify({
				type: "message",
				id: "a1",
				message: { role: "assistant", content: "tea ".repeat(400_000) },
			})}\n${said(THEIRS, 2)}`,
		);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.asked).toContain("got no finished reply");
	});

	// A log read once is not read again while it has not grown, so one
	// that grew is.
	it("is held once they write in a session whose log was read before and held no line of theirs", async () => {
		const before = await aCellsHypha();
		alsoOn(before.readme);
		const log = logged([HARNESS_SAID]);
		succeeded(await before.retire());
		const after = await aCellsHypha();
		alsoOn(after.readme);
		appendFileSync(log, said(THEIRS, 1));

		const held = await after.retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(after.row()?.asked).toContain("got no finished reply");
	});

	// With a node to ask of a start, a log that keeps no start says
	// nothing by its first line: it may be the words its start handed it.
	it("is held on a worker machine by a line of theirs after the log's first, and not by its first alone", async () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, join(root, "gone.sock"));
		const { state, row, readme, retire } = await aCellsHypha();
		alsoOnFromAfar(readme);
		const log = logged(["You are started for one small head."]);

		succeeded(await retire());
		expect(state.questStatus).toBe("retired");
		expect(row(), "a row was raised over a start's words").toBeUndefined();

		const again = await aCellsHypha();
		alsoOnFromAfar(again.readme);
		appendFileSync(log, said(THEIRS, 1));

		expect((await again.retire()).ok, "it was retired").toBe(false);
		expect(again.row()?.asked).toContain("got no finished reply");
	});

	// A page proves no key of theirs, so its line lets nothing go in
	// their name: but it may be theirs, and so it holds a close back.
	it("is held by a line their page said in the other session, which may be theirs", async () => {
		const { state, row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		logged([HARNESS_SAID, fromTheirPage(THEIRS)]);

		const held = await retire();

		expect(held.ok, "it was retired over a page's line").toBe(false);
		expect(state.questStatus).not.toBe("retired");
		expect(row()?.asked).toContain("got no finished reply");
	});
});

describe("a cell's hypha with another session the person wrote nothing in", () => {
	it("retires on the session's word, and raises no row", async () => {
		const { state, row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		logged([HARNESS_SAID]);

		succeeded(await retire());

		expect(state.questStatus).toBe("retired");
		expect(row(), "a row was raised for a cell's hypha").toBeUndefined();
	});

	// What a start handed a session is whoever started it's, and the
	// log says which words those were.
	it("retires on the session's word where the other session's one line is what its start handed it", async () => {
		const { state, row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		const handed = "You are started for one small head.";
		appendFileSync(
			logged([]),
			`${JSON.stringify({
				type: "custom",
				customType: START_HANDED,
				data: { first: handed, files: false, later: [] },
			})}\n${said(handed, 0)}`,
		);

		succeeded(await retire());

		expect(state.questStatus).toBe("retired");
		expect(row(), "a row was raised over a start's words").toBeUndefined();
	});

	// The closing session's own log is read as it holds it, and never
	// looked for on disk as another's.
	it("retires on the session's word where the only session its record lists is the one closing it", async () => {
		const { state, row, readme, retire, closing } = await aCellsHypha();
		alsoOn(readme, closing);

		succeeded(await retire());

		expect(state.questStatus).toBe("retired");
		expect(row(), "a row was raised for a cell's hypha").toBeUndefined();
	});

	it("concludes on the session's word once nothing of it is open, whatever the other session's log holds", async () => {
		const { state, act, row, readme } = await aCellsHypha();
		alsoOn(readme);
		logged([THEIRS]);

		succeeded(await act({ action: "conclude", id: state.questId ?? "" }));

		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised with nothing open").toBeUndefined();
	});
});

// What a line of theirs said, an answer or more, is not what holds
// the close of a cell's hypha: whether it had its finished reply is.
describe("a cell's hypha whose other session the person answered", () => {
	it.each(["yes, do it", "no, leave it", "the near one"])(
		"retires on the session's word where their one line there is «%s» to what it asked and had its finished reply, and its Journey says no line left out",
		async (answer) => {
			const { state, row, readme, retire } = await aCellsHypha();
			alsoOn(readme);
			logged([HARNESS_SAID, ASKED_THEM, answer, { replied: "Mended." }]);

			succeeded(await retire());

			expect(state.questStatus).toBe("retired");
			expect(row(), "a row was raised on an answer").toBeUndefined();
			expect(journeyOf(dirname(readme))).not.toContain("left out as answers");
		},
	);

	it("is held on a row by an answer there that has no finished reply, which never shows its words", async () => {
		const { row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		logged([HARNESS_SAID, ASKED_THEM, "the near one"]);

		const held = await retire();

		expect(refused(held).guidance).toContain(
			"The newest line the person typed in the session of the hypha Calm Water has no finished reply",
		);
		expect(row()?.asked).toContain("got no finished reply");
		expect(row()?.asked, "the row shows their words").not.toContain("near");
	});

	it("is held by a plain yes there that no ask stood before and that has no finished reply", async () => {
		const { row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		logged([{ replied: "I could mend the far gate too." }, "yes, do it"]);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.asked).toContain("got no finished reply");
	});

	it("retires on the session's word where their one line in the session that closes it is a plain yes that had its finished reply", async () => {
		const { state, row, retire, closingSaid } = await aCellsHypha();
		closingSaid([ASKED_THEM, "yes", { replied: "Mended." }]);

		succeeded(await retire());

		expect(state.questStatus).toBe("retired");
		expect(row(), "a row was raised on an answer").toBeUndefined();
	});

	// A line of theirs in a session a cell asked for is not their ask of
	// its work: it is delivered once its run ends on a finished reply.
	it("retires on the session's word where a line of theirs in the session that closes it had its finished reply", async () => {
		const { state, row, retire, closingSaid } = await aCellsHypha();
		closingSaid([THEIRS, { replied: "Mended." }]);

		succeeded(await retire());

		expect(state.questStatus).toBe("retired");
		expect(row(), "a row was raised over a delivered line").toBeUndefined();
	});

	it("is held where the newest line they typed in the session that closes it has no finished reply, and says so", async () => {
		const { state, row, retire, closingSaid } = await aCellsHypha();
		closingSaid([THEIRS, { replied: "Mended." }, "and the near one"]);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(state.questStatus).not.toBe("retired");
		expect(refused(held).guidance).toContain(
			"The newest line the person typed in the session of",
		);
		expect(row()?.asked).toContain(
			"since the newest line you typed in its session got no finished reply",
		);
	});

	it("is held by a line of theirs that follows their answer", async () => {
		const { row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		logged([ASKED_THEM, "the near one", { replied: "Mended." }, THEIRS]);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.asked).toContain("got no finished reply");
	});

	it("is held by a line of theirs once the session said nothing needs them", async () => {
		const { row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		logged([ASKED_THEM, { replied: "Needs you: nothing" }, THEIRS]);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.asked).toContain("got no finished reply");
	});
});

// A maybe is no reason to ask them: a row for a log nobody here can
// read rang the person for nothing (VV0WMB's ruling, 17 December).
describe("a cell's hypha with a session whose log is not on this machine", () => {
	it("stays open at a retire with no row, told they may have written in it", async () => {
		const { state, row, readme, retire } = await aCellsHypha();
		alsoOn(readme);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(state.questStatus).not.toBe("retired");
		const told = refused(held).guidance;
		expect(told).toContain("The person may have written in a session of");
		expect(told).not.toContain("The person wrote in the session of");
		expect(told).toContain(
			"So it stays open: no row is raised and nobody is rung, since a maybe is no reason to ask them. Ask a cell on the machine that keeps that session's log to regress it there, where the log can be read; where no such machine can be asked, say what is open to the cell that asked for this work, and rest.",
		);
		expect(row(), "a row was raised on a maybe").toBeUndefined();
	});

	it("stays open with no row where its log is there and can't be read as a log", async () => {
		const { row, readme, retire } = await aCellsHypha();
		alsoOn(readme);
		// In a folder of the store, where a log is found by its name alone.
		const name = sessionFileName(ANOTHER, new Date(1_796_763_809_000));
		mkdirSync(join(sessionsDir(), "--calm--", name), { recursive: true });

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(refused(held).guidance).toContain("may have written in a session");
		expect(row(), "a row was raised on a maybe").toBeUndefined();
	});

	// It may name a session they wrote in, and arrived cut short.
	it("stays open with no row where a file another machine keeps its sessions in can't be read as one", async () => {
		const { row, readme, retire } = await aCellsHypha();
		const beside = join(dirname(readme), "attachments");
		mkdirSync(beside, { recursive: true });
		writeFileSync(join(beside, "sessions-from-osprey.json"), '{"sessions": [{');

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(refused(held).guidance).toContain("may have written in a session");
		expect(row(), "a row was raised on a maybe").toBeUndefined();
	});

	it("is held on a row where another session's log can be read and its newest line of theirs has no finished reply", async () => {
		const { row, readme, retire } = await aCellsHypha();
		alsoOn(readme, "1f0b62d3-88bb-4d2e-8e4f-6c7a3b2d9f15");
		alsoOn(readme);
		logged([THEIRS]);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.asked).toContain("got no finished reply");
	});
});

// A session that closes a hypha by id is none of the hypha's own:
// its own log says nothing of the hypha, and the logs of the sessions
// the hypha's record lists say what they say by any road.
describe("a cell's hypha closed by id from a session that is not on it", () => {
	/**
	 * A cell's hypha whose own session's log is on this machine and
	 * holds no line of the person's, and a retire of it by id asked
	 * of a session that never had it, with the row that session raised.
	 */
	async function closedFromAfar() {
		const { state, readme, closing } = await aCellsHypha();
		logged([HARNESS_SAID], closing);
		const id = state.questId ?? "";
		const { act, row } = theirSession(root, [], true);
		const retire = () => act({ action: "retire", id, reason: WHY });
		const status = () =>
			/^status: "?(\w+)"?$/mu.exec(readFileSync(readme, "utf8"))?.[1];
		return { readme, retire, row, status };
	}

	it("is held for their word where they wrote in a session its record lists", async () => {
		const { readme, retire, row, status } = await closedFromAfar();
		alsoOn(readme);
		logged([THEIRS]);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(status()).toBe("active");
		expect(refused(held).guidance).toContain(
			"The newest line the person typed in the session of",
		);
		expect(row()?.asked).toContain("got no finished reply");
	});

	it("stays open with no row where a session its record lists has no log on this machine", async () => {
		const { readme, retire, row, status } = await closedFromAfar();
		alsoOn(readme);

		const held = await retire();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(status()).toBe("active");
		expect(refused(held).guidance).toContain("may have written in a session");
		expect(row(), "a row was raised on a maybe").toBeUndefined();
	});

	it("retires on the session's word where each session its record lists holds no line of theirs", async () => {
		const { readme, retire, row, status } = await closedFromAfar();
		alsoOn(readme);
		logged([HARNESS_SAID]);

		succeeded(await retire());

		expect(status()).toBe("retired");
		expect(row(), "a row was raised for a cell's hypha").toBeUndefined();
	});
});

describe("a hypha whose record names nobody, closed by id on a worker machine", () => {
	/**
	 * A hypha whose record names nobody, its own session's log on this
	 * machine holding no line of the person's, and a retire of it by
	 * id asked of a session that never had it, on a machine that names
	 * a worker socket: the node there speaks only of the asking
	 * session's start, so none is asked of this hypha's.
	 */
	async function nobodysFromAfar() {
		const { state, ctx, act: makes } = theirSession(root, [], true);
		const made = succeeded(
			await makes({ action: "create", title: "Calm Water" }),
		);
		const readme = (made.details as { path: string }).path;
		logged([HARNESS_SAID], ctx.sessionManager.getSessionId());
		const id = state.questId ?? "";
		vi.stubEnv(WORKER_SOCKET_VARIABLE, join(root, "no-node.sock"));
		const { act, row } = theirSession(root, [], true);
		const retire = () => act({ action: "retire", id, reason: WHY });
		const status = () =>
			/^status: "?(\w+)"?$/mu.exec(readFileSync(readme, "utf8"))?.[1];
		return { readme, retire, row, status };
	}

	it("stays open with no row, and the session is told what to write", async () => {
		const { retire, row, status } = await nobodysFromAfar();

		const told = refused(await retire()).guidance;

		expect(told).toContain("its record names nobody");
		expect(told).toContain("no node was asked whether they asked its start");
		expect(told).toContain("write `asker: ADDRESS`");
		expect(status()).toBe("active");
		expect(row(), "a row rang them over it").toBeUndefined();
	});

	it("is held as one they wrote in where a line of theirs stands in a session its record lists", async () => {
		const { readme, retire, row, status } = await nobodysFromAfar();
		alsoOn(readme);
		// On a worker machine a log's first line may be its start's words.
		logged(["You are started for one small head.", THEIRS]);

		const held = await retire();

		expect(status()).toBe("active");
		expect(refused(held).guidance).toContain(
			"The person wrote in the session of",
		);
		expect(row()?.asked).toContain("since you wrote in its session");
	});

	it("stays open with no row where a session its record lists has no log on this machine", async () => {
		const { readme, retire, row, status } = await nobodysFromAfar();
		alsoOn(readme);

		const told = refused(await retire()).guidance;

		expect(told).toContain("its record names nobody");
		expect(status()).toBe("active");
		expect(row(), "a row rang them over it").toBeUndefined();
	});
});
