/**
 * The first hypha a session makes names the cell that asked the
 * session's start as its asker, where its node says a cell asked it
 * and may not say the person did.
 *
 * A hypha that names no asker is read as the person's, and one of
 * theirs closes with something open only on their word. A session a
 * cell starts has no hypha loaded as it makes its own first one, so
 * that hypha named nobody: on 16 December five cells on worker
 * machines each held a conclude for the person's word, on hyphae
 * they never asked for.
 *
 * A machine the person sits at has no node to ask, so there the hypha
 * a sprout's start makes names the cell its seed says it came from.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { pendingWords } from "../../../../extensions/quest-workflow/lifecycle.ts";
import { cellAskedAtBirth } from "../../../../extensions/quest-workflow/sessions/cell-asked-at-birth.ts";
import { installHost } from "../../../../lib/core/session/index.ts";
import { questAddress } from "../../../../lib/mesh/address.ts";
import { nodeSaid } from "../../../../lib/mesh/whose-work.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, refused, succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

const AT = 1_796_763_809_000;
const HASH = "a".repeat(64);

/** The person's own ask of a start, as a node says one. */
const PERSONS = { by: "person", at: AT, words: HASH, from: "home" };

/**
 * What a node answers of a kept start the cell `cell` asked, with
 * `more` over it.
 */
const cellAsked = (cell: unknown = "CELL42", more: object = {}) =>
	JSON.stringify({
		Ok: {
			StartedOwn: {
				held: "hold-7",
				by: { cell },
				at: AT + 40,
				asked_of: { address: cell, at: AT, words: HASH, joined: 0 },
				...more,
			},
		},
	});

/** What a node answers of a kept start it counted toward nobody. */
const NOBODYS = JSON.stringify({
	Ok: { StartedOwn: { held: "hold-7", by: "unknown", at: AT + 40 } },
});

/**
 * What a node answers of a kept start it counted toward nobody, whose
 * asking session said the person was behind it.
 */
const BEHIND = JSON.stringify({
	Ok: {
		StartedOwn: {
			held: "hold-7",
			by: "unknown",
			at: AT + 40,
			behind: true,
			asked_of: { address: "CELL42", at: AT, words: HASH, joined: 0 },
		},
	},
});

/** A kept start a node counted toward nobody, which the person asked. */
const ASKED = { held: "hold-7", by: "unknown", at: AT + 40, asked: PERSONS };

/** Who a hypha's README says asked for it, or nothing where it says none. */
const askerIn = (path: string) =>
	/^asker: "?([^"\n]+)"?$/mu.exec(readFileSync(path, "utf8"))?.[1];

/** Why a session says it closes a hypha with something open. */
const WHY = "no longer wanted";

/** The words a start hands a session, which are whoever started pi's. */
const STARTED_WITH = "You are started for one small head.";

/** How a cell's sprout opened a session before its words took a header. */
const SPROUTED =
	'The cell CELL42 sprouted this session from its words: "mend the far gate".';

aHomeEachCase("cell-asked-");
useStandInNode();

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "cell-asked-hyphae-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	seededWith(undefined);
	rmSync(root, { recursive: true, force: true });
	vi.unstubAllEnvs();
});

/** Hand this start the sprout's seed `seed`, as its launch hints hold one. */
function seededWith(seed: object | undefined) {
	const words = pendingWords({} as Parameters<typeof pendingWords>[0]);
	words.hints =
		seed === undefined
			? {}
			: { sprout: JSON.stringify({ v: 1, words: "tea", id: "S1", ...seed }) };
}

/** Name the stand-in node as this session's own. */
const onAWorker = () =>
	vi.stubEnv(WORKER_SOCKET_VARIABLE, join(dir, "worker.sock"));

/**
 * A session on a worker machine whose log holds `lines`, the first
 * the words its start handed it: the verbs asked of it, a hypha made
 * in it by `title` answering its README's path, the row it raised,
 * and a line the person `types` into it.
 */
