/**
 * What each machine is built from, read out of a node's answer to
 * `Machines`: only a machine that says so whole is listed.
 */

import { describe, expect, it } from "vitest";
import { builtFromIn, machinesSocket } from "../../../lib/mesh/built-from.ts";

const COMMIT = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";

/** A node's answer naming `machines`. */
const answer = (machines: readonly unknown[]): string =>
	JSON.stringify({ Ok: { Machines: machines } });

describe("what a node says each machine is built from", () => {
	it("lists a machine that says its commit and when it first ran it, in milliseconds", () => {
		const said = answer([
			{ name: "kestrel", built_from: { commit: COMMIT, since: 1_797_392_934 } },
			{
				name: "osprey",
				starts_under: { commit: COMMIT, since: 1_797_389_937 },
			},
			{ name: "skiff" },
		]);

		expect(builtFromIn(said)).toEqual([
			{ machine: "kestrel", commit: COMMIT, since: 1_797_392_934_000 },
		]);
	});

	it("leaves out a machine whose commit or moment is not shaped as one", () => {
		const said = answer([
			{ name: "kestrel", built_from: { commit: "d3049eb4", since: 1 } },
			{ name: "osprey", built_from: { commit: COMMIT, since: 0 } },
			{ name: "skiff", built_from: { commit: COMMIT, since: "now" } },
			{ name: "tern", built_from: { commit: `${COMMIT} and more`, since: 5 } },
			{ name: "", built_from: { commit: COMMIT, since: 5 } },
			{ built_from: { commit: COMMIT, since: 5 } },
			"kestrel",
		]);

		expect(builtFromIn(said)).toEqual([]);
	});

	it("leaves out a machine a provider made, though it says a build", () => {
		const built = { commit: COMMIT, since: 1_797_392_934 };
		const said = answer([
			{ name: "kestrel", built_from: built, made_by: null },
			{ name: "osprey", built_from: built, made_by: "skiff" },
		]);

		expect(builtFromIn(said).map((one) => one.machine)).toEqual(["kestrel"]);
	});

	it("reads an answer that names no machines, or is none, as nobody saying", () => {
		expect([
			builtFromIn(answer([])),
			builtFromIn(JSON.stringify({ Err: "refused" })),
			builtFromIn("not an answer"),
		]).toEqual([[], [], []]);
	});
});

describe("the socket a machine's node answers at", () => {
	it("is the worker socket where the machine names one, else the node's own", () => {
		const realm = { MYCELIUM_REALM: "tide", XDG_RUNTIME_DIR: "/run/user/7" };

		expect([
			machinesSocket({ ...realm, MYCELIUM_WORKER_SOCKET: "/run/m/w.sock" }),
			machinesSocket(realm),
		]).toEqual(["/run/m/w.sock", "/run/user/7/mycelium/tide.sock"]);
	});
});
