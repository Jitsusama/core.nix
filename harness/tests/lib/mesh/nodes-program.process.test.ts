/**
 * The read of a node's program, made for real: a session whose search
 * path names an older mycelium, beside a node that runs a newer one,
 * asks its share of the newer, by one ask of the node's socket made
 * from a process of its own.
 */

import { type ChildProcess, spawn } from "node:child_process";
import {
	chmodSync,
	mkdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { spawnExec } from "../../../lib/core/exec/index.ts";
import { askShare } from "../../../lib/internal/quest/share-asked.ts";
import { socketName } from "../../../lib/internal/socket-name.ts";
import {
	type NodeSight,
	nodesMycelium,
	nothingKnown,
} from "../../../lib/mesh/nodes-program.ts";
import { socketFolder } from "../../setup/temp-root.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";

const QUEST = "QEST-20261212-AB12CD";
const STAND_IN = join(import.meta.dirname, "fixtures/stand-in-node.mts");

const scratch = scratchFolder("nodes-program-");
let sockets = "";
let node: ChildProcess | undefined;
const said: string[] = [];

beforeEach(() => {
	sockets = socketFolder("node-");
	said.length = 0;
	// The tests' setup has no node asked; these ask one of their own.
	vi.stubEnv("PI_NODES_PROGRAM", "");
});
afterEach(() => {
	node?.kill("SIGKILL");
	node = undefined;
	rmSync(sockets, { recursive: true, force: true });
	vi.unstubAllEnvs();
});

/** A build of mycelium in the scratch folder that writes `word` and what it was asked. */
function build(word: string): string {
	const folder = join(scratch(), word);
	mkdirSync(join(folder, "bin"), { recursive: true });
	const program = join(folder, "bin", "mycelium");
	const ran = join(scratch(), "ran");
	const shared = { Ok: { Shared: { quest: QUEST, said: `by the ${word}` } } };
	writeFileSync(
		program,
		`#!/bin/sh\necho "${word} $*" >> '${ran}'\necho '${JSON.stringify(shared)}'\n`,
	);
	chmodSync(program, 0o755);
	return folder;
}

/** Starts a stand-in node at the worker socket that runs `runs`, or one from before the word. */
async function nodeRunning(runs: string | undefined): Promise<string> {
	const socket = join(sockets, "worker.sock");
	node = spawn(
		process.execPath,
		[STAND_IN, socketName(socket), runs ?? "", join(scratch(), "asked")],
		{ stdio: ["ignore", "pipe", "inherit"] },
	);
	await new Promise((ready) => node?.stdout?.once("data", ready));
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", socket);
	return socket;
}

/** What a test's read looks through: a build in the scratch folder counts as root's. */
function sight(): NodeSight {
	return {
		known: nothingKnown(),
		sealed: (bin) => join(bin, "mycelium"),
		says: (line) => said.push(line),
	};
}

describe("a session whose search path names an older mycelium", () => {
	it("asks its share of the one its node runs", async () => {
		const older = build("older");
		const newer = build("newer");
		vi.stubEnv("PATH", `${join(older, "bin")}:${process.env.PATH}`);
		await nodeRunning(newer);
		const seen = sight();

		const asked = await askShare(spawnExec(), QUEST, () =>
			nodesMycelium(process.env, seen),
		);

		expect(asked).toEqual({ kind: "shared", said: "by the newer" });
		expect(readFileSync(join(scratch(), "ran"), "utf8")).toBe(
			`newer share ${QUEST}\n`,
		);
		expect(said).toEqual([]);
	});

	it("asks the node once for every command it runs", async () => {
		const newer = build("newer");
		await nodeRunning(newer);
		const seen = sight();

		const first = nodesMycelium(process.env, seen);
		const second = nodesMycelium(process.env, seen);

		expect([first, second]).toEqual([
			join(newer, "bin", "mycelium"),
			join(newer, "bin", "mycelium"),
		]);
		const asked = readFileSync(join(scratch(), "asked"), "utf8");
		expect(asked.split("\n").filter(Boolean)).toHaveLength(1);
		expect(JSON.parse(asked)).toEqual({
			Stood: { machine: expect.any(String) },
		});
	});

	it("runs the search path's, and says so, beside a node from before the word", async () => {
		const older = build("older");
		vi.stubEnv("PATH", `${join(older, "bin")}:${process.env.PATH}`);
		const socket = await nodeRunning(undefined);
		const seen = sight();

		const asked = await askShare(spawnExec(), QUEST, () =>
			nodesMycelium(process.env, seen),
		);

		expect(asked).toEqual({ kind: "shared", said: "by the older" });
		expect(said).toHaveLength(1);
		expect(said[0]).toContain(socket);
		expect(said[0]).toContain("unknown variant `Stood`");
	});
});
