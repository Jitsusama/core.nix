/**
 * The live sessions on a quest beside one: only those the machine says
 * are surely there, and none at rest.
 */

import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Held } from "../../../lib/mesh/node.ts";
import {
	asMachineSays,
	type LivenessAsked,
	nodeReached,
	othersOnQuest,
} from "../../../lib/mesh/on-quest.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { socketFolder } from "../../setup/temp-root.ts";
import { type MarkingNode, markingNode } from "./support/marking-node.ts";

const QUEST = "QEST-20261021-7M6JKG";

function presence(session: string, over: Partial<Presence> = {}): Presence {
	return {
		session,
		addresses: [session.toUpperCase()],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: "2026-12-16T05:00:00.000Z",
		quest: QUEST,
		...over,
	};
}

/** A machine that says each session stands as `standing` names it. */
function machine(standing: Record<string, string> = {}): LivenessAsked & {
	asked: number;
} {
	const asked = {
		asked: 0,
		census: async (everyone: readonly Presence[]) => {
			asked.asked += 1;
			return {
				present: everyone.filter((one) => standing[one.session] !== "gone"),
			};
		},
		liveness: async (one: Presence) => standing[one.session] ?? "present",
	};
	return asked;
}

const self = { session: "self0001", quest: QUEST };

describe("the live sessions on a quest beside one", () => {
	it("are those whose presence names the quest, by address, in order", async () => {
		const others = await othersOnQuest(
			self,
			[
				presence("self0001"),
				presence("tern0001", { machine: "tern" }),
				presence("skiff001"),
				presence("osprey01", { quest: "QEST-20261021-5GV2AH" }),
				presence("kestrel1", { quest: undefined }),
			],
			machine(),
		);

		expect(others).toEqual([
			{ session: "skiff001", addresses: ["SKIFF001"] },
			{ session: "tern0001", addresses: ["TERN0001"], machine: "tern" },
		]);
	});

	it("leave out one that ended, one at rest, one gone and one that can't be told", async () => {
		const others = await othersOnQuest(
			self,
			[
				presence("self0001"),
				presence("ended001", { ended: "2026-12-16T04:00:00.000Z" }),
				presence("rests001", { state: "parked" }),
				presence("gone0001"),
				presence("far00001", { machine: "tern" }),
				presence("here0001"),
			],
			machine({ gone0001: "gone", far00001: "unknown" }),
		);

		expect(others.map((one) => one.session)).toEqual(["here0001"]);
	});

	it("ask the machine nothing where no presence names the quest", async () => {
		const asked = machine();

		const others = await othersOnQuest(
			self,
			[presence("self0001"), presence("osprey01", { quest: undefined })],
			asked,
		);

		expect(others).toEqual([]);
		expect(asked.asked).toBe(0);
	});

	it("name a session only by the addresses no other signs with", async () => {
		const others = await othersOnQuest(
			self,
			[
				presence("self0001", { addresses: ["7M6JKG"] }),
				presence("tern0001", { addresses: ["TERN0001", "7M6JKG"] }),
			],
			machine(),
		);

		expect(others).toEqual([{ session: "tern0001", addresses: ["TERN0001"] }]);
	});
});

/** A node that holds each session as `held` names it, counting its asks. */
function nodeHolding(held: Record<string, Held> | undefined) {
	const node = {
		asked: 0,
		ask: async () => {
			node.asked += 1;
			return held === undefined ? undefined : new Map(Object.entries(held));
		},
	};
	return node;
}

// A worker's presences name no process a reader can judge: each is
// written with its start in ticks alone, so it is read with no owner.
describe("the live sessions on a quest where the machine can't tell a process", () => {
	const beside = [
		presence("self0001"),
		presence("busy0001"),
		presence("idle0001"),
		presence("ended001"),
		presence("unheld01"),
	];

	it("are those of this machine its node holds busy or idle, asked once", async () => {
		const node = nodeHolding({
			busy0001: "busy",
			idle0001: "idle",
			ended001: "ended",
		});

		const others = await othersOnQuest(self, beside, asMachineSays(node.ask));

		expect(others.map((one) => one.session)).toEqual(["busy0001", "idle0001"]);
		expect(node.asked).toBe(1);
	});

	it("are none where no node answers", async () => {
		const others = await othersOnQuest(
			self,
			beside,
			asMachineSays(nodeHolding(undefined).ask),
		);

		expect(others).toEqual([]);
	});

	it("leave out one elsewhere whose machine the node can't reach", async () => {
		const others = await othersOnQuest(
			self,
			[
				presence("self0001"),
				presence("far00001", { machine: "tern" }),
				presence("near0001", { machine: "skiff" }),
			],
			asMachineSays(
				nodeHolding({ far00001: "unreachable", near0001: "idle" }).ask,
			),
		);

		expect(others.map((one) => one.session)).toEqual(["near0001"]);
	});
});

// A worker's session runs as an account apart from its node's, so its
// own runtime folder holds no socket of the node's: the machine names
// the one its node serves for the sessions it runs.
describe("the node a session asks who of its machine runs", () => {
	let root: string;
	let node: MarkingNode | undefined;
	const beside = [presence("self0001"), presence("idle0001")];

	/** A node at `socket` that holds one session beside the asker, idle. */
	const holdingAt = (socket: string) =>
		markingNode(socket, (asked) =>
			asked.ask === "list"
				? JSON.stringify({
						id: asked.id,
						records: [{ id: "idle0001", state: "idle" }],
					})
				: JSON.stringify({ id: asked.id, domain: "node" }),
		);

	beforeEach(() => {
		root = socketFolder("on-quest-");
		mkdirSync(join(root, "mycelium"));
	});

	afterEach(async () => {
		await node?.close();
		node = undefined;
		rmSync(root, { recursive: true, force: true });
	});

	it("is asked at the worker socket where the machine names one", async () => {
		const socket = join(root, "worker.sock");
		node = await holdingAt(socket);

		const others = await othersOnQuest(
			self,
			beside,
			asMachineSays(
				nodeReached({
					MYCELIUM_REALM: "tide",
					XDG_RUNTIME_DIR: root,
					MYCELIUM_WORKER_SOCKET: socket,
				}),
			),
		);

		expect(others.map((one) => one.session)).toEqual(["idle0001"]);
	});

	it("is asked at its own socket where the machine names none", async () => {
		node = await holdingAt(join(root, "mycelium", "tide.sock"));

		const others = await othersOnQuest(
			self,
			beside,
			asMachineSays(
				nodeReached({ MYCELIUM_REALM: "tide", XDG_RUNTIME_DIR: root }),
			),
		);

		expect(others.map((one) => one.session)).toEqual(["idle0001"]);
	});
});
