/**
 * A carry asked to tell its session something first packs its trees
 * before it asks, and takes the session's file only once that is
 * told: what is told is read while the trees pack, and is in the
 * file that goes.
 */

import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	CarryNotWhole,
	carryAway,
} from "../../../../lib/internal/carry/carry-away.ts";
import { readHandover } from "../../../../lib/internal/carry/handover.ts";
import { stopwatch } from "../../../../lib/internal/carry/timings.ts";
import {
	bareOrigin,
	cloneAhead,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261218-TELLS1";
const BOOM = { code: 128, stdout: "", stderr: "fatal: boom\n" };

/** A home with a clone a commit ahead of its origin, and a session's file. */
async function homeWithTree(session: string) {
	const home = folder(made, "home");
	const at = join(home, "src", "app");
	const tree = await cloneAhead(await bareOrigin(made), at, "tells");
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	const file = join(folder(made, "sessions"), `2026-12-18_${session}.jsonl`);
	writeFileSync(file, `{"type":"session","id":"${session}"}\n`);
	return { home, tree, into, file };
}

describe("a carry asked to tell its session something first", () => {
	it("packs its trees, asks, then takes the file, which holds what was told", async () => {
		const { home, tree, into, file } = await homeWithTree("s-told");
		const did: string[] = [];

		const carried = await carryAway({
			exec: (command, args) => {
				if (args.includes("bundle") && args.includes("create")) {
					did.push("a tree is bundled");
				}
				return exec(command, args);
			},
			into,
			home,
			quest: QUEST,
			session: { id: "s-told", cwd: tree, file },
			trees: [tree],
			watch: stopwatch(Date),
			tellsFirst: async () => {
				did.push("asked");
				appendFileSync(file, '{"type":"custom","text":"what stays"}\n');
			},
		});

		expect(did).toEqual(["a tree is bundled", "asked"]);
		const handover = readHandover(carried.file);
		expect(
			readFileSync(join(into, handover?.sessionFile ?? "-"), "utf8"),
			"the file that goes",
		).toContain('"what stays"');
		const timed = JSON.parse(readFileSync(carried.file, "utf8")).timed;
		expect(
			timed.handover.steps.map((one: { step: string }) => one.step),
		).toEqual(["tree", "session"]);
	});

	it("asks one with no file of its own all the same", async () => {
		const { home, tree, into } = await homeWithTree("s-fileless");
		let asked = 0;

		await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-fileless", cwd: tree },
			trees: [tree],
			tellsFirst: async () => {
				asked += 1;
			},
		});

		expect(asked).toBe(1);
	});

	// What it would tell speaks of a move, and this one doesn't go.
	it("never asks where a tree keeps a whole carry here", async () => {
		const { home, tree, into, file } = await homeWithTree("s-kept");
		let asked = 0;

		await expect(
			carryAway({
				exec: (command, args) =>
					args.includes("rev-list") && args.includes("--count")
						? Promise.resolve(BOOM)
						: exec(command, args),
				into,
				home,
				quest: QUEST,
				session: { id: "s-kept", cwd: tree, file },
				trees: [tree],
				whole: true,
				tellsFirst: async () => {
					asked += 1;
				},
			}),
		).rejects.toBeInstanceOf(CarryNotWhole);

		expect(asked).toBe(0);
	});
});