const session = (lines: readonly string[] = [STARTED_WITH]) => {
	onAWorker();
	const { state, ctx, act, row } = theirSession(root, lines, true);
	const types = (content: string) =>
		(ctx.sessionManager as SessionManager).appendMessage({
			role: "user",
			content,
			timestamp: Date.now(),
		});
	const makes = async (title: string) => {
		const made = succeeded(await act({ action: "create", title }));
		return (made.details as { path: string }).path;
	};
	/** Keep a start that handed nothing, as one made again on the log writes. */
	const startsAgain = () =>
		(ctx.sessionManager as SessionManager).appendCustomEntry(
			"session-start-handed",
			{ files: false, later: [] },
		);
	return { state, act, row, makes, types, startsAgain };
};

/** How many times the stand-in node was asked who asked the start. */
const asks = (heard: Awaited<ReturnType<typeof node>>) =>
	heard.connections.length;

describe("the first hypha made by a session a cell started", () => {
	it("names that cell as its asker", async () => {
		await node(() => [cellAsked()]);

		const readme = await session().makes("Calm Water");

		expect(askerIn(readme)).toBe("CELL42");
	});

	it("names it by the address of its session where the cell has no hypha's, in the letters a presence goes by", async () => {
		await node(() => [cellAsked("7f3a9c2e")]);

		const readme = await session().makes("Calm Water");

		expect(askerIn(readme)).toBe("7F3A9C2E");
	});

	// A log begun before a sprout's words took a header holds its
	// opening bare. Read as a line the person typed, it gave a cell's
	// work to them at birth, before the node was asked who asked.
	it("names that cell where its sprout's opening stands bare as the log's one line, a start kept since", async () => {
		await node(() => [cellAsked()]);
		const { makes, startsAgain } = session([SPROUTED]);
		startsAgain();

		const readme = await makes("Calm Water");

		expect(askerIn(readme)).toBe("CELL42");
	});

	// Behind says whose voice a post may carry, not who asked for the
	// work: the cell that asked holds its delivery on its own hypha.
	it("names the cell also where it said the person was behind it", async () => {
		await node(() => [cellAsked("CELL42", { behind: true })]);

		const readme = await session().makes("Calm Water");

		expect(askerIn(readme)).toBe("CELL42");
	});

	it("names the cell where the node that counted the start says a cell asked it", async () => {
		const asked = { ...PERSONS, by: { cell: "CELL42" } };
		await node(() => [cellAsked("CELL42", { asked })]);

		const readme = await session().makes("Calm Water");

		expect(askerIn(readme)).toBe("CELL42");
	});

	/**
	 * What a node answers of a start it took over a relay and counted
	 * toward nobody: the ask it was handed, `asked`, and the machine
	 * that `relayed` it, where it names one.
	 */
	const relayed = (asked: unknown, relayedFrom?: unknown) =>
		JSON.stringify({
			Ok: {
				StartedOwn: {
					held: "hold-7",
					by: "unknown",
					at: AT + 40,
					asked,
					...(relayedFrom === undefined ? {} : { relayed_from: relayedFrom }),
				},
			},
		});

	/** An ask a cell made on osprey, as the node that took it says it. */
	const OVER = { by: { cell: "CELL42" }, at: AT, words: HASH, from: "osprey" };

	it("names the cell that asked on another machine, where the machine that relayed the start is the one its ask came from", async () => {
		await node(() => [relayed(OVER, "osprey")]);

		const readme = await session().makes("Calm Water");

		expect(askerIn(readme)).toBe("CELL42");
	});

	// As a start the person's own machine relays for a cell says it.
	it("names the cell that asked on another machine also where it said the person was behind it", async () => {
		const of = { address: "CELL42", at: AT, words: HASH, joined: 0 };
		const said = JSON.parse(relayed(OVER, "osprey"));
		Object.assign(said.Ok.StartedOwn, { asked_of: of, behind: true });
		await node(() => [JSON.stringify(said)]);

		const readme = await session().makes("Calm Water");

		expect(askerIn(readme)).toBe("CELL42");
	});

	it("names the cell the start was counted toward before one a relayed ask names", async () => {
		const asked = { ...OVER, by: { cell: "CELL77" } };
		await node(() => [cellAsked("CELL42", { asked, relayed_from: "osprey" })]);

		const readme = await session().makes("Calm Water");

		expect(askerIn(readme)).toBe("CELL42");
	});

	it.each([
		["names no machine that relayed the start", relayed(OVER)],
		["names another machine as the one that relayed it", relayed(OVER, "tern")],
		[
			"names no machine its ask came from",
			relayed({ ...OVER, from: undefined }, "osprey"),
		],
		["names its machines by what is no name", relayed({ ...OVER, from: 7 }, 7)],
		[
			"names the asking cell by what is no session's address",
			relayed({ ...OVER, by: { cell: "ABC" } }, "osprey"),
		],
		[
			"says the person asked over that relay",
			relayed({ ...OVER, by: "person" }, "osprey"),
		],
	])(
		"names no asker where a node that counted the start toward nobody %s",
		async (_why, answer) => {
			await node(() => [answer]);

			const readme = await session().makes("Calm Water");

			expect(askerIn(readme)).toBeUndefined();
		},
	);

	it("concludes on the session's word with an item of its plan unchecked, and raises no row", async () => {
		await node(() => [cellAsked()]);
		const { state, act, row, makes } = session();
		await makes("Calm Water");
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		writeFileSync(
			state.documentPath ?? "",
			"# The plan\n\n## Work\n- [ ] open item\n",
		);

		const sealed = succeeded(
			await act({ action: "conclude", id: state.questId ?? "" }),
		);

		expect(sealed.message).toContain("autolysed anyway");
		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised for a cell's hypha").toBeUndefined();
	});

	it("retires on the session's word once its record is written to name the cell, having raised no row", async () => {
		await node(() => [NOBODYS]);
		const { state, act, row, makes } = session();
		const readme = await makes("Calm Water");
		const asked = { action: "retire", id: state.questId ?? "", reason: WHY };
		const told = refused(await act({ ...asked, action: "retire" })).guidance;
		expect(told).toContain("write `asker: ADDRESS`");
		expect(row(), "a row was raised for one that names nobody").toBeUndefined();
		writeFileSync(
			readme,
			readFileSync(readme, "utf8").replace(/^id: /mu, "asker: CELL42\nid: "),
		);

		succeeded(await act({ ...asked, action: "retire" }));

		expect(askerIn(readme)).toBe("CELL42");
		expect(state.questStatus).toBe("retired");
		expect(row(), "a row stood on over a cell's hypha").toBeUndefined();
	});

	it("retires on the session's word, and raises no row", async () => {
		await node(() => [cellAsked()]);
		const { state, act, row, makes } = session();
		await makes("Calm Water");

		succeeded(
			await act({ action: "retire", id: state.questId ?? "", reason: WHY }),
		);

		expect(state.questStatus).toBe("retired");
		expect(row(), "a row was raised for a cell's hypha").toBeUndefined();
	});
});

