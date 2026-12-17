/**
 * What a session's road asks its machine's node of a line: a line its
 * own terminal gave it is said typed first, every line is asked of
 * once, what comes of it is counted by the line's sum, and a carried
 * line is asked of only on the machine it was typed on.
 */

import { describe, expect, it } from "vitest";
import {
	carriedVouch,
	type NodeDoor,
	typedVouch,
} from "../../../extensions/line-needs-workflow/marks.ts";
import type { Held } from "../../../lib/internal/firings/kept.ts";
import type {
	TypedAnswer,
	TypedSaid,
	WasTypedAnswer,
} from "../../../lib/mesh/typed-mark.ts";

const SESSION = "session-a";
const SHA = "d".repeat(64);
/** The line's name in the machine's count: its keyed sum. */
const REF = "e".repeat(64);
const AT = Date.parse("2026-12-16T18:00:00.000Z");
const NOW = AT + 900;
const MARK = {
	at: NOW,
	session: SESSION,
	machine: "kestrel",
	joined: true,
	fenced: false,
};

/** A node's door that keeps what it was said and asked, in order. */
function door(
	over: { said?: TypedAnswer; answered?: WasTypedAnswer } = {},
): NodeDoor & { heard: unknown[]; counted: Held[] } {
	const heard: unknown[] = [];
	const counted: Held[] = [];
	return {
		heard,
		counted,
		say: async (said: TypedSaid) => {
			heard.push({ Typed: said });
			return over.said ?? { kind: "taken" };
		},
		ask: async (asked) => {
			heard.push({ WasTyped: asked });
			return over.answered ?? { kind: "marked", mark: MARK };
		},
		count: (row) => counted.push(row),
		machine: "kestrel",
		now: () => NOW,
	};
}

const line = (terminal: boolean) => ({
	session: SESSION,
	sha: SHA,
	ref: REF,
	at: AT,
	terminal,
});

describe("the node's word of a line typed to this session", () => {
	it("says a line its terminal gave it typed, as now and never as the line's own time, then asks of it", async () => {
		const node = door();

		const vouch = await typedVouch(line(true), node);

		expect(node.heard).toEqual([
			{ Typed: { session: SESSION, sha: SHA, at: NOW } },
			{ WasTyped: { sha: SHA, session: SESSION } },
		]);
		expect(vouch).toEqual({ kind: "marked", mark: MARK });
	});

	it("never says a line typed that its terminal didn't give it, and still asks", async () => {
		const node = door({ answered: { kind: "unmarked" } });

		const vouch = await typedVouch(line(false), node);

		expect(node.heard).toEqual([{ WasTyped: { sha: SHA, session: SESSION } }]);
		expect(vouch).toEqual({
			kind: "unvouched",
			why: "the node holds no mark of it",
		});
	});

	it("counts a line the node marked as fired, by its keyed sum and never the sum the node is told", async () => {
		const node = door();

		await typedVouch(line(true), node);

		expect(node.counted).toEqual([
			{
				at: "2026-12-16T18:00:00.900Z",
				mechanism: "line-mark",
				fired: 1,
				session: SESSION,
				ref: REF,
			},
		]);
	});

	it("counts one it doesn't vouch for as held and not fired, saying why", async () => {
		const node = door({ answered: { kind: "unmarked" } });

		await typedVouch(line(false), node);

		expect(node.counted).toMatchObject([
			{ mechanism: "line-mark", fired: 0, why: "the node holds no mark of it" },
		]);
	});

	it("says why the node took no `Typed`, where it then holds no mark", async () => {
		const why =
			"process 4711 isn't the pi this node proves owns session-a, so it marks no line typed for it: only that session's own pi says `Typed`, never a command it runs";
		const node = door({
			said: { kind: "refused", why },
			answered: { kind: "unmarked" },
		});

		expect(await typedVouch(line(true), node)).toEqual({
			kind: "unvouched",
			why: `the node refused: ${why}`,
		});
	});

	it("reads a node from before marks as one, at the say or at the ask", async () => {
		const older = {
			kind: "unvouched",
			why: "the node is from before it kept marks",
		};
		expect(
			await typedVouch(
				line(true),
				door({ said: { kind: "older" }, answered: { kind: "older" } }),
			),
		).toEqual(older);
		expect(
			await typedVouch(line(false), door({ answered: { kind: "older" } })),
		).toEqual(older);
	});
});

describe("the node's word of a line a need carried here", () => {
	const carried = {
		session: SESSION,
		sha: SHA,
		at: "2026-12-16T18:00:00.000Z",
		machine: "kestrel",
	};

	it("asks this machine's node of a line typed on this machine, by its sum and its session", async () => {
		const node = door();

		const vouch = await carriedVouch(carried, node);

		expect(node.heard).toEqual([{ WasTyped: { sha: SHA, session: SESSION } }]);
		expect(vouch).toEqual({ kind: "marked", mark: MARK });
	});

	it("asks no node of a line typed on another machine, and says where", async () => {
		const node = door();

		const vouch = await carriedVouch({ ...carried, machine: "osprey" }, node);

		expect(node.heard, "a node asks no other machine").toEqual([]);
		expect(vouch).toEqual({ kind: "elsewhere", machine: "osprey" });
		expect(node.counted, "not asked is no row").toEqual([]);
	});

	it("keeps nothing, a refusal and an older node each as the node not vouching", async () => {
		for (const answered of [
			{ kind: "unmarked" },
			{ kind: "refused", why: "say those two alone" },
			{ kind: "older" },
			{ kind: "unreached" },
		] as const) {
			const vouch = await carriedVouch(carried, door({ answered }));
			expect(vouch.kind, answered.kind).toBe("unvouched");
		}
	});

	it("says a line typed for nobody: a reader only asks", async () => {
		const node = door();

		await carriedVouch(carried, node);

		expect(node.heard).not.toContainEqual(
			expect.objectContaining({ Typed: expect.anything() }),
		);
	});
});
