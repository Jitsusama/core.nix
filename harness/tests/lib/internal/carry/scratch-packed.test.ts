/**
 * The archive a carry packs of its quest's scratch
 * (lib/internal/carry/scratch-packed.ts), from real folders: what
 * goes in it, and what stays and is named with why.
 */

import { createHash } from "node:crypto";
import {
	chmodSync,
	existsSync,
	mkdirSync,
	readFileSync,
	statSync,
	symlinkSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { writeHandover } from "../../../../lib/internal/carry/handover.ts";
import {
	packedBeside,
	packScratch,
	scratchArchiveOf,
} from "../../../../lib/internal/carry/scratch-packed.ts";
import { cacheWorkspacesRoot } from "../../../../lib/internal/quest/workspace/workspace-root.ts";
import { folder, removeAll } from "./support/machines.ts";
import { heldIn, writtenAt, wrote } from "./support/scratch-archive.ts";

const SESSION = "0199aaaa-0000-7000-8000-00000000000a";
const NAME = `${SESSION}.scratch.tar`;

const made: string[] = [];
afterEach(() => removeAll(made));

/** A quest's scratch, and the folder its archive is written in. */
function places(): { readonly scratch: string; readonly into: string } {
	const at = folder(made, "scratch");
	const scratch = join(at, "QEST-20261215-SCRTCH");
	mkdirSync(scratch);
	const into = join(at, "staging");
	mkdirSync(into);
	return { scratch, into };
}

/** Packs the scratch at `scratch` into `into` under the session's name. */
const packed = (
	at: { readonly scratch: string; readonly into: string; apart?: string },
	more: { taken?: readonly string[]; bounds?: Bounds } = {},
) => packScratch({ ...at, name: NAME, taken: more.taken ?? [], ...more });

interface Bounds {
	readonly archiveBytes: number;
	readonly fileBytes: number;
	readonly entries: number;
}

/**
 * Why an entry of the quest's folder apart stays where the scratch
 * holds its name.
 */
const TWICE = "a name the scratch holds too";

const TMP = "the hypha's temporary folder";

const WIDE: Bounds = { archiveBytes: 1 << 20, fileBytes: 1 << 16, entries: 64 };

describe("the archive a carry packs of its hypha's scratch", () => {
	it("is named for its session, beside the done file", () => {
		expect(scratchArchiveOf(SESSION)).toBe(NAME);
	});

	it("is read by whoever reads the done file written beside it", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "what was read\n");
		const readBy = (file: string): string =>
			(statSync(file).mode & 0o777).toString(8);
		// The umask is set here, to one that leaves a group everything: one
		// of 077 would have every mode read alike, the owner's alone.
		const umask = process.umask(0o007);
		try {
			const done = writeHandover(at.into, {
				session: SESSION,
				quest: "QEST-20261215-SCRTCH",
				cwd: "~/src/app",
				sessionFile: `${SESSION}.jsonl`,
				trees: [],
			});

			await packed(at);

			expect(readBy(done)).toBe("660");
			expect(readBy(join(at.into, NAME))).toBe(readBy(done));
		} finally {
			process.umask(umask);
		}
	});

	it("holds each plain file and each folder, an empty one too", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "what was read\n");
		wrote(at.scratch, "labs/run/out.txt", "ran\n");
		mkdirSync(join(at.scratch, "labs/empty"));

		expect(await packed(at)).toEqual({
			file: NAME,
			files: 2,
			bytes: 18,
			stayed: [],
			stayedNeeded: 0,
		});
		expect(heldIn(join(at.into, NAME))).toEqual({
			labs: "/",
			"labs/empty": "/",
			"labs/run": "/",
			"labs/run/out.txt": "ran\n",
			"notes.md": "what was read\n",
		});
	});

	it("holds other bytes than the carry before it packed of a scratch that didn't change, and the same files", async () => {
		const at = places();
		writtenAt(wrote(at.scratch, "notes.md", "what was read\n"), 1_797_600_000);
		writtenAt(wrote(at.scratch, "labs/out.txt", "ran\n"), 1_797_600_000);
		const again = { ...at, into: join(at.into, "again") };
		mkdirSync(again.into);
		const sumOf = (folder: string) => {
			const held = readFileSync(join(folder, NAME));
			return createHash("sha256").update(held).digest("hex");
		};

		await packed(at);
		await packed(again);

		// A share sends a file again only where its bytes changed, and the
		// machine a session lands on lets its copy go once it is laid.
		expect(sumOf(again.into)).not.toBe(sumOf(at.into));
		expect(heldIn(join(again.into, NAME))).toEqual(heldIn(join(at.into, NAME)));
	});

	it("differs from the carry before it only in the header of its first entry, where its stamp lies", async () => {
		const at = places();
		wrote(at.scratch, "target/debug/big.o");
		writtenAt(wrote(at.scratch, "notes.md", "what was read\n"), 1_797_600_000);
		writtenAt(wrote(at.scratch, "runs/last.log", "ended\n"), 1_797_600_000);
		const again = { ...at, into: join(at.into, "again") };
		mkdirSync(again.into);

		await packed(at);
		await packed(again);

		const one = readFileSync(join(at.into, NAME));
		const other = readFileSync(join(again.into, NAME));
		// The field of a header that names its file's owner, to the byte
		// of nothing that closes it.
		const stampOf = (held: Buffer) =>
			held.toString("latin1", 265, held.indexOf(0, 265));
		expect(stampOf(one)).toMatch(/^[0-9a-z]+-[0-9a-f]{16}$/);
		expect(one.indexOf(0, 265), "where its stamp ends").toBeLessThan(297);
		expect(stampOf(other)).not.toBe(stampOf(one));
		// The header's own sum follows its stamp; all past the block is one.
		expect(other.subarray(512).equals(one.subarray(512)), "the rest").toBe(
			true,
		);
		expect(
			other.subarray(0, 148).equals(one.subarray(0, 148)),
			"its name",
		).toBe(true);
	});

	it("names once, at its top, what stays by its name", async () => {
		const at = places();
		wrote(at.scratch, "tmp/scratchpad.txt");
		wrote(at.scratch, "labs/tmp/kept.txt", "kept\n");
		wrote(at.scratch, "labs/target/debug/big.o");
		wrote(at.scratch, "labs/node_modules/a/index.js");
		wrote(at.scratch, "labs/result-bin/x");
		wrote(at.scratch, "labs/results.txt", "read\n");
		wrote(at.scratch, ".scripts/one.py");
		wrote(at.scratch, "labs/.env");

		expect(await packed(at)).toMatchObject({
			files: 2,
			stayed: [
				{ path: ".scripts/", why: "a hidden name" },
				{ path: "labs/.env", why: "a hidden name" },
				{ path: "labs/node_modules/", why: "build output" },
				{ path: "labs/result-bin/", why: "build output" },
				{ path: "labs/target/", why: "build output" },
				{ path: "tmp/", why: "the hypha's temporary folder" },
			],
		});
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"labs",
			"labs/results.txt",
			"labs/tmp",
			"labs/tmp/kept.txt",
		]);
	});

	it("names a git checkout and a link as staying, and follows neither", async () => {
		const at = places();
		const outside = wrote(folder(made, "outside"), "secret.txt", "s\n");
		wrote(at.scratch, "clone/.git/HEAD", "ref: refs/heads/main\n");
		wrote(at.scratch, "clone/src/main.rs");
		symlinkSync(outside, join(at.scratch, "to-a-file"));
		symlinkSync(join(outside, ".."), join(at.scratch, "to-a-folder"));
		wrote(at.scratch, "notes.md");

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [
				{ path: "clone/", why: "a git checkout" },
				{ path: "to-a-file", why: "a link" },
				{ path: "to-a-folder", why: "a link" },
			],
		});
		expect(heldIn(join(at.into, NAME))).toEqual({ "notes.md": "x\n" });
	});

	it("names a path longer than an archive can name as staying, and takes the rest", async () => {
		const at = places();
		const long = `${"n".repeat(120)}.txt`;
		wrote(at.scratch, long);
		wrote(at.scratch, "notes.md");

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [{ path: long, why: "a path longer than an archive can name" }],
		});
		expect(heldIn(join(at.into, NAME))).toEqual({ "notes.md": "x\n" });
	});

	it("neither takes nor names what the harness keeps there, or a tree the carry takes, and takes what lies beside that tree", async () => {
		const at = places();
		wrote(at.scratch, "handover/skiff/one.done.json");
		wrote(at.scratch, "arrivals/one.json");
		wrote(at.scratch, "cache/go/x");
		wrote(at.scratch, "outbox.from-skiff/one.arrival.json");
		wrote(at.scratch, "outside-writes.jsonl");
		wrote(at.scratch, "trees/mine/.git/HEAD");
		wrote(at.scratch, "trees/beside.md");
		wrote(at.scratch, "notes.md");

		expect(
			await packed(at, { taken: [join(at.scratch, "trees", "mine")] }),
		).toEqual({
			file: NAME,
			files: 2,
			bytes: 4,
			stayed: [],
			stayedNeeded: 0,
		});
		expect(heldIn(join(at.into, NAME))).toEqual({
			"notes.md": "x\n",
			trees: "/",
			"trees/beside.md": "x\n",
		});
	});

	it("names what has one of the harness's names and is not what the harness keeps", async () => {
		const at = places();
		wrote(at.scratch, "arrivals");
		wrote(at.scratch, "outside-writes.jsonl/mine.txt");
		wrote(at.scratch, "notes.md");

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [
				{ path: "arrivals", why: "a name the harness keeps" },
				{ path: "outside-writes.jsonl/", why: "a name the harness keeps" },
			],
		});
	});

	it("counts as needed a plain file named as build output or the temporary folder is, and what has one of the harness's names", async () => {
		const at = places();
		wrote(at.scratch, "arrivals", "mine\n");
		wrote(at.scratch, "labs/result-1.json", "{}\n");
		wrote(at.scratch, "labs/target", "hosts\n");
		wrote(at.scratch, "tmp", "a file\n");
		wrote(at.scratch, "labs/node_modules/a/index.js");
		symlinkSync("/nowhere/built", join(at.scratch, "labs/result"));

		expect(await packed(at)).toMatchObject({
			// The needed, the heaviest first.
			stayed: [
				{ path: "tmp", why: "the hypha's temporary folder", needed: true },
				{ path: "labs/target", why: "build output", needed: true },
				{ path: "arrivals", why: "a name the harness keeps", needed: true },
				{ path: "labs/result-1.json", why: "build output", needed: true },
				{ path: "labs/node_modules/", why: "build output", needed: false },
				{ path: "labs/result", why: "build output", needed: false },
			],
			stayedNeeded: 4,
		});
	});

	it("holds a name to what stays in whatever case, as a disk that folds case lays it", async () => {
		const at = places();
		wrote(at.scratch, "Handover/skiff/x.done.json");
		wrote(at.scratch, "Tmp/scratchpad.txt");
		wrote(at.scratch, "labs/Node_Modules/x/index.js");
		wrote(at.scratch, "notes.md");

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [
				{ path: "Handover/", why: "a name the harness keeps" },
				{ path: "Tmp/", why: "the hypha's temporary folder" },
				{ path: "labs/Node_Modules/", why: "build output" },
			],
		});
	});

	it("names what is named for a secret as staying, and takes a public key", async () => {
		const at = places();
		wrote(at.scratch, "auth.json");
		wrote(at.scratch, "id_ed25519");
		wrote(at.scratch, "id_ed25519.pub");
		wrote(at.scratch, "labs/github-token.txt");
		wrote(at.scratch, "server.PEM");
		wrote(at.scratch, "tokens-counted.md");

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [
				{ path: "auth.json", why: "named for a secret" },
				{ path: "id_ed25519", why: "named for a secret" },
				{ path: "labs/github-token.txt", why: "named for a secret" },
				{ path: "server.PEM", why: "named for a secret" },
				{ path: "tokens-counted.md", why: "named for a secret" },
			],
		});
	});

	it("says a path that stays on one line, whatever its name holds", async () => {
		const at = places();
		wrote(at.scratch, ".a\npi-carry: b");

		expect((await packed(at))?.stayed).toEqual([
			{
				path: ".a\\x0api-carry: b",
				why: "a hidden name",
				needed: true,
				bytes: 2,
			},
		]);
	});

	it("names no temporary folder that holds only the cache the harness compiles into", async () => {
		const at = places();
		wrote(at.scratch, "tmp/jiti/compiled.cjs");
		wrote(at.scratch, "notes.md");

		expect(await packed(at)).toMatchObject({ files: 1, stayed: [] });
	});

	it("names no temporary folder that holds only that cache and what a pack in the hypha's fence stages there", async () => {
		const at = places();
		wrote(at.scratch, "tmp/jiti/compiled.cjs");
		wrote(at.scratch, "tmp/.carrying/carrying-abc/.carry.json");
		wrote(at.scratch, "notes.md");

		expect(
			await packed(at),
			"the pack's own staging is no file a command left",
		).toMatchObject({ files: 1, stayed: [] });
	});

	// Root reads a folder whatever its mode says.
	it.skipIf(process.getuid?.() === 0)(
		"names a folder it can't read as staying, and takes the rest",
		async () => {
			const at = places();
			wrote(at.scratch, "locked/inside.txt");
			wrote(at.scratch, "notes.md");
			chmodSync(join(at.scratch, "locked"), 0o000);
			try {
				expect(await packed(at)).toMatchObject({
					files: 1,
					stayed: [{ path: "locked/", why: "it couldn't be read (EACCES)" }],
				});
				expect(heldIn(join(at.into, NAME))).toEqual({ "notes.md": "x\n" });
				chmodSync(at.scratch, 0o300);
				const apart = { ...at, into: places().into };
				expect(await packed(apart), "of a scratch not read").toMatchObject({
					files: 0,
					stayed: [{ path: "./", why: "it couldn't be read (EACCES)" }],
					stayedNeeded: 1,
				});
			} finally {
				chmodSync(at.scratch, 0o755);
				chmodSync(join(at.scratch, "locked"), 0o755);
			}
		},
	);

	it("leaves out a file past the largest, and past the archive's bytes the largest first", async () => {
		const at = places();
		wrote(at.scratch, "huge.bin", "h".repeat(5000));
		wrote(at.scratch, "large.bin", "l".repeat(3000));
		wrote(at.scratch, "mid.bin", "m".repeat(2000));
		wrote(at.scratch, "small.txt", "s".repeat(10));
		// Each file takes a header's block and its own, filled to a block:
		// mid and small take 2560 and 1024, and the end two blocks more.
		const bounds = { archiveBytes: 5120, fileBytes: 4096, entries: 64 };

		expect(await packed(at, { bounds })).toEqual({
			file: NAME,
			files: 2,
			bytes: 2010,
			stayed: [
				{
					path: "huge.bin",
					why: "larger than 4096 bytes",
					needed: true,
					bytes: 5000,
				},
				{
					path: "large.bin",
					why: "past 5120 bytes in all",
					needed: true,
					bytes: 3000,
				},
			],
			stayedNeeded: 2,
			stayedNeededBytes: 8000,
		});
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"mid.bin",
			"small.txt",
		]);
	});

	it("leaves whole an entry right in it that would pass its count of entries", async () => {
		const at = places();
		wrote(at.scratch, "a-few/one.txt");
		wrote(at.scratch, "many/1.txt");
		wrote(at.scratch, "many/2.txt");
		wrote(at.scratch, "many/3.txt");
		wrote(at.scratch, "many/.env");
		wrote(at.scratch, "z-last.txt");

		expect(await packed(at, { bounds: { ...WIDE, entries: 4 } })).toMatchObject(
			{
				files: 2,
				stayed: [{ path: "many/", why: "past 4 entries in all" }],
			},
		);
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"a-few",
			"a-few/one.txt",
			"z-last.txt",
		]);
	});

	it("names the first sixty-four that stayed and counts the rest", async () => {
		const at = places();
		for (let n = 0; n < 70; n += 1) {
			wrote(at.scratch, `.hidden-${String(n).padStart(2, "0")}`);
		}

		const said = await packed(at);

		expect(said?.stayed).toHaveLength(64);
		expect(said?.stayed[0]).toEqual({
			path: ".hidden-00",
			why: "a hidden name",
			needed: true,
			bytes: 2,
		});
		expect(said).toMatchObject({
			files: 0,
			bytes: 0,
			more: 6,
			stayedNeeded: 70,
		});
		expect(heldIn(join(at.into, NAME))).toEqual({});
	});

	it("answers nothing, and writes none, where nothing goes or stays", async () => {
		const at = places();
		wrote(at.scratch, "handover/skiff/one.done.json");

		expect(await packed(at)).toBeUndefined();
		expect(
			await packed({ ...at, scratch: join(at.scratch, "none") }),
		).toBeUndefined();
		expect(existsSync(join(at.into, NAME)), "an archive").toBe(false);
	});

	it("says a scratch that is a link or a plain file stayed whole, and is needed", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "what was read\n");
		const link = join(at.into, "linked");
		symlinkSync(at.scratch, link);

		const ofLink = await packed({ ...at, scratch: link });
		const ofFile = await packed({
			into: places().into,
			scratch: join(at.scratch, "notes.md"),
		});

		expect(ofLink).toMatchObject({
			files: 0,
			stayed: [{ path: "./", why: "a link", needed: true }],
			stayedNeeded: 1,
		});
		expect(ofFile).toMatchObject({
			files: 0,
			stayed: [{ path: "./", why: "not a folder", needed: true }],
			stayedNeeded: 1,
		});
	});

	it("packs what the hypha's folder under another root holds as the scratch's own", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "what was read\n");
		const apart = join(at.into, "cache", "QEST-20261215-SCRTCH");
		wrote(apart, "clone/README.md", "work a session kept here\n");
		mkdirSync(join(apart, "runs"));

		expect(await packed({ ...at, apart })).toEqual({
			file: NAME,
			files: 2,
			bytes: 39,
			stayed: [],
			stayedNeeded: 0,
		});
		expect(heldIn(join(at.into, NAME))).toEqual({
			clone: "/",
			"clone/README.md": "work a session kept here\n",
			"notes.md": "what was read\n",
			runs: "/",
		});
	});

	it("names under that folder what stays of it, and leaves there a name the scratch holds too", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "what was read\n");
		wrote(at.scratch, "labs/one.txt", "ran\n");
		wrote(at.scratch, "Data/raw.txt", "read\n");
		wrote(at.scratch, "tmp/pad.txt");
		const apart = join(at.into, "cache", "QEST-20261215-SCRTCH");
		wrote(apart, "notes.md", "another hand's\n");
		wrote(apart, "Labs/two.txt", "ran again\n");
		wrote(apart, "data/more.txt", "read again\n");
		wrote(apart, "runs/out.txt", "read\n");
		wrote(apart, "runs/.env");
		wrote(apart, "tmp/pad.txt");
		wrote(apart, "handover/kept.json");

		expect(await packed({ ...at, apart })).toMatchObject({
			files: 4,
			// The needed, the heaviest first: 15 bytes, 11, 10, then 2 each.
			stayed: [
				{ path: `${apart}/notes.md`, why: TWICE, needed: true },
				{ path: `${apart}/data/`, why: TWICE, needed: true },
				{ path: `${apart}/Labs/`, why: TWICE, needed: true },
				{
					path: `${apart}/handover/`,
					why: "a name the harness keeps",
					needed: true,
				},
				{ path: `${apart}/runs/.env`, why: "a hidden name", needed: true },
				{ path: `${apart}/tmp/`, why: TMP, needed: false },
				{ path: "tmp/", why: TMP, needed: false },
			],
			stayedNeeded: 5,
		});
		expect(heldIn(join(at.into, NAME))).toEqual({
			Data: "/",
			"Data/raw.txt": "read\n",
			labs: "/",
			"labs/one.txt": "ran\n",
			"notes.md": "what was read\n",
			runs: "/",
			"runs/out.txt": "read\n",
		});
	});

	it("names what lies in that folder under one of the harness's names as staying, and needed", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "what was read\n");
		const apart = join(at.into, "cache", "QEST-20261215-SCRTCH");
		wrote(apart, "Cache/built.bin");
		wrote(apart, "handover/kept.json");
		wrote(apart, "outside-writes.jsonl");
		const kept = "a name the harness keeps";

		expect(await packed({ ...at, apart })).toMatchObject({
			files: 1,
			stayed: [
				{ path: `${apart}/Cache/`, why: kept, needed: true },
				{ path: `${apart}/handover/`, why: kept, needed: true },
				{ path: `${apart}/outside-writes.jsonl`, why: kept, needed: true },
			],
			stayedNeeded: 3,
		});
	});

	it("holds that folder's entries to the bounds the scratch's own left room in", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "what was read\n");
		const apart = join(at.into, "cache", "QEST-20261215-SCRTCH");
		wrote(apart, "many/one.txt");
		wrote(apart, "many/two.txt");
		wrote(apart, "wide.txt", "x".repeat(3000));
		const few = { ...WIDE, entries: 3 };
		const small = { ...WIDE, archiveBytes: 5120 };

		const ofFew = await packed({ ...at, apart }, { bounds: few });
		const into = places().into;
		const ofSmall = await packed({ ...at, into, apart }, { bounds: small });

		expect(ofFew?.stayed).toEqual([
			{
				path: `${apart}/many/`,
				why: "past 3 entries in all",
				needed: true,
				bytes: 4,
				entries: 2,
			},
		]);
		expect(ofFew?.files, "the scratch's own, and the one with room").toBe(2);
		expect(ofSmall?.stayed).toEqual([
			{
				path: `${apart}/wide.txt`,
				why: "past 5120 bytes in all",
				needed: true,
				bytes: 3000,
			},
		]);
	});

	it("follows no link standing as that folder, and walks none that is no folder", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "what was read\n");
		const cache = join(at.into, "cache");
		wrote(cache, "elsewhere/held.txt", "another's\n");
		wrote(cache, "file", "no folder\n");
		symlinkSync(join(cache, "elsewhere"), join(cache, "linked"));
		const link = join(cache, "linked");

		const ofLink = await packed({ ...at, apart: link });
		const into = places().into;
		const ofFile = await packed({ ...at, into, apart: join(cache, "file") });

		expect(ofLink).toMatchObject({
			files: 1,
			stayed: [{ path: link, why: "a link", needed: true }],
		});
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual(["notes.md"]);
		expect(ofFile?.stayed).toEqual([
			{ path: join(cache, "file"), why: "not a folder", needed: true },
		]);
	});

	it("packs that folder's where the scratch itself isn't there", async () => {
		const at = places();
		const apart = join(at.into, "cache", "QEST-20261215-GONE");
		wrote(apart, "clone/README.md", "work a session kept here\n");
		const gone = join(at.scratch, "../QEST-20261215-GONE");
		const only = { ...at, scratch: gone, apart };

		expect(await packed(only)).toMatchObject({
			file: NAME,
			files: 1,
			stayed: [],
			stayedNeeded: 0,
		});
		wrote(at.scratch, "notes.md", "what was read\n");
		const file = join(at.scratch, "notes.md");
		const beside = { into: places().into, scratch: file, apart };
		expect(await packed(beside)).toMatchObject({
			files: 1,
			stayed: [{ path: "./", why: "not a folder", needed: true }],
		});
	});

	it("finds that folder by the scratch's name under the cache's own workspaces", async () => {
		const at = places();
		const apart = join(cacheWorkspacesRoot(), "QEST-20261215-SCRTCH");
		made.push(apart);
		wrote(apart, "clone/README.md", "work a session kept here\n");

		expect(await packed(at)).toMatchObject({ files: 1, stayed: [] });
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"clone",
			"clone/README.md",
		]);
	});

	it("says nothing of such a folder that isn't there, holds nothing, or is the scratch by another name", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "what was read\n");
		const cache = join(at.into, "cache");
		mkdirSync(join(cache, "empty"), { recursive: true });
		symlinkSync(at.scratch, join(cache, "linked"));
		const stays = async (apart: string) => {
			const into = places().into;
			return (await packed({ ...at, into, apart }))?.stayed;
		};

		expect([
			await stays(join(cache, "absent")),
			await stays(join(cache, "empty")),
			await stays(join(cache, "linked")),
			await stays(at.scratch),
		]).toEqual([[], [], [], []]);
	});

	it("says nothing of a scratch that holds only a tree the carry took, and that one held nothing beside a tree outside it", async () => {
		const at = places();
		const tree = join(at.scratch, "mine");
		const beside = (taken: string) =>
			packedBeside(at.scratch, at.into, SESSION, [taken]);

		const outside = await beside(join(at.into, "elsewhere"));
		wrote(at.scratch, "mine/.git/HEAD", "ref: refs/heads/topic\n");
		const within = await beside(tree);

		expect(outside?.said).toEqual({
			files: 0,
			bytes: 0,
			stayed: [],
			stayedNeeded: 0,
		});
		expect(within, "a word of the scratch").toBeUndefined();
	});

	it("says it holds nothing, and why, where the archive can't be written", async () => {
		const at = places();
		wrote(at.scratch, "notes.md");

		const said = await packed({ ...at, into: join(at.into, "none") });

		expect(said).toMatchObject({ file: NAME, files: 0, bytes: 0 });
		expect(said?.stayed).toHaveLength(1);
		expect(said?.stayed[0]?.path).toBe("./");
		expect(said?.stayed[0]?.why).toMatch(
			/^the archive couldn't be written \(.*ENOENT/,
		);
	});
});