// Work the person took up is not closed without them: the hypha's
// record names the cell for good, so the session's log is read as it
// closes, as it was read as the hypha was made.
describe("a cell's hypha whose session the person then wrote in", () => {
	it("is held for their word at a conclude with an item of its plan unchecked, which says their newest line there has no finished reply", async () => {
		await node(() => [cellAsked()]);
		const { state, act, row, makes, types } = session();
		const readme = await makes("Calm Water");
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		writeFileSync(
			state.documentPath ?? "",
			"# The plan\n\n## Work\n- [ ] open item\n",
		);
		types("and mend the far gate too");

		const held = await act({
			action: "conclude",
			id: state.questId ?? "",
			reason: WHY,
		});

		expect(askerIn(readme), "its record still names the cell").toBe("CELL42");
		expect(held.ok, "it concluded on the session's word").toBe(false);
		expect(state.questStatus).not.toBe("concluded");
		const told = refused(held).guidance;
		expect(told).toContain(
			"The newest line the person typed in the session of",
		);
		expect(told).not.toContain("The person asked for");
		expect(row()?.said).toContain("Held for your word");
		expect(row()?.asked).toContain("got no finished reply");
	});

	// The count of such holds reads this line by its case, as it reads
	// the one a session ending itself writes at its first telling
	// (lib/mesh/told-theirs.ts), so the two are one line to the letter.
	it("counts the hold in its Journey once, at the first, in the words a session ending itself is counted by", async () => {
		await node(() => [cellAsked()]);
		const { state, act, makes, types } = session();
		await makes("Calm Water");
		const id = state.questId ?? "";
		types("and mend the far gate too");

		await act({ action: "retire", id, reason: WHY });
		await act({ action: "retire", id, reason: WHY });

		const counted = journeyOf(state.questDir ?? "")
			.split("\n")
			.filter((line) => line.includes("is held for"));
		expect(counted).toHaveLength(1);
		expect(counted[0]).toContain(
			`Its cell ${questAddress(id)} is held for an unanswered line of the person's: «Calm Water».`,
		);
	});

	it("is held for their word at a retire", async () => {
		await node(() => [cellAsked()]);
		const { state, act, row, makes, types } = session();
		await makes("Calm Water");
		types("and mend the far gate too");

		const held = await act({
			action: "retire",
			id: state.questId ?? "",
			reason: WHY,
		});

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(state.questStatus).not.toBe("retired");
		expect(row()?.said).toContain("Held for your word");
	});

	it("concludes on the session's word once nothing of it is open", async () => {
		await node(() => [cellAsked()]);
		const { state, act, row, makes, types } = session();
		await makes("Calm Water");
		types("and mend the far gate too");

		succeeded(await act({ action: "conclude", id: state.questId ?? "" }));

		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised with nothing open").toBeUndefined();
	});
});

