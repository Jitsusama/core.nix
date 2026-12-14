/**
 * What a session's carry takes out of its handover as it places its
 * own files there, through real git where a tree goes.
 *
 * A handover is its quest's, shared by every session that carries into
 * it, and the share sends whatever lies there. So a carry takes out
 * what its own earlier carry named and it names no more, and the other
 * form of its session file, gzipped or plain, that an earlier carry
 * left, and nothing else: a file under its tree's name that its done
 * file never named could be another carry's.
 */

import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const QUEST = "QEST-20261107-CARRY1";

/** A home and the handover folder its carries go into, made and empty. */
function homeAndHandover() {
	const home = folder(made, "home");
	const into = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	mkdirSync(into, { recursive: true });
	return { home, into };
}

/** A session file of `lines` lines, named `name`, in a folder of its own. */
function sessionFile(name: string, lines = 1): string {
	const file = join(folder(made, "sessions"), name);
	writeFileSync(file, '{"type":"message"}\n'.repeat(lines));
	return file;
}

describe("what a carry takes out of its handover", () => {
	// No done file names the file planted in these two, so only the
	// other form of the one placed can be what takes it out.
	it("drops the gzipped form of its session file once it goes as it is", async () => {
		const { home, into } = homeAndHandover();
		const file = sessionFile("2026-11-07_s-plain.jsonl");
		writeFileSync(join(into, `${basename(file)}.gz`), "an earlier carry's\n");

		await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-plain", cwd: home, file },
			trees: [],
		});

		expect(readdirSync(into).sort()).toEqual([
			"2026-11-07_s-plain.jsonl",
			"s-plain.done.json",
		]);
	});

	it("drops the plain form of its session file once it goes gzipped", async () => {
		const { home, into } = homeAndHandover();
		const file = sessionFile("2026-11-07_s-zipped.jsonl", 500);
		writeFileSync(join(into, basename(file)), "an earlier carry's\n");

		await carryAway({
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-zipped", cwd: home, file },
			trees: [],
			largestFile: 1000,
		});

		expect(readdirSync(into).sort()).toEqual([
			"2026-11-07_s-zipped.jsonl.gz",
			"s-zipped.done.json",
		]);
	});

	it("takes out the session file its earlier carry named, once its file goes by another name", async () => {
		const { home, into } = homeAndHandover();
		const carrying = { exec, into, home, quest: QUEST, trees: [] };
		await carryAway({
			...carrying,
			session: {
				id: "s-name",
				cwd: home,
				file: sessionFile("2026-11-07_s-name.jsonl"),
			},
		});

		await carryAway({
			...carrying,
			session: {
				id: "s-name",
				cwd: home,
				file: sessionFile("2026-11-08_s-name.jsonl"),
			},
		});

		expect(readdirSync(into).sort()).toEqual([
			"2026-11-08_s-name.jsonl",
			"s-name.done.json",
		]);
	});

	// A bundle under its tree's name that its done file never named
	// could be another carry's, and moving it aside would delete it.
	it("leaves a bundle beside its earlier patch that its earlier done file never named", async () => {
		const { home, into } = homeAndHandover();
		const tree = await cloneAt(
			await bareOrigin(made),
			join(home, "src", "app"),
		);
		writeFileSync(join(tree, "README.md"), "changed\n");
		const carrying = {
			exec,
			into,
			home,
			quest: QUEST,
			session: { id: "s-stray", cwd: home },
		};
		const first = await carryAway({ ...carrying, trees: [tree] });
		expect(first.trees, "the first carry took its tree").toEqual([
			expect.objectContaining({ kind: "carried" }),
		]);
		const patch = first.handover.trees[0]?.patch;
		if (patch === undefined) throw new Error("its change went as no patch");
		expect(readdirSync(into), "the first carry left its patch").toContain(
			patch,
		);
		const stray = patch.replace(/\.patch$/, ".bundle");
		writeFileSync(join(into, stray), "never named\n");

		await carryAway({ ...carrying, trees: [] });

		expect(
			readdirSync(into).sort(),
			"its earlier patch is gone and the bundle it never named stays",
		).toEqual([stray, "s-stray.done.json"].sort());
	});
});
