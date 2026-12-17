import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	NODE_TELL_PATIENCE_MS,
	releaseTell,
} from "../../../host/cutover/node-told.ts";
import type { Heard } from "../../../lib/mesh/node.ts";
import { waitingSteers } from "../../../lib/mesh/steer.ts";

const AT = new Date("2026-12-17T21:30:00.000Z");
const SOCKET = "/run/mycelium/work.sock";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "node-told-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** A node that answers each ask as `answers` says, in order, then the last. */
function nodeAnswering(...answers: Heard[]) {
	const asked: { socket: string | undefined; request: unknown; ms: number }[] =
		[];
	const hear = async (
		socket: string | undefined,
		request: unknown,
		ms: number,
	): Promise<Heard> => {
		const answer = answers[Math.min(asked.length, answers.length - 1)];
		asked.push({ socket, request, ms });
		return answer ?? { kind: "unreached" };
	};
	return { asked, hear };
}

const answered = (reply: object): Heard => ({
	kind: "answered",
	line: JSON.stringify(reply),
});

const STEERED = answered({ Ok: { Steered: { machine: "kestrel" } } });

/** What waits in `address`'s inbox, as its session would read it. */
const waiting = async (address: string) =>
	(await waitingSteers(join(root, address))).map(
		({ act, to, from, text, at }) => ({ act, to, from, text, at }),
	);

const MOVE = {
	act: "move",
	to: "pi",
	from: "joel",
	text: "",
	at: AT.toISOString(),
};

describe("releaseTell", () => {
	// A session with no screen of pi's takes a move to plain pi only
	// where its node says it laid the steer, and a node marks only what
	// it delivered itself: so the node is asked to steer, and what it
	// steered is written by nobody else.
	it("asks this machine's node to steer the move as the person's, and writes no inbox itself", async () => {
		const node = nodeAnswering(STEERED);
		const tell = releaseTell(root, SOCKET, node.hear, () => AT);

		expect(await tell("HOPPER"), "the node steered it").toBeUndefined();

		expect(node.asked).toEqual([
			{
				socket: SOCKET,
				request: {
					Steer: {
						address: "HOPPER",
						steer: {
							text: "",
							act: "move",
							to: "pi",
							at: AT.toISOString(),
							from: "joel",
						},
					},
				},
				ms: NODE_TELL_PATIENCE_MS,
			},
		]);
		expect(await waiting("HOPPER"), "the node's to write").toEqual([]);
	});

	it("writes the inbox itself where the node refuses, as from an agent's process, and says why", async () => {
		const refusal =
			"this asks from pi-host.service, an agent's, and an agent can't speak as the person";
		const node = nodeAnswering(answered({ Err: refusal }), STEERED);
		const tell = releaseTell(root, SOCKET, node.hear, () => AT);

		expect(await tell("HOPPER")).toBe(
			`this machine's node didn't steer it: ${refusal}`,
		);
		expect(await waiting("HOPPER")).toEqual([MOVE]);
		// A node may refuse one address and steer another.
		expect(await tell("LOVELACE"), "asked again for the next").toBeUndefined();
		expect(node.asked).toHaveLength(2);
		expect(await waiting("LOVELACE")).toEqual([]);
	});

	it("writes the inbox itself where no node's socket is named, asking nothing", async () => {
		const node = nodeAnswering(STEERED);
		const tell = releaseTell(root, undefined, node.hear, () => AT);

		expect(await tell("HOPPER")).toBe("no mycelium node runs here to lay it");
		expect(node.asked).toEqual([]);
		expect(await waiting("HOPPER")).toEqual([MOVE]);
	});

	it.each([
		[
			"none answers at its socket",
			{ kind: "unreached" } as const,
			`no mycelium node answered at ${SOCKET}`,
		],
		[
			"it took the steer and said nothing",
			{ kind: "silent", hungUp: false } as const,
			`this machine's node took the steer and said nothing within ${NODE_TELL_PATIENCE_MS / 1000} s`,
		],
	])(
		"writes the inbox itself where %s, and waits for that node only once",
		async (_, heard, why) => {
			const node = nodeAnswering(heard);
			const tell = releaseTell(root, SOCKET, node.hear, () => AT);

			expect(await tell("HOPPER")).toBe(why);
			expect(await tell("LOVELACE")).toBe(why);

			expect(node.asked, "the second asks no node").toHaveLength(1);
			expect(await waiting("HOPPER")).toEqual([MOVE]);
			expect(await waiting("LOVELACE")).toEqual([MOVE]);
		},
	);
});