// A hypha made before its record named a cell says no asker, and says
// the cell its work split from: also where the person asked the start
// through a cell, so the node is asked of the start as it closes.
describe("a hypha a cell-started session made before its record named an asker", () => {
	/** Make one, its record left naming the cell it split from alone. */
	const madeBefore = async (made: ReturnType<typeof session>) => {
		const readme = await made.makes("Calm Water");
		const kept = readFileSync(readme, "utf8");
		writeFileSync(readme, kept.replace(/^asker: .*\n/mu, ""));
		expect(kept).toMatch(/^split-from: "?CELL42"?$/mu);
		expect(askerIn(readme)).toBeUndefined();
		return made.state.questId ?? "";
	};

	it("retires on the session's word where its node says a cell asked the start, and raises no row", async () => {
		await node(() => [cellAsked()]);
		const made = session();
		const id = await madeBefore(made);

		succeeded(await made.act({ action: "retire", id, reason: WHY }));

		expect(made.state.questStatus).toBe("retired");
		expect(made.row(), "a row was raised").toBeUndefined();
	});

	it("concludes on the session's word with an item of its plan unchecked, and raises no row", async () => {
		await node(() => [cellAsked()]);
		const made = session();
		const id = await madeBefore(made);
		await made.act({ action: "think", kind: "plan", note: "scope" });
		await made.act({ action: "draft", title: "The plan" });
		writeFileSync(
			made.state.documentPath ?? "",
			"# The plan\n\n## Work\n- [ ] open item\n",
		);

		succeeded(await made.act({ action: "conclude", id, reason: WHY }));

		expect(made.state.questStatus).toBe("concluded");
		expect(made.row(), "a row was raised").toBeUndefined();
	});

	it("retires on the session's word on a machine that names no worker socket, where no node can be asked", async () => {
		await node(() => [cellAsked()]);
		// With no node to doubt them, the words a start hands a session
		// read as the person's own, so this one's log holds none.
		const made = session([]);
		const id = await madeBefore(made);
		vi.stubEnv(WORKER_SOCKET_VARIABLE, "");

		succeeded(await made.act({ action: "retire", id, reason: WHY }));

		expect(made.row(), "a row was raised").toBeUndefined();
	});

	it("is held for their word where its node no longer answers, and says no node names a cell", async () => {
		await node(() => [cellAsked()]);
		const made = session();
		const id = await madeBefore(made);
		vi.stubEnv(WORKER_SOCKET_VARIABLE, join(root, "gone.sock"));

		const held = await made.act({ action: "retire", id, reason: WHY });

		expect(refused(held).guidance).toContain("The person may have asked for");
		expect(made.state.questStatus).not.toBe("retired");
		expect(made.row()?.asked).toContain("since you may have asked for it");
		expect(journeyOf(made.state.questDir ?? "")).toContain(
			`Its cell ${questAddress(id)} is held for a split with no cell named by its node: «Calm Water».`,
		);
	});

	// Such a hypha is more likely a cell's than theirs, so the road to
	// that cell is said before the row that rings them.
	it("is told the cell's road before the row's at a conclude that gives no reason, where its node no longer answers", async () => {
		await node(() => [cellAsked()]);
		const made = session();
		const id = await madeBefore(made);
		await made.act({ action: "think", kind: "plan", note: "scope" });
		await made.act({ action: "draft", title: "The plan" });
		writeFileSync(
			made.state.documentPath ?? "",
			"# The plan\n\n## Work\n- [ ] open item\n",
		);
		vi.stubEnv(WORKER_SOCKET_VARIABLE, join(root, "gone.sock"));

		const told = refused(await made.act({ action: "conclude", id })).guidance;

		const cell = told.indexOf(
			"Where a cell asked for this hypha, say to that cell why it should close with that open and leave the hypha open, raising no row.",
		);
		const rings = told.indexOf(
			"raises a row in their launcher, which rings them with what is open and your reason: it is for work they asked for or took up.",
		);
		expect(cell, "the cell's road was not said").toBeGreaterThan(-1);
		expect(rings, "the row's cost came before the cell's road").toBeGreaterThan(
			cell,
		);
		expect(made.row(), "a row was raised with no reason").toBeUndefined();
	});

	it("is held for their word where the newest line the person typed in its session has no finished reply", async () => {
		await node(() => [cellAsked()]);
		const made = session();
		const id = await madeBefore(made);
		made.types("and mend the far gate too");

		const held = await made.act({ action: "retire", id, reason: WHY });

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(made.row()?.asked).toContain("got no finished reply");
	});
});

