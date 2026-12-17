/**
 * A session another session started is one the person is behind
 * where its node says its asker said so: the asking session's word,
 * handed on with the start and kept by the node beside its own
 * reading of the hold that asked.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { personBehind } from "../../../../lib/internal/session/person-behind.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";

const HASH = "a".repeat(64);
const AT = 1_796_763_809_000;

/** How the hold that asked stood, as the node that counted it read it. */
const of = { address: "CELL42", at: AT, words: HASH, joined: 0 };

/** What a node answers of a start a cell asked, with `more` over it. */
const answers = (more: object = {}) => ({
	Ok: {
		StartedOwn: {
			held: "hold-7",
			by: "unknown",
			at: AT + 40,
			asked_of: of,
			behind: true,
			...more,
		},
	},
});

/** A session of its own, so no case reads what another kept. */
let sessions = 0;
const session = () => {
	sessions += 1;
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	return { sessionManager: { getSessionId: () => `asked-${sessions}` } };
};

describe("a session whose node says its asker said the person is behind it", () => {
	useStandInNode();
	/** Who is behind a session with an empty log, by the stand-in node. */
	const behind = () =>
		personBehind(session(), {
			branch: [],
			env: { [WORKER_SOCKET_VARIABLE]: join(dir, "worker.sock") },
			args: [],
		});

	// The person asks one session for a review and that session starts
	// another to make it: nobody types in the second, and nobody was
	// joined to the first as it asked.
	it("is one the person is behind, by that cell's word", async () => {
		await node(() => [JSON.stringify(answers())]);

		expect(await behind()).toEqual({
			behind: { by: "start", from: "this machine", cell: "CELL42" },
		});
	});

	// A start that hands its session no seed keeps no hash of one, so
	// its node says how the asking hold stood with no `words`.
	it("is one the person is behind where the asking hold's line keeps no words", async () => {
		const bare = { address: of.address, at: of.at, joined: of.joined };
		await node(() => [JSON.stringify(answers({ asked_of: bare }))]);

		expect(await behind()).toEqual({
			behind: { by: "start", from: "this machine", cell: "CELL42" },
		});
	});

	it("says the machine whose node read the asking hold, where another's did", async () => {
		await node(() => [
			JSON.stringify(answers({ asked_of: { ...of, from: "home" } })),
		]);

		expect(await behind()).toEqual({
			behind: { by: "start", from: "home", cell: "CELL42" },
		});
	});

	it.each([
		["its asker said nothing of who is behind it", { behind: undefined }],
		["the word is said as no yes", { behind: false }],
		["the word is said as text", { behind: "true" }],
		["the node read no hold that asked", { asked_of: undefined }],
		[
			"the hold that asked has no address",
			{ asked_of: { ...of, address: "" } },
		],
		[
			"the hold that asked is named as no cell",
			{ asked_of: { ...of, address: "a cell" } },
		],
		["no second is stamped", { asked_of: { ...of, at: undefined } }],
		["the machine's name holds a space", { asked_of: { ...of, from: "a b" } }],
	])("is nobody's, by its node's own word, where %s", async (_what, more) => {
		await node(() => [JSON.stringify(answers(more))]);

		expect(await behind()).toEqual({ none: { node: "said-none" } });
	});

	it("is nobody's where the start has no person, which its node says", async () => {
		await node(() => [JSON.stringify(answers({ unattended: true }))]);

		expect(await behind()).toEqual({
			none: { node: "said-none", unattended: true },
		});
	});
});
