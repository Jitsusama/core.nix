/**
 * pi-carry shed: an ended hypha's scratch taken away by the account
 * its sessions ran as, where the machine's node couldn't empty it.
 * The script is run as a node runs it, so what it exits with and the
 * last line it prints are held as that node reads them.
 */

import * as disk from "node:fs";
import { hostname } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { machineIn, piCarry } from "./support/carry-machines.ts";

const HYPHA = "QEST-20261203-AAAAAA";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine holding the scratch of a hypha its record says `status` of. */
function machine(status: string) {
	const cache = folder(made, "cache");
	const one = machineIn(made, "skiff", cache);
	const records = join(one.home, "hyphae");
	const root = join(cache, "pi", "agentic-harness.pi", "quest-workspace");
	const scratch = join(root, HYPHA);
	disk.mkdirSync(join(records, HYPHA), { recursive: true });
	disk.writeFileSync(
		join(records, HYPHA, "README.md"),
		`---\nid: ${HYPHA}\nstatus: ${status}\n---\n`,
	);
	disk.mkdirSync(join(scratch, "tmp"), { recursive: true });
	disk.writeFileSync(join(scratch, "tmp", "out.o"), "built\n");
	const env = { ...one.env, PI_QUESTS_ROOT: records };
	return { env, scratch, home: one.home, cache };
}

/** Writes the machine's record of a session of the hypha, closed or not. */
function sessionOf(home: string, session: string, closed: object = {}): void {
	const state = join(home, ".local", "state", "pi", "agentic-harness.pi");
	const registry = join(state, "quest-workflow", "sessions");
	disk.mkdirSync(registry, { recursive: true });
	disk.writeFileSync(
		join(registry, `${session}.json`),
		JSON.stringify({
			sessionId: session,
			instanceId: "i-1",
			cwd: home,
			quest: HYPHA,
			openedAt: "2026-12-03T20:00:00.000Z",
			...closed,
		}),
	);
}

/** Marks the machine as one whose asks have listed a scratch that would go. */
function listedBefore(home: string): void {
	const state = join(home, ".local", "state", "pi", "agentic-harness.pi");
	disk.mkdirSync(join(state, "ended-scratch"), { recursive: true });
	disk.writeFileSync(join(state, "ended-scratch", ".listed"), "");
}

describe("pi-carry shed", () => {
	it("lists at a machine's first ask and exits 1, then takes it and exits 0", async () => {
		const one = machine("concluded");

		const first = await piCarry(one.env, "shed", HYPHA);
		const second = await piCarry(one.env, "shed", HYPHA);

		expect(first.code).toBe(1);
		expect(first.lines).toEqual([
			{ kind: "scratch", path: one.scratch, did: "listed", bytes: 6 },
			{
				kind: "failed",
				why: "No ask on this machine had named an ended hypha's scratch that would go, so this one lists it and takes nothing: ask again and it goes.",
			},
		]);
		expect(second.code).toBe(0);
		expect(second.lines).toEqual([
			{
				kind: "scratch",
				path: one.scratch,
				did: "let go",
				bytes: 6,
				aside: [],
			},
			{ kind: "shed", hypha: HYPHA },
		]);
		expect(disk.existsSync(one.scratch), "it is gone").toBe(false);
	});

	it("exits 1 and takes nothing where the hypha's record doesn't say it ended", async () => {
		const one = machine("active");

		const { code, lines } = await piCarry(one.env, "shed", HYPHA);

		const why = "Its hypha's record here doesn't say it has ended.";
		expect(code).toBe(1);
		expect(lines).toEqual([
			{ kind: "scratch", path: one.scratch, did: "stays", why },
			{ kind: "failed", why },
		]);
		expect(
			disk.existsSync(join(one.scratch, "tmp", "out.o")),
			"it stands",
		).toBe(true);
	});

	it("keeps it for a session of the hypha that may run here, and for none that was closed", async () => {
		const one = machine("retired");
		listedBefore(one.home);
		sessionOf(one.home, "s-closed", {
			closedAt: "2026-12-04T20:00:00.000Z",
			endReason: "quit",
		});
		sessionOf(one.home, "s-open");

		const held = await piCarry(one.env, "shed", HYPHA);
		sessionOf(one.home, "s-open", {
			closedAt: "2026-12-05T20:00:00.000Z",
			endReason: "quit",
		});
		const let_ = await piCarry(one.env, "shed", HYPHA);

		const why = "Session s-open of its hypha runs on this machine, or may.";
		expect(held.code).toBe(1);
		expect(held.lines).toEqual([
			{ kind: "scratch", path: one.scratch, did: "stays", why },
			{ kind: "failed", why },
		]);
		expect(let_.code).toBe(0);
		expect(disk.existsSync(one.scratch), "it is gone").toBe(false);
	});

	it("takes it though a session of the hypha rests here, never closed, its pi gone", async () => {
		const one = machine("concluded");
		listedBefore(one.home);
		// A pi of an earlier boot, or of no boot this machine knows: gone.
		sessionOf(one.home, "s-rests", {
			process: {
				hostId: hostname(),
				pid: 4_194_000,
				startToken: "long ago",
				bootToken: "an earlier boot",
			},
		});

		const { code, lines } = await piCarry(one.env, "shed", HYPHA);

		expect(lines.at(-1)).toEqual({ kind: "shed", hypha: HYPHA });
		expect(code).toBe(0);
		expect(disk.existsSync(one.scratch), "it is gone").toBe(false);
	});

	it("takes the temporary folder apart too, on a machine that names a store for its scratches", async () => {
		const one = machine("concluded");
		listedBefore(one.home);
		const store = join(one.home, "store");
		const scratch = join(store, HYPHA);
		disk.mkdirSync(store);
		disk.renameSync(one.scratch, scratch);
		const pi = join(one.cache, "pi", "agentic-harness.pi");
		const temp = join(pi, "quest-temp", HYPHA);
		disk.mkdirSync(temp, { recursive: true });
		disk.writeFileSync(join(temp, "core"), "dump");
		const env = { ...one.env, PI_QUEST_WORKSPACES: store };

		const { code, lines } = await piCarry(env, "shed", HYPHA);

		expect(lines).toEqual([
			{ kind: "temp", path: temp, did: "let go", bytes: 4 },
			{ kind: "scratch", path: scratch, did: "let go", bytes: 6, aside: [] },
			{ kind: "shed", hypha: HYPHA },
		]);
		expect(code).toBe(0);
		expect(disk.existsSync(temp), "the temporary folder is gone").toBe(false);
	});

	it("exits 64 where it is asked with a path, a flag or more than one id", async () => {
		const one = machine("concluded");
		const how = {
			kind: "failed",
			why: "Say a hypha's id and nothing else: pi-carry shed <hypha>.",
		};

		const asked = [
			["shed"],
			["shed", one.scratch],
			["shed", HYPHA, HYPHA],
			["shed", HYPHA, "--session", "s-1"],
		];
		for (const words of asked) {
			const { code, lines } = await piCarry(one.env, ...words);
			expect(code, words.join(" ")).toBe(64);
			expect(lines, words.join(" ")).toEqual([how]);
		}
		expect(
			disk.existsSync(join(one.scratch, "tmp", "out.o")),
			"it stands",
		).toBe(true);
	});
});
