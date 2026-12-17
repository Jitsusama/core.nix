/**
 * The home folder by another name the machine's mount table gives it is
 * the home to strict too: a command may take neither as its own folder
 * to write, nor a folder holding either, and a folder in the home is
 * judged the same by either name.
 */

import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
	type FolderPlace,
	hiddenFolder,
	strictReadsNothingIn,
	unfencedFolder,
} from "../../../../lib/internal/sandbox/unfenced-folder.ts";

describe("a working folder in the home by its other name", () => {
	let base: string;
	let home: string;
	let other: string;
	let place: FolderPlace;

	/** Why strict refuses `folder`, or nothing, on a machine that names the home twice. */
	const refused = (folder: string) =>
		unfencedFolder(folder, home, undefined, place);

	beforeAll(() => {
		base = realpathSync(mkdtempSync(join(tmpdir(), "unfenced-names-")));
		home = join(base, "home");
		// The other name stands for the same folder: only its name is judged.
		other = join(base, "volume", "homes", "someone");
		for (const top of [home, other]) {
			mkdirSync(join(top, ".config"), { recursive: true });
			mkdirSync(join(top, "notes"));
		}
		place = {
			mac: false,
			treesRoot: join(home, ".local/state/trees"),
			hides: [".keys/"],
			homeNames: () => [other],
		};
	});
	afterAll(() => rmSync(base, { recursive: true, force: true }));

	it("is refused as the home is, and so is a folder holding that name", () => {
		expect(refused(home)).toContain("startup files");
		expect(refused(other), "the home by its other name").toContain(
			"startup files",
		);
		expect(
			refused(join(base, "volume")),
			"the folder the whole disk is mounted at",
		).toContain("startup files");
		expect(refused(join(base, "volume", "homes"))).toContain("startup files");
	});

	it("is refused where it lies in what the fence keeps read-only or hides", () => {
		expect(refused(join(home, ".config"))).toContain("read-only");
		expect(refused(join(other, ".config"))).toContain("read-only");
		expect(refused(join(other, ".keys"))).toContain("hides");
		expect(
			hiddenFolder(join(other, ".keys"), home, undefined, place),
			"a hidden folder by the other name",
		).toContain("hides");
	});

	it("is let through where the home's name lets it through", () => {
		expect(refused(join(home, "notes"))).toBeUndefined();
		expect(refused(join(other, "notes"))).toBeUndefined();
		expect(
			refused(join(other, ".local/state/trees/a-tree")),
			"a tree the work tool cut, by the other name",
		).toBeUndefined();
	});

	it("is read by pi's file tools no more than the home is", () => {
		const reads = (folder: string) =>
			strictReadsNothingIn(folder, home, place) ? "nothing" : "its files";
		expect(reads(home)).toBe("nothing");
		expect(reads(other)).toBe("nothing");
		expect(reads(join(base, "volume"))).toBe("nothing");
		expect(reads(join(other, "notes"))).toBe("its files");
	});

	it("is another folder where the table gives the home no such name", () => {
		expect(
			unfencedFolder(other, home, undefined, { ...place, homeNames: () => [] }),
		).toBeUndefined();
	});

	it("names the folder as it was asked for", () => {
		expect(refused(other)).toContain(`write ${other},`);
		expect(refused(join(other, ".config"))).toContain(
			`write ${join(other, ".config")},`,
		);
	});
});
