/**
 * Which `mycelium` a command runs: the one the machine's node says it
 * runs, read once and again when the node restarts, and the search
 * path's by name, said once in the log, where the node names none.
 */

import { describe, expect, it } from "vitest";
import {
	ASKS_AGAIN_MS,
	type NodeAsked,
	type NodeSight,
	nodesFolder,
	nodesMycelium,
	nothingKnown,
	systemsMycelium,
} from "../../../lib/mesh/nodes-program.ts";

const ROOM = { MYCELIUM_WORKER_SOCKET: "/run/node/worker.sock" };
const BUILD = "/nix/store/abc-mycelium-0.1.0";
const NEWER = "/nix/store/xyz-mycelium-0.1.0";

/** A node's answer to how its take stood, naming the build it runs. */
function stood(path: string | null): NodeAsked {
	return {
		line: JSON.stringify({ Ok: { Stood: { machine: "kestrel", path } } }),
	};
}

/** A machine whose node answers with `answers`, one an ask, and what was asked and said. */
function machine(answers: NodeAsked[], more: Partial<NodeSight> = {}) {
	const seen = {
		asked: [] as { socket: string; request: unknown }[],
		said: [] as string[],
		bound: "first" as string | undefined,
		now: 0,
	};
	const sight: NodeSight = {
		asks: (socket, request) => {
			seen.asked.push({ socket, request: JSON.parse(request) });
			return answers.shift() ?? { failed: "the test gave no more answers" };
		},
		bound: () => seen.bound,
		sealed: (bin) => `${bin}/mycelium`,
		says: (line) => seen.said.push(line),
		now: () => seen.now,
		known: nothingKnown(),
		...more,
	};
	return { seen, sight };
}

describe("the mycelium a command runs", () => {
	it("is the one the node says it runs, by its whole path", () => {
		const { seen, sight } = machine([stood(BUILD)]);

		expect(nodesMycelium(ROOM, sight)).toBe(`${BUILD}/bin/mycelium`);
		expect(seen.asked).toEqual([
			{
				socket: "/run/node/worker.sock",
				request: { Stood: { machine: expect.any(String) } },
			},
		]);
		expect(seen.said).toEqual([]);
	});

	it("asks the node of this machine by the name its record keeps", () => {
		const { seen, sight } = machine([stood(BUILD)]);
		const state = `${import.meta.dirname}/no-such-state`;

		nodesMycelium({ ...ROOM, XDG_STATE_HOME: state }, sight);

		// No record there, so the hostname names it, as every reader has it.
		const [first] = seen.asked;
		expect(first?.request).toEqual({
			Stood: { machine: expect.stringMatching(/^[^.]+$/) },
		});
	});

	it("is read once for every command after", () => {
		const { seen, sight } = machine([stood(BUILD), stood(NEWER)]);

		nodesMycelium(ROOM, sight);
		seen.now += 10 * ASKS_AGAIN_MS;

		expect(nodesMycelium(ROOM, sight)).toBe(`${BUILD}/bin/mycelium`);
		expect(seen.asked).toHaveLength(1);
	});

	it("is read again when the node restarts, which binds its socket anew", () => {
		const { seen, sight } = machine([stood(BUILD), stood(NEWER)]);

		nodesMycelium(ROOM, sight);
		seen.bound = "second";

		expect(nodesMycelium(ROOM, sight)).toBe(`${NEWER}/bin/mycelium`);
		expect(seen.asked).toHaveLength(2);
	});

	it("is the node's own socket's where no worker socket is named", () => {
		const { seen, sight } = machine([stood(BUILD)]);

		nodesMycelium(
			{ MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: "/run/user/7" },
			sight,
		);

		expect(seen.asked.map((one) => one.socket)).toEqual([
			"/run/user/7/mycelium/work.sock",
		]);
	});

	it("is the search path's, asking and saying nothing, where no realm names a node", () => {
		const { seen, sight } = machine([stood(BUILD)]);

		expect(nodesMycelium({ XDG_STATE_HOME: "/nowhere" }, sight)).toBe(
			"mycelium",
		);
		expect(seen.asked).toEqual([]);
		expect(seen.said).toEqual([]);
	});

	it("is the search path's, asking and saying nothing, where nothing is bound", () => {
		const { seen, sight } = machine([stood(BUILD)]);
		seen.bound = undefined;

		expect(nodesMycelium(ROOM, sight)).toBe("mycelium");
		expect(seen.asked).toEqual([]);
		expect(seen.said).toEqual([]);
	});

	it("is the search path's, asking nothing, where the switch is off", () => {
		const { seen, sight } = machine([stood(BUILD)]);

		expect(nodesMycelium({ ...ROOM, PI_NODES_PROGRAM: "off" }, sight)).toBe(
			"mycelium",
		);
		expect(seen.asked).toEqual([]);
		expect(seen.said).toEqual([]);
	});

	it.each([
		[
			"refuses the word, as one from before it does",
			{ line: JSON.stringify({ Err: "unknown variant `Stood`" }) },
			"it refused: unknown variant `Stood`",
		],
		["doesn't answer", { failed: "it didn't answer within 2 s" }, "within 2 s"],
		[
			"runs a program of no build",
			stood(null),
			"lies in no build of its store",
		],
		["answers another ask", { line: '{"Ok":"Parked"}' }, "another ask"],
		["answers no JSON", { line: "ready" }, "no answer of a node's"],
	] as const)(
		"is the search path's where the node %s, said once with why",
		(_what, answer, why) => {
			const { seen, sight } = machine([answer, answer]);

			expect(nodesMycelium(ROOM, sight)).toBe("mycelium");
			expect(nodesMycelium(ROOM, sight)).toBe("mycelium");

			expect(seen.said).toHaveLength(1);
			expect(seen.said[0]).toContain("/run/node/worker.sock");
			expect(seen.said[0]).toContain(why);
			expect(seen.said[0]).toContain("search path");
			expect(seen.asked, "a failed ask isn't made again at once").toHaveLength(
				1,
			);
		},
	);

	it("is the search path's where the build named holds no program root alone can change", () => {
		const { seen, sight } = machine([stood("/home/someone/build")], {
			sealed: () => undefined,
		});

		expect(nodesMycelium(ROOM, sight)).toBe("mycelium");
		expect(seen.said[0]).toContain("/home/someone/build");
		expect(seen.said[0]).toContain("root alone can change");
	});

	it("asks again a node that named none, once a while has passed", () => {
		const { seen, sight } = machine([{ failed: "busy" }, stood(BUILD)]);

		nodesMycelium(ROOM, sight);
		seen.now += ASKS_AGAIN_MS;

		expect(nodesMycelium(ROOM, sight)).toBe(`${BUILD}/bin/mycelium`);
		expect(seen.said).toHaveLength(1);
	});

	it("gives the folder of the node's program for a search path, or none", () => {
		const { sight } = machine([stood(BUILD)]);
		const none = machine([{ failed: "busy" }]);

		expect(nodesFolder(ROOM, sight)).toBe(`${BUILD}/bin`);
		expect(nodesFolder(ROOM, none.sight)).toBeUndefined();
	});
});

describe("the system's own mycelium", () => {
	it("is none where no profile folder holds one", () => {
		expect(
			systemsMycelium([`${import.meta.dirname}/no-such-folder`]),
		).toBeUndefined();
	});
});
