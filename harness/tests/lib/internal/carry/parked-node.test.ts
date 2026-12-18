/**
 * What a parked landing asks of its node over the worker socket: its
 * presence on a connection that stays open, as a pi's does, and each
 * other ask on one of its own, in the words the node takes.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	nodeAsksAt,
	present,
} from "../../../../lib/internal/carry/parked-node.ts";
import { until } from "../../../support/until.ts";
import { dir, node, useStandInNode } from "../../../support/worker-node.ts";

const SESSION = "01a19111-pi-node";
const PRESENCE = { session: SESSION, addresses: ["HU14ZQ"], state: "parked" };

/** The answer a node gives each ask it takes, by the ask's name. */
const TAKEN: Record<string, string> = {
	HeldOwn: JSON.stringify({
		Ok: {
			HeldOwn: {
				id: "hold-7",
				command: ["pi-carry", "arrive"],
				own_session: SESSION,
			},
		},
	}),
	Presence: '{"Ok":"Present"}',
	AgainOwn: '{"Ok":{"Named":{"held":"hold-7"}}}',
	UnnameOwn: '{"Ok":{"Unnamed":{"held":"hold-7"}}}',
	ParkOwn: '{"Ok":"Parked"}',
};

describe("what a parked landing asks of its node", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");

	// Its node alone knows which machine a hold's arrival left and who
	// made the two: it says so by one key, only where it is so.
	it("reads that the machine its hold's session left was made by the one that made this, only where its node says true", async () => {
		const held = (more: Record<string, unknown>) =>
			JSON.stringify({
				Ok: { HeldOwn: { id: "hold-7", command: ["pi-carry"], ...more } },
			});
		const answers = [
			held({ from_made_alike: true }),
			held({}),
			held({ from_made_alike: false }),
			held({ from_made_alike: "true" }),
			held({ left_beside: true }),
		];
		await node(() => [answers.shift() ?? '{"Err":"asked too often"}']);
		const asks = nodeAsksAt(socket());

		expect(await asks.held()).toEqual({
			ok: true,
			command: ["pi-carry"],
			madeAlike: true,
		});
		for (const what of ["left out", "false", "a word", "another key"]) {
			expect(await asks.held(), what).toEqual({
				ok: true,
				command: ["pi-carry"],
			});
		}
	});

	it("says the session's presence and leaves that connection open", async () => {
		const heard = await node((asked) =>
			"Presence" in asked ? ['{"Ok":"Present"}'] : [],
		);

		const answer = await present(socket(), PRESENCE);
		// Long enough for a close, had one come, to be heard.
		await new Promise((turn) => setTimeout(turn, 50));

		expect(answer).toEqual({ ok: true });
		expect(heard.connections.map((on) => on.said)).toEqual([
			[{ Presence: { presence: PRESENCE } }],
		]);
		expect(
			heard.connections[0]?.socket.readableEnded,
			"its node counts the session while the connection that said it holds",
		).toBe(false);
	});

	it("says its node's own words where the presence is refused, and hangs up", async () => {
		const heard = await node(() => [
			'{"Err":"tern: a session living or parked here or elsewhere, so a worker can\'t be it"}',
		]);

		expect(await present(socket(), PRESENCE)).toEqual({
			ok: false,
			why: "tern: a session living or parked here or elsewhere, so a worker can't be it",
		});
		await until(
			"the refused connection closed",
			() => heard.connections[0]?.socket.readableEnded === true,
		);
	});

	it("says what failed where its node hangs up, never answers, or isn't there", async () => {
		const heard = await node((_asked, on) => {
			if (heard.connections.length === 1) on.socket.destroy();
			return [];
		});

		expect(await present(socket(), PRESENCE), "hung up").toEqual({
			ok: false,
			why: "its node hung up without an answer",
		});
		expect(await present(socket(), PRESENCE, 100), "silent").toEqual({
			ok: false,
			why: "its node didn't answer in 0 s",
		});
		expect(
			await present(join(dir, "none.sock"), PRESENCE),
			"no socket",
		).toMatchObject({
			ok: false,
			why: expect.stringContaining("worker socket couldn't be asked"),
		});
	});

	it("lets the presence it said go where the landing doesn't park", async () => {
		const heard = await node((asked) =>
			"Presence" in asked ? ['{"Ok":"Present"}'] : [],
		);
		const asks = nodeAsksAt(socket());
		await asks.present(PRESENCE);

		asks.absent();

		await until(
			"the connection that said it closed, for its pi to say its own",
			() => heard.connections[0]?.socket.readableEnded === true,
		);
	});

	it("makes each other ask on a connection of its own, in the node's own words", async () => {
		const heard = await node((asked) => {
			const [ask = ""] = Object.keys(asked);
			const answer = TAKEN[ask];
			return answer === undefined ? [] : [answer];
		});
		const asks = nodeAsksAt(socket());
		const wakesAt = "2026-12-18T18:00:00.000Z";

		const answers = [
			await asks.held(),
			await asks.present(PRESENCE),
			await asks.name(["pi", "--session", SESSION]),
			await asks.park(wakesAt),
			await asks.park(undefined),
			await asks.unname(),
		];

		expect(answers).toEqual([
			{ ok: true, command: ["pi-carry", "arrive"], ownSession: SESSION },
			{ ok: true },
			{ ok: true, held: "hold-7" },
			{ ok: true },
			{ ok: true },
			{ ok: true, held: "hold-7" },
		]);
		expect(
			heard.connections.map((on) => on.said),
			"the node refuses the naming on the connection a presence was said on",
		).toEqual([
			[{ HeldOwn: {} }],
			[{ Presence: { presence: PRESENCE } }],
			// No sooner than a wake: a hold that parks stays parked until one.
			[{ AgainOwn: { command: ["pi", "--session", SESSION], at_once: false } }],
			[{ ParkOwn: { wakes_at: wakesAt } }],
			[{ ParkOwn: {} }],
			[{ UnnameOwn: {} }],
		]);
	});
});
