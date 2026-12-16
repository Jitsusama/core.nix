/**
 * pi-fence's run on a Mac (lib/internal/fence/fence-run.ts) and the
 * folders its node serves its sockets in: the profile keeps a fenced
 * command from writing, binding, renaming or removing in them, under
 * either kind and whichever folder the run is given, so nothing but a
 * node serves a socket there and the node's word may free a work tree
 * (extensions/work-integration/node-word-frees.ts). The profile is read
 * as sandbox-exec reads it, the last matching rule deciding.
 */

import {
	lstatSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
	type FenceRunAsk,
	fenceRunText,
} from "../../../../lib/internal/fence/fence-run.ts";
import { deciding } from "./support/mac-profile.ts";

describe("a node's socket folders in the fence on a Mac", () => {
	let home: string;
	let account: string;
	let cached: string;
	let temporary: string;

	beforeAll(() => {
		home = realpathSync(mkdtempSync(join(tmpdir(), "fn-")));
		mkdirSync(join(home, "work"), { recursive: true });
		// The account's own folders, as a Mac keeps them outside the home.
		account = realpathSync(mkdtempSync(join(tmpdir(), "fa-")));
		mkdirSync(join(account, "C"));
		mkdirSync(join(account, "T"));
		cached = join(account, "C", "mycelium");
		temporary = join(account, "T", "mycelium");
	});

	afterAll(() => {
		rmSync(home, { recursive: true, force: true });
		rmSync(account, { recursive: true, force: true });
	});

	/** The text of a run on a Mac in `folder`, the home's work folder unless given. */
	const onMac = (kind: FenceRunAsk["kind"], folder = join(home, "work")) => {
		const made = fenceRunText(
			{ kind, folder, words: ["true"] },
			{
				env: {},
				home,
				platform: "darwin",
				sandboxExec: "/usr/bin/sandbox-exec",
				nodeFolders: () => [cached, temporary],
			},
		);
		if (!("text" in made)) throw new Error(JSON.stringify(made));
		return made.text;
	};

	it("makes each folder before the profile names it, for this account alone", () => {
		onMac("fence");

		for (const folder of [cached, temporary]) {
			expect(lstatSync(folder).isDirectory(), folder).toBe(true);
			expect(lstatSync(folder).mode & 0o777, folder).toBe(0o700);
		}
	});

	it("lets no command bind, write, rename or remove in them, under either kind", () => {
		for (const kind of ["fence", "strict"] as const) {
			const text = onMac(kind);
			for (const folder of [cached, temporary]) {
				const said = `${kind}, ${folder}`;
				expect(
					deciding(text, join(folder, "another.sock"), "file-write*"),
					`a new name, ${said}`,
				).toMatch(/^\(deny /);
				expect(
					deciding(text, join(folder, "home.sock"), "file-write-unlink"),
					`the node's own socket, ${said}`,
				).toMatch(/^\(deny /);
				expect(
					deciding(text, folder, "file-write-unlink"),
					`the folder itself, ${said}`,
				).toBe(`(deny file-write-unlink (literal "${folder}"))`);
				expect(
					deciding(text, join(folder, "home.sock"), "file-read*"),
					`reading it, ${said}`,
				).toMatch(/^\(allow /);
			}
		}
	});

	it("lets no folder above them be renamed or removed, up to the root", () => {
		const text = onMac("fence");

		for (const held of [cached, temporary]) {
			for (let above = dirname(held); above !== "/"; above = dirname(above)) {
				expect(text, above).toContain(
					`(deny file-write-unlink (literal "${above}"))`,
				);
			}
		}
	});

	// A run given the account's temporary folder to write, as a strict
	// run may be, is granted it whole after the mounts: the node's folder
	// in it is closed again after that grant.
	it("keeps them closed to a run whose own folder holds them", () => {
		for (const kind of ["fence", "strict"] as const) {
			const text = onMac(kind, join(account, "T"));

			// No rule at all is the profile's `(allow default)`, as the
			// fence kind leaves a folder outside the home.
			expect(
				deciding(text, join(account, "T", "its-own"), "file-write*") ??
					"(allow default)",
				`${kind} writes its folder`,
			).toMatch(/^\(allow /);
			expect(
				deciding(text, join(temporary, "another.sock"), "file-write*"),
				`${kind} writes no socket beside the node's`,
			).toMatch(/^\(deny /);
		}
	});
});
