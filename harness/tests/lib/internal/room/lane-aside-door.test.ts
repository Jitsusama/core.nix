/**
 * The door a repository in a folder set aside is held to before a
 * git of the sweep reads it: open for a clone and a linked tree as
 * git makes them, shut where its settings, by git's own reading in
 * no repository, say an extension that moves its refs, where a
 * commondir does, where a tree's store doesn't name it back, and
 * where the reading fails.
 */

import {
	appendFileSync,
	renameSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { type Exec, spawnExec } from "../../../../lib/core/exec/index.ts";
import { doorOf } from "../../../../lib/internal/room/lane-aside-door.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAt,
	folder,
	removeAll,
} from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** git as the door runs it: in no repository. */
const inNone = spawnExec({ cwd: "/" });

/** A clone in a folder set aside. */
async function clone() {
	const at = join(folder(made, "aside"), "clone");
	await cloneAt(await bareOrigin(made), at);
	return at;
}

/** A store, and a tree linked to it that was cut at `stood` and lies at `at` now. */
async function linked() {
	const store = await cloneAt(
		await bareOrigin(made),
		join(folder(made, "store"), "app"),
	);
	const lanes = folder(made, "lanes");
	const stood = join(lanes, "stood", "src");
	await git(store, "worktree", "add", "-q", "-b", "topic", stood);
	renameSync(join(lanes, "stood"), join(lanes, "aside"));
	const at = join(lanes, "aside", "src");
	return { store, stood, at, entry: join(store, ".git", "worktrees", "src") };
}

describe("the door of a repository in a folder set aside", () => {
	it("opens for a clone as git makes one, its settings read by one git in no repository", async () => {
		const at = await clone();
		const asked: string[][] = [];
		const heard: Exec = (command, args) => {
			asked.push([command, ...args]);
			return inNone(command, args);
		};

		const door = await doorOf(heard, at, []);

		expect(door).toEqual({
			gitDir: join(at, ".git"),
			store: join(at, ".git"),
			linked: false,
			bare: false,
		});
		expect(asked).toEqual([
			[
				"git",
				"config",
				"--file",
				join(at, ".git", "config"),
				"--no-includes",
				"--null",
				"--get-regexp",
				"^(core\\.repositoryformatversion|extensions\\..*)$",
			],
		]);
	});

	it("opens for a repository with no files of its own", async () => {
		const at = await bareOrigin(made);

		expect(await doorOf(inNone, at, [])).toEqual({
			gitDir: at,
			store: at,
			linked: false,
			bare: true,
		});
	});

	it("opens where the settings say only what moves no ref", async () => {
		const at = await clone();
		appendFileSync(
			join(at, ".git", "config"),
			"[core]\n\trepositoryformatversion = 1\n[extensions]\n\tworktreeConfig = true\n\trefStorage = files\n\tobjectFormat = sha1\n\tpreciousObjects = true\n",
		);

		expect(await doorOf(inNone, at, [])).toMatchObject({ linked: false });
	});

	it.each([
		["a ref store in another folder", "refStorage = files:///tmp/other.git"],
		["a ref store of another kind", "refStorage = reftable"],
		["an extension not let by", "partialClone = origin"],
		["an extension with no value", "worktreeConfig"],
		["a value git reads as true and didn't write", "worktreeConfig = yes"],
		[
			"an extension under a name of its own",
			'refStorage = files\n[extensions "x"]\n\tk = v',
		],
	])("is shut where the settings say %s", async (_what, line) => {
		const at = await clone();
		appendFileSync(join(at, ".git", "config"), `[extensions]\n\t${line}\n`);

		expect(await doorOf(inNone, at, [])).toEqual({
			shut: expect.stringContaining(
				"under which no git of the sweep reads a repository",
			),
		});
	});

	it("is shut where the settings say a format's version git wrote none of", async () => {
		const at = await clone();
		await git(at, "config", "core.repositoryformatversion", "2");

		expect(await doorOf(inNone, at, [])).toEqual({
			shut: `its settings at ${join(at, ".git", "config")} say core.repositoryformatversion 2, under which no git of the sweep reads a repository`,
		});
	});

	it("is shut where the settings name no format, or git can't read them", async () => {
		const at = await clone();
		writeFileSync(join(at, ".git", "config"), "[user]\n\tname = nobody\n");
		const none = await doorOf(inNone, at, []);
		writeFileSync(join(at, ".git", "config"), "[core\n");
		const unread = await doorOf(inNone, at, []);

		expect(none).toEqual({
			shut: expect.stringContaining("named no format (git exited 1)"),
		});
		expect(unread).toEqual({
			shut: expect.stringContaining("named no format (fatal: bad config"),
		});
	});

	it("is shut where the settings are no plain file, or its .git is a link", async () => {
		const at = await clone();
		const config = join(at, ".git", "config");
		renameSync(config, join(at, "elsewhere"));
		symlinkSync(join(at, "elsewhere"), config);
		const linkedSettings = await doorOf(inNone, at, []);
		renameSync(join(at, ".git"), join(at, "moved.git"));
		symlinkSync(join(at, "moved.git"), join(at, ".git"));

		expect(linkedSettings).toEqual({
			shut: `its settings at ${config} are no plain file`,
		});
		expect(await doorOf(inNone, at, [])).toEqual({
			shut: "its .git is a link",
		});
	});

	it("is shut where a repository's own git folder holds a commondir", async () => {
		const at = await clone();
		writeFileSync(join(at, ".git", "commondir"), "../../door.git\n");

		expect(await doorOf(inNone, at, [])).toEqual({
			shut: expect.stringContaining("its git folder holds a commondir"),
		});
	});
});

