/**
 * The folders a Mac's node serves its sockets in, as the fence that
 * keeps them and the rule that trusts them both name them
 * (lib/internal/fence/fence-node-folders.ts).
 */

import {
	lstatSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	macNodeFolders,
	makeNodeFoldersFirst,
} from "../../../../lib/internal/fence/fence-node-folders.ts";

describe("the folders a Mac's node serves its sockets in", () => {
	let account: string;

	beforeEach(() => {
		account = realpathSync(mkdtempSync(join(tmpdir(), "node-folders-")));
		mkdirSync(join(account, "C"));
		mkdirSync(join(account, "T"));
	});

	afterEach(() => {
		rmSync(account, { recursive: true, force: true });
	});

	it("are the node's folder of the account's cache folder and of its temporary one", () => {
		expect(
			macNodeFolders("darwin", () => [join(account, "C"), join(account, "T")]),
		).toEqual([join(account, "C", "mycelium"), join(account, "T", "mycelium")]);
	});

	it("are none off a Mac, whatever the system would name", () => {
		expect(
			macNodeFolders("linux", () => [join(account, "C"), join(account, "T")]),
		).toEqual([]);
	});

	// getconf ends a folder with a slash and names it through `/var`, a
	// link, while a rule and a socket's real place name it past both.
	it("name each past its links and without the slash the system ends it with", () => {
		const named = join(account, "named");
		symlinkSync(join(account, "C"), named);

		expect(macNodeFolders("darwin", () => [`${named}/`])).toEqual([
			join(account, "C", "mycelium"),
		]);
	});

	it("leave out a folder the system won't name or that isn't there, and name one once", () => {
		expect(
			macNodeFolders("darwin", () => [
				undefined,
				join(account, "gone"),
				join(account, "T"),
				join(account, "T"),
			]),
		).toEqual([join(account, "T", "mycelium")]);
	});

	it("are made first where not there, for this account alone, and a link is left a link", () => {
		const missing = join(account, "C", "mycelium");
		const link = join(account, "T", "mycelium");
		symlinkSync(join(account, "elsewhere"), link);

		makeNodeFoldersFirst([missing, link]);

		expect(lstatSync(missing).isDirectory(), "the missing one is made").toBe(
			true,
		);
		expect(lstatSync(missing).mode & 0o777).toBe(0o700);
		expect(lstatSync(link).isSymbolicLink(), "the link stays a link").toBe(
			true,
		);
		expect(
			lstatSync(join(account, "elsewhere"), { throwIfNoEntry: false }),
			"nothing is made where the link leads",
		).toBeUndefined();
	});

	it("leave a folder already there as it is", () => {
		const there = join(account, "C", "mycelium");
		mkdirSync(there, { mode: 0o750 });

		makeNodeFoldersFirst([there]);

		expect(lstatSync(there).mode & 0o777).toBe(0o750);
	});
});
