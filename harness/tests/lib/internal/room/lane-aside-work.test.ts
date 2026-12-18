/**
 * What a folder set aside holds that keeps it aside past its days:
 * every repository in it found, however deep, and asked for a commit
 * no remote's branch holds, a stash and an uncommitted change; and
 * what goes unkept with one whose repositories hold none.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { looseOnly } from "../../../../lib/internal/room/lane-aside-work.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
} from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A folder set aside holding a build, and a clone nine folders deep that holds what its origin does. */
async function aside() {
	const at = folder(made, "aside");
	mkdirSync(join(at, ".tmp"));
	writeFileSync(join(at, "build.bin"), "12345");
	writeFileSync(join(at, ".tmp", "x"), "abc");
	const clone = await cloneAt(
		await bareOrigin(made),
		join(at, "a", "b", "c", "d", "e", "f", "g", "h", "clone"),
	);
	return { at, clone };
}

describe("the work in a folder set aside that no remote has", () => {
	it("is none where each repository, however deep, holds what a remote does: its files outside any repository are counted", async () => {
		const { at } = await aside();

		expect(await looseOnly(exec, at)).toEqual({
			files: 2,
			bytes: 8,
			repositories: 1,
		});
	});

	it("keeps it aside for a commit no remote's branch holds", async () => {
		const { at, clone } = await aside();
		writeFileSync(join(clone, "work.txt"), "unpushed\n");
		await git(clone, "add", "work.txt");
		await git(clone, "commit", "-q", "-m", "work no remote has");

		expect(await looseOnly(exec, at)).toContain(
			`the repository at ${clone} holds commits no remote's branch it views holds, 1 in all`,
		);
	});

	it("keeps it aside for an uncommitted change", async () => {
		const { at, clone } = await aside();
		writeFileSync(join(clone, "work.txt"), "uncommitted\n");

		expect(await looseOnly(exec, at)).toContain(
			`the repository at ${clone} holds uncommitted changes`,
		);
	});

	it("keeps it aside for a stash", async () => {
		const { at, clone } = await aside();
		writeFileSync(join(clone, "work.txt"), "stashed\n");
		await git(clone, "add", "work.txt");
		await git(clone, "stash", "-q");

		expect(await looseOnly(exec, at)).toContain(
			`the repository at ${clone} holds a stash`,
		);
	});

	it("keeps it aside where a repository can't be asked", async () => {
		const { at, clone } = await aside();
		const unasked: Exec = (command, args) =>
			exec(command, args.includes("status") ? ["no-such-verb"] : args);

		expect(await looseOnly(unasked, at)).toContain(
			`the repository at ${clone} couldn't be asked for its uncommitted changes`,
		);
	});

	it("keeps it aside where it can't be looked through", async () => {
		const at = join(folder(made, "aside"), "gone");

		expect(await looseOnly(exec, at)).toContain(
			"it couldn't be looked through whole for work no remote has",
		);
	});
});
