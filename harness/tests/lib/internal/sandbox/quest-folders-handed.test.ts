/**
 * The scratch a run may write when a caller outside pi hands it a
 * folder: the one its temporary folder names, else the one the folder
 * lies in as written, and never a folder that is no hypha's.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { handedScratch } from "../../../../lib/internal/sandbox/quest-folders.ts";

describe("the scratch of a run handed a folder", () => {
	let base = "";
	let root = "";

	beforeEach(() => {
		base = realpathSync(mkdtempSync(join(tmpdir(), "handed-scratch-")));
		root = join(base, "quest-workspace");
		mkdirSync(join(root, "QEST-1", "tmp"), { recursive: true });
		mkdirSync(join(root, "QEST-2", "clone"), { recursive: true });
		mkdirSync(join(root, ".carrying", "QEST-1"), { recursive: true });
	});

	afterEach(() => {
		rmSync(base, { recursive: true, force: true });
	});

	it("is the one its folder lies in where its temporary folder names none", () => {
		const own = { root, own: join(root, "QEST-2") };
		expect(handedScratch(undefined, join(root, "QEST-2"), root)).toEqual(own);
		expect(
			handedScratch("/tmp", join(root, "QEST-2", "clone"), root),
			"from a folder deeper in it",
		).toEqual(own);
	});

	it("is the one its temporary folder names, wherever its folder lies", () => {
		expect(
			handedScratch(join(root, "QEST-1", "tmp"), join(root, "QEST-2"), root),
		).toEqual({ root, own: join(root, "QEST-1") });
	});

	it("is none for a folder that is no hypha's scratch", () => {
		const none = { root };
		expect(handedScratch(undefined, undefined, root)).toEqual(none);
		expect(handedScratch(undefined, base, root), "outside them").toEqual(none);
		expect(handedScratch(undefined, root, root), "their root").toEqual(none);
		expect(
			handedScratch(undefined, join(root, ".carrying", "QEST-1"), root),
			"the carries' staging",
		).toEqual(none);
		expect(
			handedScratch(undefined, join(root, "QEST-3"), root),
			"a scratch that isn't there",
		).toEqual(none);
	});

	// A session's temporary folder is named by a link in a folder
	// commands write, so the link's name alone names its hypha. A folder
	// is handed by a caller outside the fence, and names one only by
	// where it lies.
	it("is none for a folder named as a hypha's temporary link is", () => {
		const link = join(base, "pi-quest-QEST-1");
		symlinkSync(join(root, "QEST-1", "tmp"), link);
		expect(handedScratch(undefined, link, root)).toEqual({ root });
		expect(handedScratch(link, undefined, root), "as a TMPDIR it is").toEqual({
			root,
			own: join(root, "QEST-1"),
		});
	});

	it("is none where a link stands at the scratch's name", () => {
		symlinkSync(join(root, "QEST-1"), join(root, "QEST-9"));
		expect(handedScratch(undefined, join(root, "QEST-9"), root)).toEqual({
			root,
		});
	});

	it("is found under scratches reached through a link, as written or as it leads", () => {
		symlinkSync(base, join(base, "linked"));
		const through = join(base, "linked", "quest-workspace");
		const own = { root, own: join(root, "QEST-2") };
		expect(handedScratch(undefined, join(through, "QEST-2"), through)).toEqual(
			own,
		);
		expect(handedScratch(undefined, join(root, "QEST-2"), through)).toEqual(
			own,
		);
	});
});