describe("a hypha made where the person may have asked for it", () => {
	it("names the person where a line of theirs stands in the session, whatever its node says, and asks the node nothing of its asker", async () => {
		const heard = await node(() => [cellAsked()]);

		const readme = await session([STARTED_WITH, "make it so"]).makes(
			"Calm Water",
		);

		expect(askerIn(readme)).toBe("person");
		// The cell it split from is asked of the node all the same.
		expect(asks(heard), "its asker was asked of the node too").toBe(1);
	});

	it("names the hypha its session is on where it has one loaded, and asks the node nothing", async () => {
		const heard = await node(() => [cellAsked()]);
		const { state, makes } = session();
		await makes("Calm Water");
		const first = state.questId ?? "";
		const asked = asks(heard);

		const second = await makes("Still Water");

		expect(askerIn(second)).toBe(questAddress(first));
		expect(asks(heard), "the node was asked again").toBe(asked);
	});

	it.each([
		["the person asked the start", cellAsked("CELL42", { asked: PERSONS })],
		[
			"the person asked a start nobody attends",
			cellAsked("CELL42", { asked: PERSONS, unattended: true }),
		],
		[
			"the person asked the start, in words it can't read whole",
			cellAsked("CELL42", { asked: { by: "person", surface: "a new one" } }),
		],
		[
			"who asked the start, in a shape it can't read",
			cellAsked("CELL42", { asked: "someone", unattended: true }),
		],
	])(
		"names no asker where its node says %s, and is held for their word as before",
		async (_why, answer) => {
			await node(() => [answer]);
			const { state, act, row, makes } = session();

			const readme = await makes("Calm Water");

			expect(askerIn(readme)).toBeUndefined();
			const held = await act({
				action: "retire",
				id: state.questId ?? "",
				reason: "no longer wanted",
			});
			expect(held.ok, "it was retired on the session's word").toBe(false);
			expect(row()?.said).toContain("Held for your word");
		},
	);

	// Nothing shows they asked for it, so a row would ring them over
	// work that isn't theirs: it stays open, and its session is told.
	it.each([
		["the start was counted toward nobody", NOBODYS],
		["it refuses the ask", '{"Err":"not an ask of the worker socket"}'],
		["it names a cell that goes by the person's name", cellAsked("person")],
		["it names a cell that goes by the machine's name", cellAsked("machine")],
		["it names a cell by what is no session's address", cellAsked("ABC")],
	])(
		"names no asker where its node says %s, and its retire stays open, raises no row and is told why",
		async (_why, answer) => {
			await node(() => [answer]);
			const { state, act, row, makes } = session();

			const readme = await makes("Calm Water");

			expect(askerIn(readme)).toBeUndefined();
			const held = await act({
				action: "retire",
				id: state.questId ?? "",
				reason: WHY,
			});
			expect(held.ok, "it was retired on the session's word").toBe(false);
			expect(state.questStatus).not.toBe("retired");
			expect(row(), "a row rang them over it").toBeUndefined();
			const told = refused(held).guidance;
			expect(told).toContain("Nothing shows who asked for");
			expect(told).toContain("write `asker: ADDRESS`");
		},
	);

	it("names no asker where no node answers", async () => {
		const readme = await session().makes("Calm Water");

		expect(askerIn(readme)).toBeUndefined();
	});

	it("names no asker on a machine that names no worker socket, and asks nothing", async () => {
		const heard = await node(() => [cellAsked()]);
		const { act } = theirSession(root, [], true);

		const made = succeeded(await act({ action: "create", title: "Calm" }));

		expect(askerIn((made.details as { path: string }).path)).toBeUndefined();
		expect(asks(heard)).toBe(0);
	});

	// A host's node speaks of the host's own start, and of no
	// conversation's it runs.
	it("names no asker in a conversation a host runs, and asks nothing", async () => {
		onAWorker();
		const heard = await node(() => [cellAsked()]);
		const leave = installHost({} as Parameters<typeof installHost>[0]);

		try {
			expect(await cellAskedAtBirth()).toBeUndefined();
			expect(asks(heard)).toBe(0);
		} finally {
			leave();
		}
	});
});

