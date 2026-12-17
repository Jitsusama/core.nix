/**
 * The folders of what trees set aside held that was no checkout's,
 * listed as kept work: how each is dated and named, what keeps one a
 * run, and what its taking removes.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { movedOutKept } from "../../../../lib/core/work/kept-work/moved-out.ts";
import { removeTree } from "../../../../lib/internal/files/remove-tree.ts";

const DAY = 24 * 60 * 60 * 1000;

let top = "";
let dir = "";
let keptOut = "";

beforeEach(() => {
	top = mkdtempSync(join(tmpdir(), "moved-out-"));
	dir = join(top, "stranded");
	keptOut = join(top, "stranded-kept");
	mkdirSync(dir);
	mkdirSync(keptOut);
});

afterEach(() => {
	removeTree(top);
});

/** Date `path` as last written `days` ago. */
function aged(path: string, days: number): void {
	const when = new Date(Date.now() - days * DAY);
	utimesSync(path, when, when);
}

/** A folder of moved-out files named `name`, with its record, both `days` old. */
function movedOut(name: string, days: number): string {
	const folder = join(keptOut, name);
	mkdirSync(join(folder, "notes"), { recursive: true });
	writeFileSync(join(folder, "notes", "todo.txt"), "kept");
	writeFileSync(`${folder}.moved`, JSON.stringify({ files: 1, bytes: 4 }));
	aged(folder, days);
	aged(`${folder}.moved`, days);
	return folder;
}

it("lists each folder by its path, the tree it came from and what its record counts", () => {
	const folder = movedOut("skiff-0a1b2c3d", 40);

	const [one, ...rest] = movedOutKept({ dir, keptOut });

	expect(rest).toEqual([]);
	expect(one).toMatchObject({
		kind: "folder",
		name: folder,
		tree: "skiff",
		files: 1,
		bytes: 4,
	});
	expect(Math.round((Date.now() - (one?.madeAt ?? 0)) / DAY)).toBe(40);
});

it("dates a folder by its record where that was written later", () => {
	const folder = movedOut("skiff-0a1b2c3d", 40);
	aged(`${folder}.moved`, 3);

	const [one] = movedOutKept({ dir, keptOut });

	expect(Math.round((Date.now() - (one?.madeAt ?? 0)) / DAY)).toBe(3);
});

it("lists no folder a take names its own, no file and no link", () => {
	mkdirSync(join(keptOut, ".going"));
	mkdirSync(join(keptOut, ".taking"));
	writeFileSync(join(keptOut, "stray.txt"), "");
	symlinkSync(top, join(keptOut, "linked"));

	expect(movedOutKept({ dir, keptOut })).toEqual([]);
});

it("lists nothing where the kept-out folder is a link or isn't there", () => {
	const linked = join(top, "linked");
	symlinkSync(keptOut, linked);
	movedOut("skiff-0a1b2c3d", 40);

	expect(movedOutKept({ dir, keptOut: linked })).toEqual([]);
	expect(movedOutKept({ dir, keptOut: join(top, "none") })).toEqual([]);
});

it("keeps a folder while the tree it came from still stands set aside", async () => {
	movedOut("skiff-0a1b2c3d", 40);
	mkdirSync(join(dir, "skiff-0a1b2c3d"));

	const [one] = movedOutKept({ dir, keptOut });

	expect(await one?.staysFor?.()).toBe(
		"the tree it was moved out of still stands set aside",
	);
});

it("keeps a folder a process works in, and one the machine can't say of", async () => {
	movedOut("skiff-0a1b2c3d", 40);

	const [busy] = movedOutKept({
		dir,
		keptOut,
		busyAmong: async (paths) => new Set(paths),
	});
	const [unsaid] = movedOutKept({
		dir,
		keptOut,
		busyAmong: async () => undefined,
	});
	const [free] = movedOutKept({
		dir,
		keptOut,
		busyAmong: async () => new Set<string>(),
	});

	expect(await busy?.staysFor?.()).toBe("a process works in it");
	expect(await unsaid?.staysFor?.()).toBe(
		"the machine can't say whether a process works in it",
	);
	expect(await free?.staysFor?.()).toBeUndefined();
});

it("takes the folder and its record, and leaves the rest and no mark", async () => {
	const gone = movedOut("skiff-0a1b2c3d", 40);
	const stays = movedOut("tern-0a1b2c3d", 40);

	const [one] = movedOutKept({ dir, keptOut });
	await one?.take();

	expect(existsSync(gone), `${gone} is gone`).toBe(false);
	expect(existsSync(`${gone}.moved`), "its record is gone").toBe(false);
	expect(existsSync(stays), `${stays} stands`).toBe(true);
	expect(readdirSync(keptOut).sort()).toEqual([
		"tern-0a1b2c3d",
		"tern-0a1b2c3d.moved",
	]);
});

it("takes nothing while another sweep's mark stands", async () => {
	const folder = movedOut("skiff-0a1b2c3d", 40);
	mkdirSync(join(keptOut, ".taking"));

	const [one] = movedOutKept({ dir, keptOut });

	expect(() => one?.take()).toThrow("another sweep taking them");
	expect(existsSync(folder), `${folder} stands`).toBe(true);
});
