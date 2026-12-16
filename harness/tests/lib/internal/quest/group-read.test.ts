/**
 * What lies under a record's attachments is read by the folder's group
 * where the folder is shared by group: a file laid there owner-only is
 * one the machine's node, which reads the record as that group, never
 * carries to the machine the person reads it on.
 */

import {
	chmodSync,
	chownSync,
	linkSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	renameSync,
	rmSync,
	statSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { giveTheGroupItsRead } from "../../../../lib/internal/quest/group-read.ts";

/** A folder its group shares: files made in it take its group. */
const SHARED = 0o2770;

let root: string;
let attachments: string;

/** Lay a file under the attachments at `mode`, whatever the run's mask. */
function lay(rel: string, mode: number, under = attachments): string {
	const path = join(under, rel);
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(path, "x\n");
	chmodSync(path, mode);
	return path;
}

/** The permission bits of `path`. */
function bits(path: string): number {
	return statSync(path).mode & 0o7777;
}

/** A group this account is in other than the one `path` has, if any. */
function anotherGroup(path: string): number | undefined {
	const has = statSync(path).gid;
	return process.getgroups?.().find((group) => group !== has);
}

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "group-read-"));
	attachments = join(root, "attachments");
	mkdirSync(attachments);
	chmodSync(attachments, SHARED);
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

describe("the group's read of a shared record's attachments", () => {
	it("gives the group its read of a file laid owner-only, at any depth", () => {
		const shot = lay("shot.png", 0o600);
		const deep = lay("journey/day/note.md", 0o600);
		chmodSync(join(attachments, "journey"), SHARED);
		chmodSync(join(attachments, "journey/day"), SHARED);
		expect(giveTheGroupItsRead(attachments)).toBe(2);
		expect(bits(shot)).toBe(0o640);
		expect(bits(deep)).toBe(0o640);
	});

	it("keeps a file's other bits, and counts none that the group already reads", () => {
		const run = lay("run.sh", 0o700);
		const read = lay("read.md", 0o640);
		const written = lay("written.md", 0o660);
		expect(giveTheGroupItsRead(attachments)).toBe(1);
		expect(bits(run)).toBe(0o740);
		expect(bits(read)).toBe(0o640);
		expect(bits(written)).toBe(0o660);
	});

	it("opens a folder copied in owner-only to the group, and what it holds", () => {
		const held = lay("bundle/dom.html", 0o600);
		chmodSync(join(attachments, "bundle"), 0o700);
		expect(giveTheGroupItsRead(attachments)).toBe(2);
		expect(bits(join(attachments, "bundle"))).toBe(0o750);
		expect(bits(held)).toBe(0o640);
	});

	it("gives nothing where the folder isn't shared by group", () => {
		const shot = lay("shot.png", 0o600);
		for (const mode of [0o700, 0o755, 0o2700]) {
			chmodSync(attachments, mode);
			expect(giveTheGroupItsRead(attachments), mode.toString(8)).toBe(0);
			expect(bits(shot), mode.toString(8)).toBe(0o600);
		}
	});

	it("leaves a link as it is, and what it leads to", () => {
		const outside = lay("secret", 0o600, join(root, "elsewhere"));
		chmodSync(join(root, "elsewhere"), 0o700);
		symlinkSync(outside, join(attachments, "to-a-file"));
		symlinkSync(join(root, "elsewhere"), join(attachments, "to-a-folder"));
		expect(giveTheGroupItsRead(attachments)).toBe(0);
		expect(bits(outside)).toBe(0o600);
		expect(bits(join(root, "elsewhere"))).toBe(0o700);
	});

	it("leaves what a folder swapped for a link after its listing leads to, and says so", () => {
		const bundle = join(attachments, "bundle");
		lay("bundle/dom.html", 0o640);
		chmodSync(bundle, SHARED);
		const key = lay("key", 0o600, join(root, "elsewhere"));
		const left: string[][] = [];
		const given = giveTheGroupItsRead(attachments, {
			list: (dir) => {
				if (dir === bundle) {
					renameSync(bundle, join(root, "set-aside"));
					symlinkSync(join(root, "elsewhere"), bundle);
				}
				return readdirSync(dir);
			},
			left: (path, why) => left.push([path, why]),
		});
		expect(given).toBe(0);
		expect(bits(key)).toBe(0o600);
		expect(left).toEqual([
			[join(bundle, "key"), "it lies outside the attachments"],
		]);
	});

	it("leaves a file that has another name, wherever that is, and says so", () => {
		const key = lay("key", 0o600, join(root, "elsewhere"));
		const second = join(attachments, "second-name");
		linkSync(key, second);
		const left: string[][] = [];
		const given = giveTheGroupItsRead(attachments, {
			left: (path, why) => left.push([path, why]),
		});
		expect(given).toBe(0);
		expect(bits(key)).toBe(0o600);
		expect(left).toEqual([[second, "it has another name"]]);
	});

	it("leaves a file or folder named for a secret, which no node hands on", () => {
		const key = lay("id_ed25519", 0o600);
		const token = lay("api-token.txt", 0o600);
		const held = lay("credentials/note.md", 0o600);
		chmodSync(join(attachments, "credentials"), 0o700);
		expect(giveTheGroupItsRead(attachments)).toBe(0);
		expect([key, token, held].map(bits)).toEqual([0o600, 0o600, 0o600]);
		expect(bits(join(attachments, "credentials"))).toBe(0o700);
	});

	it("leaves alone what a write in flight keeps under a dotted name", () => {
		const staged = lay(".writing/note.md.tmp", 0o600);
		expect(giveTheGroupItsRead(attachments)).toBe(0);
		expect(bits(staged)).toBe(0o600);
	});

	it("gives nothing where there are no attachments, or they are a file", () => {
		expect(giveTheGroupItsRead(join(root, "none"))).toBe(0);
		expect(giveTheGroupItsRead(lay("plain", 0o600))).toBe(0);
	});

	// Wants an account in two groups, so a file can stand in a group
	// other than its folder's, as one moved in from a temp folder does.
	it.skipIf(anotherGroup(tmpdir()) === undefined)(
		"moves a file moved in under another group to the folder's own",
		() => {
			const moved = lay("moved.png", 0o640);
			const other = anotherGroup(attachments) ?? -1;
			chownSync(moved, statSync(moved).uid, other);
			expect(giveTheGroupItsRead(attachments)).toBe(1);
			expect(statSync(moved).gid).toBe(statSync(attachments).gid);
			expect(bits(moved)).toBe(0o640);
		},
	);
});