// A record that names nobody is theirs only by what shows they asked:
// a line of theirs in the session that closes it, or its node's word
// of the start.
describe("a hypha whose record names nobody, as its session closes it on a worker machine", () => {
	/** One made in a session whose node answers `answer`, and its retire. */
	const namesNobody = async (answer: string) => {
		await node(() => [answer]);
		const made = session();
		const readme = await made.makes("Calm Water");
		expect(askerIn(readme)).toBeUndefined();
		const id = made.state.questId ?? "";
		const retires = () => made.act({ action: "retire", id, reason: WHY });
		return { ...made, id, readme, retires };
	};

	it("stays open at a conclude with an item of its plan unchecked, raising no row", async () => {
		const { state, act, row, id } = await namesNobody(NOBODYS);
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		writeFileSync(
			state.documentPath ?? "",
			"# The plan\n\n## Work\n- [ ] open item\n",
		);

		const held = await act({ action: "conclude", id, reason: WHY });

		expect(refused(held).guidance).toContain("autolyse again");
		expect(state.questStatus).not.toBe("concluded");
		expect(row(), "a row rang them over it").toBeUndefined();
	});

	it("is held for their word where a line of theirs stands in its session, which says they wrote in it", async () => {
		const { retires, row, types } = await namesNobody(NOBODYS);
		types("and mend the far gate too");

		const held = await retires();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.said).toContain("Held for your word");
		expect(row()?.asked).toContain("since you wrote in its session");
	});

	it.each([
		["asked its start", JSON.stringify({ Ok: { StartedOwn: ASKED } })],
		["stood behind its start", BEHIND],
	])(
		"is held for their word where its node says they %s",
		async (_why, answer) => {
			const { retires, row } = await namesNobody(answer);

			const held = await retires();

			expect(held.ok, "it was retired on the session's word").toBe(false);
			expect(row()?.said).toContain("Held for your word");
			expect(row()?.asked).toContain("since you asked for this hypha");
		},
	);

	it("lowers a row that stood from before, raised while its record named the person", async () => {
		const { retires, row, readme } = await namesNobody(NOBODYS);
		const nobody = readFileSync(readme, "utf8");
		writeFileSync(readme, nobody.replace(/^id: /mu, "asker: person\nid: "));
		await retires();
		expect(row(), "no row stood to be lowered").toBeDefined();
		writeFileSync(readme, nobody);

		const held = await retires();

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row(), "the row stood on").toBeUndefined();
	});

	it("is held for their word as before on a machine that names no worker socket", async () => {
		const { state, act, row } = theirSession(root, [], true);
		succeeded(await act({ action: "create", title: "Calm Water" }));

		const held = await act({
			action: "retire",
			id: state.questId ?? "",
			reason: WHY,
		});

		expect(held.ok, "it was retired on the session's word").toBe(false);
		expect(row()?.asked).toContain("since you asked for this hypha");
	});

	// A host's node speaks of the host's own start: nothing there shows
	// they asked for a conversation's work.
	it("reads no ask of theirs in a conversation a host runs, and asks its node nothing", async () => {
		onAWorker();
		const heard = await node(() => [cellAsked("CELL42", { asked: PERSONS })]);
		const leave = installHost({} as Parameters<typeof installHost>[0]);

		try {
			const said = await nodeSaid("nobody");
			expect(said, "it read an ask of theirs").toEqual({ cell: false });
			expect(asks(heard)).toBe(0);
		} finally {
			leave();
		}
	});
});

