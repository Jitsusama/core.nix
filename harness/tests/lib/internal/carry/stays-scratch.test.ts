/**
 * What a quest's scratch folder holds that a carry takes nothing of
 * (lib/internal/carry/stays-scratch.ts), listed from real folders.
 */

import { chmodSync, mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { recordOutsideWrites } from "../../../../extensions/quest-workflow/outside-writes.ts";
import { questCommandEnvironment } from "../../../../extensions/quest-workflow/scratch.ts";
import { scratchIn } from "../../../../lib/internal/carry/stays-scratch.ts";
import { folder, removeAll } from "./support/machines.ts";

const QUEST = "QEST-20261210-SCRTCH";

const made: string[] = [];
afterEach(() => removeAll(made));

/** The scratch folder of the quest, in a workspaces folder of its own. */
const scratch = () => join(folder(made, "workspaces"), QUEST);

/** Writes a file at `path` under `at`, making its folders. */
function written(at: string, path: string): void {
	mkdirSync(join(at, path, ".."), { recursive: true });
	writeFileSync(join(at, path), "x\n");
}

describe("what a quest's scratch folder holds that a carry takes nothing of", () => {
	it("names each entry right in it, a folder as one name, the folders first", () => {
		const at = scratch();
		written(at, "zeta/one.txt");
		written(at, "labs/run/out.txt");
		written(at, "labs/run/deeper/more.txt");
		written(at, "notes.md");
		written(at, "mid/one.txt");
		written(at, "alpha/one.txt");

		expect(scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: ["alpha/", "labs/", "mid/", "zeta/", "notes.md"],
			more: 0,
			tmp: 0,
		});
	});

	it("names nothing of its handover, which the quest's share may bring", () => {
		const at = scratch();
		written(at, "handover/HANDOVER.md");
		written(at, "handover/skiff/notes.txt");
		written(at, "notes.md");

		expect(scratchIn(at, QUEST, [])).toMatchObject({
			names: ["notes.md"],
			more: 0,
		});
	});

	it("counts what its tmp holds, less the cache the harness links there", () => {
		const at = scratch();
		written(at, "tmp/findings.md");
		written(at, "tmp/run/log.txt");
		mkdirSync(join(at, "tmp", "jiti"));

		expect(scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: [],
			more: 0,
			tmp: 2,
		});
	});

	// Root reads a folder whatever its mode says.
	it.skipIf(process.getuid?.() === 0)(
		"names its tmp where that can't be listed, since it may hold a session's files",
		() => {
			const at = scratch();
			written(at, "tmp/findings.md");
			written(at, "notes.md");
			chmodSync(join(at, "tmp"), 0o000);
			try {
				expect(scratchIn(at, QUEST, [])).toMatchObject({
					names: ["tmp/", "notes.md"],
					tmp: 0,
				});
			} finally {
				chmodSync(join(at, "tmp"), 0o755);
			}
		},
	);

	it("says nothing of a scratch as the harness's own writers leave it", () => {
		const workspaces = folder(made, "workspaces");
		const env = questCommandEnvironment(
			workspaces,
			QUEST,
			folder(made, "links"),
		);
		mkdirSync(env?.GOCACHE ?? "", { recursive: true });
		mkdirSync(env?.GOMODCACHE ?? "", { recursive: true });
		recordOutsideWrites(workspaces, QUEST, ["/elsewhere/written.txt"]);
		const at = join(workspaces, QUEST);
		written(at, "arrivals/s-one.json");
		written(at, "outbox.from-tern/runs.jsonl");
		written(at, "handover/kestrel/s-one.started");

		expect(scratchIn(at, QUEST, [])).toBeUndefined();
	});

	it("names an entry that has one of the harness's names and is not what the harness keeps", () => {
		const at = scratch();
		for (const file of ["arrivals", "cache", "handover", "tmp"]) {
			written(at, file);
		}
		written(at, "outbox.from-tern.notes.md");
		written(at, "outside-writes.jsonl/mine.txt");

		expect(scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: [
				"outside-writes.jsonl/",
				"arrivals",
				"cache",
				"handover",
				"outbox.from-tern.notes.md",
				"tmp",
			],
			more: 0,
			tmp: 0,
		});
	});

	it("names and counts what only begins as one of the harness's names does", () => {
		const at = scratch();
		written(at, "arrivals-mine/one.txt");
		written(at, "cached/one.txt");
		written(at, "handover.old/one.txt");
		written(at, "my-outbox.from-tern/one.txt");
		written(at, "outside-writes.jsonl.bak");
		written(at, "tmp/jiti.log");

		expect(scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: [
				"arrivals-mine/",
				"cached/",
				"handover.old/",
				"my-outbox.from-tern/",
				"outside-writes.jsonl.bak",
			],
			more: 0,
			tmp: 1,
		});
	});

	it("names a tmp that is a link as one entry, and counts nothing behind it", () => {
		const at = scratch();
		const elsewhere = folder(made, "elsewhere");
		written(elsewhere, "secret.txt");
		mkdirSync(at, { recursive: true });
		symlinkSync(elsewhere, join(at, "tmp"));

		expect(scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: ["tmp"],
			more: 0,
			tmp: 0,
		});
	});

	it("names a handover that is a link as one entry, and nothing behind it", () => {
		const at = scratch();
		const elsewhere = folder(made, "elsewhere");
		written(elsewhere, "secret.txt");
		mkdirSync(at, { recursive: true });
		symlinkSync(elsewhere, join(at, "handover"));

		const listed = scratchIn(at, QUEST, []);

		expect(listed).toMatchObject({ names: ["handover"], more: 0 });
		expect(JSON.stringify(listed)).not.toContain("secret.txt");
	});

	it("names no tree the carry takes, nor a folder that holds one", () => {
		const at = scratch();
		written(at, "app/src/main.ts");
		written(at, "clones/lib/src/index.ts");
		written(at, "application/notes.md");

		expect(
			scratchIn(at, QUEST, [join(at, "app"), join(at, "clones", "lib")]),
		).toMatchObject({ names: ["application/"], more: 0 });
	});

	it("names a folder whose name a taken tree's only begins with", () => {
		const at = scratch();
		written(at, "app/notes.md");
		written(at, "application/src/main.ts");

		expect(scratchIn(at, QUEST, [join(at, "application")])).toMatchObject({
			names: ["app/"],
			more: 0,
		});
	});

	it("says nothing of a scratch that isn't there", () => {
		expect(scratchIn(scratch(), QUEST, [])).toBeUndefined();
	});

	it("names the first eight by character and counts the rest", () => {
		const at = scratch();
		for (let one = 0; one < 11; one++) written(at, `run-${one}.txt`);

		expect(scratchIn(at, QUEST, [])).toMatchObject({
			names: [
				"run-0.txt",
				"run-1.txt",
				"run-10.txt",
				"run-2.txt",
				"run-3.txt",
				"run-4.txt",
				"run-5.txt",
				"run-6.txt",
			],
			more: 3,
		});
	});

	it.each([
		[8, 0],
		[9, 1],
	])("of %i entries counts %i past the named", (entries, more) => {
		const at = scratch();
		for (let one = 0; one < entries; one++) written(at, `run-${one}.txt`);

		expect(scratchIn(at, QUEST, [])).toMatchObject({ more });
	});

	it("says why where it can't be listed", () => {
		const at = scratch();
		written(join(at, ".."), QUEST.toLowerCase());
		const file = join(at, "..", QUEST.toLowerCase());

		expect(scratchIn(file, QUEST, [])).toEqual({
			quest: QUEST,
			folder: file,
			unread: expect.stringContaining("ENOTDIR"),
		});
	});

	it("lists no scratch that is a link, and says so", () => {
		const at = scratch();
		const elsewhere = folder(made, "elsewhere");
		written(elsewhere, "secret.txt");
		mkdirSync(join(at, ".."), { recursive: true });
		symlinkSync(elsewhere, at);

		expect(scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			unread: "it is a link, which isn't followed",
		});
	});
});
