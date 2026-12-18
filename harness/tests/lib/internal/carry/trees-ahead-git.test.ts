/**
 * The git a session's trees are cut ahead by
 * (lib/internal/carry/trees-ahead-git.ts), through real git: no hook
 * of the checkout runs at a cut, a checkout whose own settings name
 * a program has its trees left to their arrival, and nothing but a
 * git that names its repository first is run.
 */

import { chmodSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	type TreesAheadAt,
	treesCutFor,
} from "../../../../lib/internal/carry/trees-ahead-asked.ts";
import { noProgramOfTheirs } from "../../../../lib/internal/carry/trees-ahead-git.ts";
import { git } from "../../../support/git-fixture.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import { namedAhead, roomy } from "./support/cut-ahead.ts";
import { bareOrigin, exec, folder, removeAll } from "./support/machines.ts";
import { TREES } from "./support/room.ts";
import { worktreesCarried } from "./support/worktrees-carried.ts";

const made: string[] = [];
afterEach(() => {
	vi.unstubAllEnvs();
	removeAll(made);
});

const { carriedWorktrees, arrivingHome } = worktreesCarried(made);

/** One tree carried from kestrel, and osprey, where it is cut ahead from `checkout`. */
async function cuttingOne() {
	const origin = await bareOrigin(made);
	const { from, handed } = await carriedWorktrees(origin, 1);
	const { home, checkout } = await arrivingHome(origin);
	const at: TreesAheadAt = {
		exec,
		home,
		trees: join(home, TREES),
		workspaces: dirname(dirname(dirname(from))),
		records: folder(made, "state"),
		machine: "osprey",
		now: Date.now(),
		disk: roomy,
	};
	const of = {
		quest: QUEST,
		session: SESSION,
		from: "kestrel",
		trees: namedAhead(handed),
	};
	return { at, home, checkout, of };
}

describe("a tree cut ahead in a checkout that names a program", () => {
	it("runs no hook of that checkout", async () => {
		const { at, home, checkout, of } = await cuttingOne();
		const ran = join(home, "hook-ran");
		const hooks = join(checkout, ".git", "hooks");
		mkdirSync(hooks, { recursive: true });
		writeFileSync(
			join(hooks, "post-checkout"),
			`#!/bin/sh\necho ran > '${ran}'\n`,
		);
		chmodSync(join(hooks, "post-checkout"), 0o755);

		const said = await treesCutFor(of, at);

		expect(said).toMatchObject({ cut: 1, left: 0 });
		expect(
			existsSync(join(home, TREES, "app-0", "README.md")),
			"the tree's files",
		).toBe(true);
		expect(existsSync(ran), "what the hook writes").toBe(false);
	}, 60_000);

	it("is left to its arrival where the checkout's own settings name a filter, saying so", async () => {
		const { at, home, checkout, of } = await cuttingOne();
		await git(checkout, "config", "filter.theirs.smudge", "cat");

		const said = await treesCutFor(of, at);

		expect(said).toMatchObject({ cut: 0, left: 1 });
		expect(said.why?.[0]).toContain("filter.theirs.smudge");
		expect(existsSync(join(home, TREES, "app-0")), "the tree left").toBe(false);
	}, 60_000);
});

describe("what runs through the git a tree is cut ahead by", () => {
	it("is git alone, naming its repository first", async () => {
		const run: string[] = [];
		const through = noProgramOfTheirs(async (command, args) => {
			run.push([command, ...args].join(" "));
			return { code: 0, stdout: "", stderr: "" };
		});

		const shell = await through.exec("sh", ["-c", "true"]);
		const unnamed = await through.exec("git", ["status"]);

		expect(shell).toMatchObject({
			code: 1,
			stderr: "Only git cuts a tree ahead, so sh wasn't run for it.",
		});
		expect(unnamed).toMatchObject({
			code: 1,
			stderr:
				"A git that cuts a tree ahead names its repository first, so this one wasn't run.",
		});
		expect(run).toEqual([]);
		expect(through.kept()).toBeUndefined();
	});

	it("is told to take no hook and to go into no repository within its own", async () => {
		const origin = await bareOrigin(made);
		const { checkout } = await arrivingHome(origin);
		const run: string[][] = [];
		const through = noProgramOfTheirs(async (_, args) => {
			run.push([...args]);
			return { code: 0, stdout: "", stderr: "" };
		});

		await through.exec("git", ["-C", checkout, "status"]);
		await through.exec("git", [
			`--git-dir=${join(checkout, ".git")}`,
			"status",
		]);

		for (const args of run) {
			expect(args).toContain("core.hookspath=/dev/null");
			expect(args).toContain("submodule.recurse=false");
		}
		expect(run[0]?.slice(-3)).toEqual(["-C", checkout, "status"]);
		expect(run[1]?.slice(-2)).toEqual([
			`--git-dir=${join(checkout, ".git")}`,
			"status",
		]);
	}, 60_000);

	it("keeps the helper the machine names in the Nix store, which gives a fetch its login, and no other named by a whole path", async () => {
		const origin = await bareOrigin(made);
		const { home, checkout } = await arrivingHome(origin);
		const machines = join(home, "machine.gitconfig");
		writeFileSync(
			machines,
			[
				'[credential "https://example.com"]',
				"\thelper = /nix/store/abc-helper/bin/helper get",
				'[credential "https://example.org"]',
				"\thelper = /nix/store/../../home/worker/helper",
				'[credential "https://example.net"]',
				`\thelper = ${home}/helper`,
				"",
			].join("\n"),
		);
		vi.stubEnv("GIT_CONFIG_GLOBAL", machines);
		const run: string[][] = [];
		const through = noProgramOfTheirs(async (_, args) => {
			run.push([...args]);
			return { code: 0, stdout: "", stderr: "" };
		});

		await through.exec("git", ["-C", checkout, "fetch"]);

		expect(run[0]?.filter((word) => word.includes(".helper=/"))).toEqual([
			"credential.https://example.com.helper=/nix/store/abc-helper/bin/helper get",
		]);
	}, 60_000);
});