describe("the hypha a sprout's start makes on a machine with no node to ask", () => {
	/** A hypha made by a start whose log holds `lines`, on such a machine. */
	const made = async (lines: readonly string[] = []) => {
		const { state, act, row } = theirSession(root, lines, true);
		const said = succeeded(await act({ action: "create", title: "Calm" }));
		return { state, act, row, readme: (said.details as { path: string }).path };
	};

	it("names the cell its seed says it came from, and retires on the session's word", async () => {
		seededWith({ from: "tern02" });

		const { state, act, row, readme } = await made();

		expect(askerIn(readme)).toBe("TERN02");
		const retired = await act({
			action: "retire",
			id: state.questId ?? "",
			reason: "no longer wanted",
		});
		expect(retired.ok, "it was held for the person's word").toBe(true);
		expect(row(), "a row was raised for a cell's hypha").toBeUndefined();
	});

	it("names the person where a line of theirs stands in the session, whatever its seed says", async () => {
		seededWith({ from: "TERN02" });

		expect(askerIn((await made(["make it so"])).readme)).toBe("person");
		expect(
			askerIn((await made([SPROUTED, "make it so"])).readme),
			"a line typed after its sprout's opening",
		).toBe("person");
	});

	// With no node to doubt it, the opening a cell's sprout left bare
	// read as a line the person typed, and the seed was never read.
	it("names the cell its seed says where its sprout's opening is the one line its log holds", async () => {
		seededWith({ from: "tern02" });

		expect(askerIn((await made([SPROUTED])).readme)).toBe("TERN02");
	});

	it.each([
		["names no cell, as a sprout the person started", {}],
		["names what is no session's address", { from: "ABC" }],
		["names the person as a cell", { from: "person" }],
		["can't be read", { v: 9, from: "TERN02" }],
	])("names no asker where its seed %s", async (_why, seed) => {
		seededWith(seed);

		expect(askerIn((await made()).readme)).toBeUndefined();
	});

	// A worker machine's node alone says who asked: no seed makes a
	// start the person asked a cell's.
	it("names no asker on a worker machine whose node says the person asked, whatever its seed says", async () => {
		seededWith({ from: "TERN02" });
		await node(() => [cellAsked("CELL42", { asked: PERSONS })]);

		expect(askerIn(await session().makes("Calm"))).toBeUndefined();
	});
});