describe("the door of a tree linked to a store elsewhere", () => {
	it("opens by the store's settings where the store names the tree back, where it stood or where it lies", async () => {
		const { store, stood, at, entry } = await linked();
		const open = {
			gitDir: entry,
			store: join(store, ".git"),
			linked: true,
			bare: false,
		};

		expect(await doorOf(inNone, at, [join(stood, ".git")])).toEqual(open);
		writeFileSync(join(entry, "gitdir"), `${join(at, ".git")}\n`);
		expect(
			await doorOf(inNone, at, [join(stood, ".git"), join(at, ".git")]),
		).toEqual(open);
	});

	it("is shut where the store's settings say a ref store in another folder", async () => {
		const { store, stood, at } = await linked();
		appendFileSync(
			join(store, ".git", "config"),
			"[extensions]\n\trefStorage = files:///tmp/other.git\n",
		);

		expect(await doorOf(inNone, at, [join(stood, ".git")])).toEqual({
			shut: expect.stringContaining(
				`its settings at ${join(store, ".git", "config")} say extensions.refstorage files:///tmp/other.git`,
			),
		});
	});

	it.each(["../../door.git", "../../", "../..\n\n"])(
		"is shut where its commondir says %j, not exactly ../..",
		async (said) => {
			const { stood, at, entry } = await linked();
			writeFileSync(join(entry, "commondir"), said);

			expect(await doorOf(inNone, at, [join(stood, ".git")])).toEqual({
				shut: `the commondir of its git folder ${entry} doesn't say exactly ../..`,
			});
		},
	);

	it("is shut where its store names another folder back, or none", async () => {
		const { stood, at, entry } = await linked();

		const other = await doorOf(inNone, at, [join(at, ".git")]);
		rmSync(join(entry, "gitdir"));
		const none = await doorOf(inNone, at, [join(stood, ".git")]);

		const shut = {
			shut: `its entry in its store, ${join(entry, "gitdir")}, doesn't name it back`,
		};
		expect(other).toEqual(shut);
		expect(none).toEqual(shut);
	});

	it("is shut where its .git file leads to no git folder", async () => {
		const { stood, at, entry } = await linked();
		rmSync(entry, { recursive: true });

		expect(await doorOf(inNone, at, [join(stood, ".git")])).toEqual({
			shut: "its .git is no file as git writes one, or leads to no git folder",
		});
	});
});
