/**
 * What of a quest's scratch folder stays when a carry packs the rest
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

describe("what of a quest's scratch folder stays when a carry packs the rest", () => {
	it("names each path the archive leaves out, once at its top, and none that goes", async () => {
		const at = scratch();
		written(at, "labs/run/out.txt");
		written(at, "labs/node_modules/pkg/index.js");
		written(at, "notes.md");
		written(at, ".env");
		written(at, "clone/.git/HEAD");
		written(at, "clone/src/main.ts");
		symlinkSync(join(at, "notes.md"), join(at, "latest"));

		expect(await scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: [".env", "clone/", "labs/node_modules/", "latest"],
			more: 0,
			tmp: 0,
		});
	});

	it("says nothing of a scratch all of which goes", async () => {
		const at = scratch();
		written(at, "handover/HANDOVER.md");
		written(at, "handover/skiff/notes.txt");
		written(at, "labs/run/out.txt");
		written(at, "notes.md");

		expect(await scratchIn(at, QUEST, [])).toBeUndefined();
	});

	it("counts what its tmp holds, less what the harness itself keeps there", async () => {
		const at = scratch();
		written(at, "tmp/findings.md");
		written(at, "tmp/run/log.txt");
		mkdirSync(join(at, "tmp", "jiti"));
		written(at, "tmp/arriving-Ab12Cd/01a2.jsonl");
		written(at, "tmp/pi-web-chrome/41-ab12/Cookies");

		expect(await scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: [],
			more: 0,
			tmp: 2,
		});
	});

	it("counts nothing of its tmp for a machine that lays it, and names what stays there", async () => {
		const at = scratch();
		written(at, "tmp/findings.md");
		written(at, "tmp/run/.env");
		written(at, "tmp/target/debug/app");
		mkdirSync(join(at, "tmp", "jiti"));

		expect(await scratchIn(at, QUEST, [], { tmpGoes: true })).toEqual({
			quest: QUEST,
			folder: at,
			names: ["tmp/run/.env", "tmp/target/"],
			more: 0,
			tmp: 0,
		});
	});

	it("names no hidden name below its top for a machine that lays one, and still the one right in it", async () => {
		const at = scratch();
		written(at, ".stays/note.md");
		written(at, "flows/main/.gitignore");
		written(at, "flows/main/.npmrc");
		written(at, "tmp/run/.env.example");
		written(at, "tmp/run/.keep");
		const names = (lays: { tmpGoes?: boolean; hiddenGoes?: boolean }) =>
			scratchIn(at, QUEST, [], lays).then((said) =>
				said !== undefined && "names" in said ? said.names : said,
			);

		expect(await names({ tmpGoes: true, hiddenGoes: true })).toEqual([
			".stays/",
			"flows/main/.npmrc",
			"tmp/run/.env.example",
		]);
		expect(await names({ tmpGoes: true })).toEqual([
			".stays/",
			"flows/main/.gitignore",
			"flows/main/.npmrc",
			"tmp/run/.env.example",
			"tmp/run/.keep",
		]);
	});

	it("names its tmp where that stays whole for a machine that lays it", async () => {
		const at = scratch();
		written(at, "tmp/.git/HEAD");
		written(at, "tmp/src/main.ts");

		expect(await scratchIn(at, QUEST, [], { tmpGoes: true })).toEqual({
			quest: QUEST,
			folder: at,
			names: ["tmp/"],
			more: 0,
			tmp: 0,
		});
	});

	// Root reads a folder whatever its mode says.
	it.skipIf(process.getuid?.() === 0)(
		"names its tmp where that can't be listed, since it may hold a session's files",
		async () => {
			const at = scratch();
			written(at, "tmp/findings.md");
			written(at, "notes.md");
			chmodSync(join(at, "tmp"), 0o000);
			try {
				expect(await scratchIn(at, QUEST, [])).toMatchObject({
					names: ["tmp/"],
					tmp: 0,
				});
			} finally {
				chmodSync(join(at, "tmp"), 0o755);
			}
		},
	);

	it("says nothing of a scratch as the harness's own writers leave it", async () => {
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

		expect(await scratchIn(at, QUEST, [])).toBeUndefined();
	});

	it("names an entry that has one of the harness's names and is not what the harness keeps", async () => {
		const at = scratch();
		for (const file of ["arrivals", "cache", "handover", "tmp"]) {
			written(at, file);
		}
		written(at, "outbox.from-tern.notes.md");
		written(at, "outside-writes.jsonl/mine.txt");

		expect(await scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: [
				"arrivals",
				"cache",
				"handover",
				"outbox.from-tern.notes.md",
				"outside-writes.jsonl/",
				"tmp",
			],
			more: 0,
			tmp: 0,
		});
	});

	it("names nothing that only begins as one of the harness's names does, and counts it in tmp", async () => {
		const at = scratch();
		written(at, "arrivals-mine/one.txt");
		written(at, "cached/one.txt");
		written(at, "handover.old/one.txt");
		written(at, "my-outbox.from-tern/one.txt");
		written(at, "outside-writes.jsonl.bak");
		written(at, "tmp/jiti.log");

		expect(await scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: [],
			more: 0,
			tmp: 1,
		});
	});

	it("names a tmp that is a link as one entry, and counts nothing behind it", async () => {
		const at = scratch();
		const elsewhere = folder(made, "elsewhere");
		written(elsewhere, "secret.txt");
		mkdirSync(at, { recursive: true });
		symlinkSync(elsewhere, join(at, "tmp"));

		expect(await scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: ["tmp"],
			more: 0,
			tmp: 0,
		});
	});

	it("names a handover that is a link as one entry, and nothing behind it", async () => {
		const at = scratch();
		const elsewhere = folder(made, "elsewhere");
		written(elsewhere, "secret.txt");
		mkdirSync(at, { recursive: true });
		symlinkSync(elsewhere, join(at, "handover"));

		const listed = await scratchIn(at, QUEST, []);

		expect(listed).toMatchObject({ names: ["handover"], more: 0 });
		expect(JSON.stringify(listed)).not.toContain("secret.txt");
	});

	it("names nothing in a tree the carry takes, and what lies beside one", async () => {
		const at = scratch();
		written(at, "app/.env");
		written(at, "clones/lib/.env");
		written(at, "clones/.notes");
		written(at, "application/.env");

		expect(
			await scratchIn(at, QUEST, [join(at, "app"), join(at, "clones", "lib")]),
		).toMatchObject({ names: ["application/.env", "clones/.notes"], more: 0 });
	});

	it("names what is in a folder whose name a taken tree's only begins with", async () => {
		const at = scratch();
		written(at, "app/.env");
		written(at, "application/.env");

		expect(await scratchIn(at, QUEST, [join(at, "application")])).toMatchObject(
			{ names: ["app/.env"], more: 0 },
		);
	});

	it("says nothing of a scratch that isn't there", async () => {
		expect(await scratchIn(scratch(), QUEST, [])).toBeUndefined();
	});

	it("names the first eight by character and counts the rest", async () => {
		const at = scratch();
		for (let one = 0; one < 11; one++) written(at, `.run-${one}`);

		expect(await scratchIn(at, QUEST, [])).toMatchObject({
			names: [
				".run-0",
				".run-1",
				".run-10",
				".run-2",
				".run-3",
				".run-4",
				".run-5",
				".run-6",
			],
			more: 3,
		});
	});

	it.each([
		[8, 0],
		[9, 1],
	])("of %i paths that stay counts %i past the named", async (paths, more) => {
		const at = scratch();
		for (let one = 0; one < paths; one++) written(at, `.run-${one}`);

		expect(await scratchIn(at, QUEST, [])).toMatchObject({ more });
	});

	it("says a scratch that is a file is no folder", async () => {
		const at = scratch();
		written(join(at, ".."), QUEST.toLowerCase());
		const file = join(at, "..", QUEST.toLowerCase());

		expect(await scratchIn(file, QUEST, [])).toEqual({
			quest: QUEST,
			folder: file,
			unread: "it isn't a folder",
		});
	});

	it("lists no scratch that is a link, and says so", async () => {
		const at = scratch();
		const elsewhere = folder(made, "elsewhere");
		written(elsewhere, "secret.txt");
		mkdirSync(join(at, ".."), { recursive: true });
		symlinkSync(elsewhere, at);

		expect(await scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			unread: "it is a link, which isn't followed",
		});
	});
});
