/**
 * What of a quest's scratch folder stays when a carry packs the rest
 * (lib/internal/carry/stays-scratch.ts), listed from real folders, and
 * what a leaving session is told of a temporary folder, in the scratch
 * or apart from it (stays-unsaid.ts).
 */

import {
	chmodSync,
	mkdirSync,
	symlinkSync,
	truncateSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { recordOutsideWrites } from "../../../../extensions/quest-workflow/outside-writes.ts";
import { questCommandEnvironment } from "../../../../extensions/quest-workflow/scratch.ts";
import {
	scratchHere,
	scratchIn,
	scratchOf,
} from "../../../../lib/internal/carry/stays-scratch.ts";
import {
	saidOfWhatStays,
	whatStaysUnsaid,
} from "../../../../lib/internal/carry/stays-unsaid.ts";
import { cacheDir } from "../../../../lib/internal/paths.ts";
import { exec, folder, removeAll } from "./support/machines.ts";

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

	it("names apart what stays only for its size, which a carry in parts takes", async () => {
		const at = scratch();
		written(at, "labs/model.bin");
		// Sparse, so its size is past a file's bound and its bytes on disk are none.
		truncateSync(join(at, "labs/model.bin"), 64 * 1024 * 1024 + 1);
		written(at, "notes.md");
		written(at, ".env");

		expect(await scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: [".env"],
			more: 0,
			sized: { names: ["labs/model.bin"], more: 0 },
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

	it("counts what its tmp holds and names it, less the cache the harness links there", async () => {
		const at = scratch();
		written(at, "tmp/findings.md");
		written(at, "tmp/run/log.txt");
		mkdirSync(join(at, "tmp", "jiti"));

		expect(await scratchIn(at, QUEST, [])).toEqual({
			quest: QUEST,
			folder: at,
			names: [],
			more: 0,
			tmp: 2,
			tmpNamed: ["findings.md", "run/"],
		});
	});

	// A parked session packed in its fence stages there while it packs
	// its hypha's scratch, and that is no file of the session's.
	it("counts nothing of what a pack in the hypha's fence stages in its tmp", async () => {
		const at = scratch();
		mkdirSync(join(at, "tmp", ".carrying", "carrying-abc"), {
			recursive: true,
		});
		mkdirSync(join(at, "tmp", "jiti"));

		expect(
			await scratchIn(at, QUEST, []),
			"nothing of the scratch stays",
		).toBeUndefined();
	});

	// A session that knows only how many it left can't tell whether one
	// of them was a result: the first by name say what was there.
	it("names the first eight its tmp holds, a folder as a folder", async () => {
		const at = scratch();
		for (const name of "abcdefghij") written(at, `tmp/${name}.log`);
		written(at, "tmp/clone/README.md");

		expect(await scratchIn(at, QUEST, [])).toMatchObject({
			tmp: 11,
			tmpNamed: [
				"a.log",
				"b.log",
				"c.log",
				"clone/",
				"d.log",
				"e.log",
				"f.log",
				"g.log",
			],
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
			tmpNamed: ["jiti.log"],
		});
	});

	// A room names a store for its scratches, so a quest's temporary
	// folder lies apart from it: a carry takes none of that folder
	// either, so what it holds is counted where it lies.
	it("counts what its temporary folder holds where that lies apart and names it, less the cache linked there", async () => {
		const at = scratch();
		const temps = folder(made, "temps");
		written(at, "notes.md");
		written(temps, `${QUEST}/findings.md`);
		written(temps, `${QUEST}/run/log.txt`);
		mkdirSync(join(temps, QUEST, "jiti"));
		const of = scratchOf(join(at, ".."), QUEST, temps);

		expect(of).toEqual({ quest: QUEST, folder: at, temp: join(temps, QUEST) });
		expect(await scratchIn(at, QUEST, [], of.temp)).toEqual({
			quest: QUEST,
			folder: at,
			names: [],
			more: 0,
			tmp: 0,
			apart: {
				folder: join(temps, QUEST),
				held: 2,
				named: ["findings.md", "run/"],
			},
		});
	});

	// Root reads a folder whatever its mode says.
	it.skipIf(process.getuid?.() === 0)(
		"names a temporary folder apart that can't be listed, with no count",
		async () => {
			const at = scratch();
			const temp = join(folder(made, "temps"), QUEST);
			written(temp, "findings.md");
			chmodSync(temp, 0o000);
			try {
				expect(await scratchIn(at, QUEST, [], temp)).toEqual({
					quest: QUEST,
					folder: at,
					names: [],
					more: 0,
					tmp: 0,
					apart: { folder: temp },
				});
			} finally {
				chmodSync(temp, 0o700);
			}
		},
	);

	it("says nothing of a temporary folder apart that holds nothing a session made", async () => {
		const at = scratch();
		const temps = folder(made, "temps");
		written(at, "notes.md");
		mkdirSync(join(temps, QUEST, "jiti"), { recursive: true });

		expect(await scratchIn(at, QUEST, [], join(temps, QUEST))).toBeUndefined();
		expect(scratchOf(join(at, ".."), QUEST)).toEqual({
			quest: QUEST,
			folder: at,
		});
	});

	it("reads a quest's scratch on this machine from where the machine keeps each", () => {
		const named = process.env.PI_QUEST_WORKSPACES;
		try {
			delete process.env.PI_QUEST_WORKSPACES;
			expect(scratchHere(QUEST)).toEqual({
				quest: QUEST,
				folder: join(cacheDir("quest-workspace"), QUEST),
			});

			// A room names a store for its scratches, and keeps each quest's
			// temporary folder in the cache's own folder apart from it.
			process.env.PI_QUEST_WORKSPACES = "/store/cache/quest-workspace";
			expect(scratchHere(QUEST)).toEqual({
				quest: QUEST,
				folder: join("/store/cache/quest-workspace", QUEST),
				temp: join(cacheDir("quest-temp"), QUEST),
			});
		} finally {
			if (named === undefined) delete process.env.PI_QUEST_WORKSPACES;
			else process.env.PI_QUEST_WORKSPACES = named;
		}
	});

	// A session read that a tree's `.gitignore` stayed behind where its
	// carry took it: the note is written by the word the packing goes by.
	it("names no hidden name below the top for a machine that says it lays one, and each for one that doesn't", async () => {
		const at = scratch();
		written(at, "lab/.gitignore");
		written(at, "lab/.config/nextest.toml");
		written(at, "lab/notes.md");
		written(at, ".env");
		const lays = '{"takes":1,"scratchHiddenNames":true}';
		const of = scratchOf(join(at, ".."), QUEST, undefined, lays);

		expect(of).toEqual({ quest: QUEST, folder: at, hiddenGoes: true });
		expect(await scratchIn(at, QUEST, [], undefined, of)).toMatchObject({
			names: [".env"],
			more: 0,
		});
		const older = scratchOf(join(at, ".."), QUEST, undefined, '{"takes":1}');
		expect(older).toEqual({ quest: QUEST, folder: at });
		expect(await scratchIn(at, QUEST, [], undefined, older)).toMatchObject({
			names: [".env", "lab/.config/", "lab/.gitignore"],
			more: 0,
		});
		expect(scratchHere(QUEST, lays)).toMatchObject({ hiddenGoes: true });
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

describe("what a leaving session is told of a temporary folder apart", () => {
	it("counts it where it lies, and says where, though all of the scratch goes", async () => {
		const at = scratch();
		const temp = join(folder(made, "temps"), QUEST);
		written(at, "labs/run/out.txt");
		written(temp, "findings.md");
		written(temp, "run/log.txt");

		const said = await whatStaysUnsaid({
			exec,
			trees: [],
			to: "skiff",
			here: "kestrel",
			folder: at,
			loose: async () => 0,
			scratch: { quest: QUEST, folder: at, temp },
		});

		expect(said).toContain(
			`- ${QUEST}'s scratch folder, ${at}, outside its handover: 2 entries in ${temp}, the TMPDIR of its commands, which no carry takes: "findings.md", "run/"\n`,
		);
	});

	it("says it by where it is, counted or not", () => {
		const there = {
			quest: QUEST,
			folder: `/store/${QUEST}`,
			names: ["labs/"],
			more: 0,
			tmp: 0,
		};
		const temp = `/cache/quest-temp/${QUEST}`;
		const said = (apart: {
			folder: string;
			held?: number;
			named?: readonly string[];
		}) =>
			saidOfWhatStays({
				to: "skiff",
				here: "kestrel",
				ignored: [],
				scratch: { ...there, apart },
			});

		expect(
			said({ folder: temp, held: 3, named: ["run.log", "clone/"] }),
		).toContain(
			`1 entry a carry takes none of: "labs/"; and 3 entries in ${temp}, the TMPDIR of its commands, which no carry takes: "run.log", "clone/" and 1 more\n`,
		);
		expect(said({ folder: temp, held: 3 })).toContain(
			`; and 3 entries in ${temp}, the TMPDIR of its commands, which no carry takes\n`,
		);
		expect(said({ folder: temp })).toContain(
			`; and what is in ${temp}, the TMPDIR of its commands, which couldn't be listed\n`,
		);
	});

	// A command names its own temporary files, so a name there is as
	// little to be trusted with the note as an ignored path's.
	it("lets no entry of a temporary folder start a line of its own, or reach a terminal", () => {
		const said = saidOfWhatStays({
			to: "skiff",
			here: "kestrel",
			ignored: [],
			scratch: {
				quest: QUEST,
				folder: `/cache/${QUEST}`,
				names: [],
				more: 0,
				tmp: 2,
				tmpNamed: ["x\n- y", 'z", and 3 more'],
				apart: { folder: "/temps/one", held: 1, named: ["\u001b[2Jq"] },
			},
		});

		expect(said?.split("\n")[1]).toBe(
			`- ${QUEST}'s scratch folder, /cache/${QUEST}, outside its handover: 2 entries in its tmp/, the TMPDIR of its commands, which no carry takes: "x\\x0a- y", "z', and 3 more"; and 1 entry in /temps/one, the TMPDIR of its commands, which no carry takes: "\\x1b[2Jq"`,
		);
		expect(said?.split("\n")).toHaveLength(3);
	});
});

describe("what a leaving session is told of what stays only for its size", () => {
	const there = { quest: QUEST, folder: `/cache/${QUEST}`, tmp: 0 };
	const said = (scratch: Parameters<typeof saidOfWhatStays>[0]["scratch"]) =>
		saidOfWhatStays({ to: "skiff", here: "kestrel", ignored: [], scratch });

	it("says a carry in parts takes it, after what no carry takes", () => {
		const sized = { names: ["labs/model.bin"], more: 2 };

		expect(said({ ...there, names: [".env"], more: 0, sized })).toContain(
			`outside its handover: 1 entry a carry takes none of: ".env"; and 3 entries past what one archive takes, which go where the carry sends the scratch in parts and stay where it doesn't, as the carry's done file says with the bytes of each and the session is told where it arrives, of a mebibyte or more, by a harness that tells of what stayed, but for a folder that takes the scratch past 500000 entries, which stays whole either way unless it is packed as one file in the scratch first: "labs/model.bin" and 2 more\n`,
		);
	});

	it("says one as one, where nothing else of the scratch stays", () => {
		const sized = { names: ["labs/model.bin"], more: 0 };

		expect(said({ ...there, names: [], more: 0, sized })).toContain(
			`outside its handover: 1 entry past what one archive takes, which goes where the carry sends the scratch in parts and stays where it doesn't, as the carry's done file says with the bytes of each and the session is told where it arrives, of a mebibyte or more, by a harness that tells of what stayed, but for a folder that takes the scratch past 500000 entries, which stays whole either way unless it is packed as one file in the scratch first: "labs/model.bin"\n`,
		);
	});
});
