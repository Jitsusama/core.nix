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
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { pendingWords } from "../../../../extensions/quest-workflow/lifecycle.ts";
import { cellAskedAtBirth } from "../../../../extensions/quest-workflow/sessions/cell-asked-at-birth.ts";
import { installHost } from "../../../../lib/core/session/index.ts";
import { questAddress } from "../../../../lib/mesh/address.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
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

/** Who a hypha's README says asked for it, or nothing where it says none. */
const askerIn = (path: string) =>
	/^asker: "?([^"\n]+)"?$/mu.exec(readFileSync(path, "utf8"))?.[1];

/** The words a start hands a session, which are whoever started pi's. */
const STARTED_WITH = "You are started for one small head.";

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
 * in it by `title` answering its README's path, and the row it raised.
 */
const session = (lines: readonly string[] = [STARTED_WITH]) => {
	onAWorker();
	const { state, act, row } = theirSession(root, lines, true);
	const makes = async (title: string) => {
		const made = succeeded(await act({ action: "create", title }));
		return (made.details as { path: string }).path;
	};
	return { state, act, row, makes };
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

		expect(sealed.message).toContain("concluded anyway");
		expect(state.questStatus).toBe("concluded");
		expect(row(), "a row was raised for a cell's hypha").toBeUndefined();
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
		["the start was counted toward nobody", NOBODYS],
		["it refuses the ask", '{"Err":"not an ask of the worker socket"}'],
		["it names a cell that goes by the person's name", cellAsked("person")],
		["it names a cell that goes by the machine's name", cellAsked("machine")],
		["it names a cell by what is no session's address", cellAsked("ABC")],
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
