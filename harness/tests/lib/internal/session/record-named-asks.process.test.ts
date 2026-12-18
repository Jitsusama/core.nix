/**
 * A held pi's naming where its launcher's own program has to say where
 * a start made again begins, as for a record a carry brought: the
 * question goes to a real program on this process's PATH, off the
 * thread, and the naming follows what it answered.
 */

import {
	chmodSync,
	mkdirSync,
	readFileSync,
	realpathSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { sessionFolderOf } from "../../../../lib/internal/quest/reopening/carried.ts";
import { BEGINS_WHERE_HELD_ENV } from "../../../../lib/internal/reload/begins-held.ts";
import {
	BEGINS_CARRIED_ENV,
	KEEPS_SESSIONS_ENV,
	START_MISSES,
} from "../../../../lib/internal/reload/laid.ts";
import {
	type HeldPi,
	recordNamer,
	type Unnamed,
} from "../../../../lib/internal/session/record-named.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { until } from "../../../support/until.ts";

const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";

const scratch = scratchFolder("record-named-asks-");
let dir: string;
let tree: string;
let record: string;

beforeEach(() => {
	dir = realpathSync(scratch());
	const agent = join(dir, "agent");
	vi.stubEnv("PI_CODING_AGENT_DIR", agent);
	// As a carry lays a record: in the folder pi keeps for the tree it
	// arrived in, beneath the sessions folder a plain start reads.
	tree = join(dir, "a-tree");
	const lies = sessionFolderOf(join(agent, "sessions"), tree);
	mkdirSync(tree);
	mkdirSync(lies, { recursive: true });
	record = join(lies, `2026-12-16_${SESSION}.jsonl`);
	writeFileSync(
		record,
		`${JSON.stringify({ type: "session", id: SESSION, cwd: tree })}\n`,
	);
});
afterEach(() => vi.unstubAllEnvs());

/** Puts a program named pi-carry first on PATH: a shell's lines, `does`. */
function programThat(does: string): void {
	const bin = join(dir, "bin");
	mkdirSync(bin);
	writeFileSync(join(bin, "pi-carry"), `#!/bin/sh\n${does}\n`);
	chmodSync(join(bin, "pi-carry"), 0o755);
	vi.stubEnv("PATH", `${bin}:${process.env.PATH}`);
}

/** A pi a carry brought, on a room whose launcher asks where it begins. */
function carried(): HeldPi {
	return {
		env: {
			[WORKER_SOCKET_VARIABLE]: join(dir, "worker.sock"),
			[KEEPS_SESSIONS_ENV]: "1",
			[BEGINS_CARRIED_ENV]: "1",
			[BEGINS_WHERE_HELD_ENV]: "1",
		},
		pid: process.pid,
		args: ["--model", "kestrel/large"],
		session: SESSION,
		sessionFile: record,
		folder: tree,
	};
}

/** A namer that judges by itself, and what its node heard of it. */
function namer() {
	const heard = {
		named: [] as (readonly string[])[],
		unnamed: [] as Unnamed[],
	};
	const names = recordNamer({
		say: (unnamed) => heard.unnamed.push(unnamed),
		saysAt: join(dir, "no-launcher-file"),
		held: async () => ({ ok: true, command: ["pi", "--session", SESSION] }),
		name: async (_socket, command) => {
			heard.named.push(command);
			return { ok: true, held: "h1" };
		},
	});
	return { names, heard };
}

describe("a carried pi's naming, its launcher's program asked for real", () => {
	it("names it where the program says it begins where its record lies, asked once and off the thread", async () => {
		const asked = join(dir, "asked");
		programThat(`echo "$*" >> '${asked}'\nsleep 2\necho '${tree}'`);
		const { names, heard } = namer();

		// A tick each 50 ms through the whole ask: the longest gap between
		// two says how long the thread was held, wherever in the naming the
		// program is asked, and not only in what runs before its first wait.
		let last = performance.now();
		let held = 0;
		const ticks = setInterval(() => {
			const now = performance.now();
			held = Math.max(held, now - last);
			last = now;
		}, 50);
		try {
			names.runs(carried());
			held = Math.max(held, performance.now() - last);
			await until("it is named", () => heard.named.length === 1, 8_000);
		} finally {
			clearInterval(ticks);
		}

		expect(heard.named).toEqual([
			["pi", "--session", SESSION, "--model", "kestrel/large"],
		]);
		expect(heard.unnamed).toEqual([]);
		expect(readFileSync(asked, "utf8")).toBe(`begins --session ${SESSION}\n`);
		expect(
			held,
			"the thread went on throughout: waited on as a seat waits, it would have been held the program's two seconds",
		).toBeLessThan(1_000);
		// Longer than the wait for its naming, so that wait's own words show.
	}, 12_000);

	it("names none where the program says it begins elsewhere", async () => {
		programThat("echo /trees/another");
		const { names, heard } = namer();

		names.runs(carried());
		await until("it says why", () => heard.unnamed.length === 1, 4_000);

		expect(heard.unnamed).toEqual([
			{ session: SESSION, why: START_MISSES, first: false },
		]);
		expect(heard.named).toEqual([]);
	});
});
