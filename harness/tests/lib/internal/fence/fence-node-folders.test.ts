/**
 * The folders a Mac's node serves its sockets in, as the fence that
 * keeps them and the rule that trusts them both name them, and what
 * refuses a run whose fence couldn't keep them
 * (lib/internal/fence/fence-node-folders.ts).
 */

import {
	chmodSync,
	lstatSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	macNodeFolders,
	type NodeFolderDisk,
	nodeFoldersToKeep,
	unkeptNodeFolder,
} from "../../../../lib/internal/fence/fence-node-folders.ts";

describe("the folders a Mac's node serves its sockets in", () => {
	let account: string;

	/** What getconf names: the cache folder as `cache`, the temporary one as `temporary`. */
	const naming =
		(cache: string | undefined, temporary: string | undefined) =>
		(name: string) =>
			name === "DARWIN_USER_CACHE_DIR" ? cache : temporary;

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
			macNodeFolders("darwin", naming(join(account, "C"), join(account, "T"))),
		).toEqual([join(account, "C", "mycelium"), join(account, "T", "mycelium")]);
	});

	it("are none off a Mac, whatever the system would name", () => {
		expect(
			macNodeFolders("linux", naming(join(account, "C"), join(account, "T"))),
		).toEqual([]);
	});

	// getconf ends a folder with a slash and names it through `/var`, a
	// link of the system's, while a rule and a socket's real place name
	// it past both.
	it("name each past the links above it and without the slash the system ends it with", () => {
		mkdirSync(join(account, "private"));
		mkdirSync(join(account, "private", "C"));
		symlinkSync(join(account, "private"), join(account, "var"));

		expect(
			macNodeFolders(
				"darwin",
				naming(`${join(account, "var", "C")}/`, `${join(account, "T")}/`),
			),
		).toEqual([
			join(account, "private", "C", "mycelium"),
			join(account, "T", "mycelium"),
		]);
	});

	it("name one once where the system names both folders alike", () => {
		expect(
			macNodeFolders("darwin", naming(join(account, "T"), join(account, "T"))),
		).toEqual([join(account, "T", "mycelium")]);
	});

	// A fence that kept one of the two alone would leave a node's socket
	// in the other to a command, so neither is named without the other.
	it("are not named where the system won't name one, saying which", () => {
		expect(
			macNodeFolders("darwin", naming(join(account, "C"), undefined)),
		).toEqual({
			unnamed:
				"the system didn't name the account's temporary folder (getconf DARWIN_USER_TEMP_DIR), and is asked again 30 seconds on",
		});
		expect(
			macNodeFolders("darwin", naming(join(account, "gone"), undefined)),
		).toEqual({
			unnamed: `the account's cache folder, ${join(account, "gone")} isn't there`,
		});
	});

	// The fence holds the names from the root to where a folder resolved,
	// so a link at an account folder's own name is held by nothing: a
	// command could swing it to a folder of its own, and the rule would
	// follow it there.
	it("are not named where an account folder's own name is a link", () => {
		mkdirSync(join(account, "elsewhere"));
		symlinkSync(join(account, "elsewhere"), join(account, "linked"));

		expect(
			macNodeFolders(
				"darwin",
				naming(`${join(account, "linked")}/`, join(account, "T")),
			),
		).toEqual({
			unnamed: `the account's cache folder, ${join(account, "linked")} is a link, not a folder`,
		});
	});

	// A Mac's disk opens a name in any case, and its fence judges by the
	// one the disk holds.
	it("name an account folder as the disk spells it", () => {
		const folding: NodeFolderDisk = {
			kind: () => "folder",
			spelled: (path) => path.replace("/a/c", "/a/C"),
		};

		expect(macNodeFolders("darwin", naming("/a/c/", "/a/T/"), folding)).toEqual(
			["/a/C/mycelium", "/a/T/mycelium"],
		);
	});

	it("keep a folder that stands at its name, spelled as the disk spells it", () => {
		const there = join(account, "C", "mycelium");
		mkdirSync(there);

		expect(unkeptNodeFolder(there)).toBeUndefined();
	});

	it("keep nothing behind a link, a file, or a name not there", () => {
		const link = join(account, "C", "mycelium");
		const file = join(account, "T", "mycelium");
		mkdirSync(join(account, "elsewhere"));
		symlinkSync(join(account, "elsewhere"), link);
		writeFileSync(file, "");

		expect(unkeptNodeFolder(link)).toBe(`${link} is a link, not a folder`);
		expect(unkeptNodeFolder(file)).toBe(`${file} is a file, not a folder`);
		expect(unkeptNodeFolder(join(account, "gone"))).toBe(
			`${join(account, "gone")} isn't there`,
		);
	});

	// A folder left there under another case is the one a node serves in,
	// and no rule naming `mycelium` matches what the disk calls `Mycelium`.
	it("keep nothing in a folder the disk spells otherwise", () => {
		const otherwise: NodeFolderDisk = {
			kind: () => "folder",
			spelled: () => "/a/C/Mycelium",
		};

		expect(unkeptNodeFolder("/a/C/mycelium", otherwise)).toBe(
			"/a/C/mycelium is spelled /a/C/Mycelium on the disk",
		);
	});

	describe("for a run's fence", () => {
		it("are made first where not there, for this account alone", () => {
			const cached = join(account, "C", "mycelium");
			const temporary = join(account, "T", "mycelium");

			expect(nodeFoldersToKeep([cached, temporary])).toEqual([
				cached,
				temporary,
			]);
			for (const folder of [cached, temporary]) {
				expect(lstatSync(folder).isDirectory(), folder).toBe(true);
				expect(lstatSync(folder).mode & 0o777, folder).toBe(0o700);
			}
		});

		it("are left as they are where already there", () => {
			const there = join(account, "C", "mycelium");
			mkdirSync(there);
			// Set outright, since a folder is made under the runner's umask.
			chmodSync(there, 0o750);

			expect(nodeFoldersToKeep([there])).toEqual([there]);
			expect(lstatSync(there).mode & 0o777).toBe(0o750);
		});

		// A rule on a link names where it leads: a read of that laid after
		// the fence's hides, and a node's folder nothing keeps.
		it("refuse the run over a link at a folder's name, which is left a link", () => {
			const link = join(account, "T", "mycelium");
			symlinkSync(join(account, "elsewhere"), link);

			expect(nodeFoldersToKeep([link])).toEqual({
				refused: expect.stringContaining(
					`the fence won't start: ${link} is a link, not a folder, so the folders a node serves its sockets in can't be kept from this command.`,
				),
			});
			expect(lstatSync(link).isSymbolicLink(), "the link stays").toBe(true);
			expect(
				lstatSync(join(account, "elsewhere"), { throwIfNoEntry: false }),
				"nothing is made where the link leads",
			).toBeUndefined();
		});

		it("refuse the run where a folder couldn't be made", () => {
			const under = join(account, "gone", "mycelium");

			expect(nodeFoldersToKeep([under])).toEqual({
				refused: expect.stringContaining(`${under} isn't there`),
			});
		});

		// A fenced session reads the refusal and can neither look outside
		// its fence nor restart a node, so it is told who can.
		it("say who the refusal is for: a session outside a fence, never the person", () => {
			const refused = nodeFoldersToKeep({ unnamed: "a name is a link" });

			expect(refused).toEqual({
				refused: expect.stringContaining(
					"That is for a session outside a fence on this machine, never the person: reach one by a need about the Mac's node folders,",
				),
			});
		});

		it("refuse the run where the folders couldn't be named, making none", () => {
			expect(
				nodeFoldersToKeep({ unnamed: "the system didn't name one" }),
			).toEqual({
				refused: expect.stringContaining(
					"the fence won't start: the system didn't name one, so the folders",
				),
			});
			expect(
				lstatSync(join(account, "C", "mycelium"), { throwIfNoEntry: false }),
			).toBeUndefined();
		});
	});
});
