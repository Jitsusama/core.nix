/**
 * `pi-carry trees-ahead` (lib/internal/carry/trees-ahead-asked.ts),
 * through real git: how it is asked, what of a session's ahead file
 * it reads, the one line it says and what it exits with.
 */

import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	cutAheadRecord,
	type TreesAheadAt,
	treesAheadAnswered,
	treesAheadCounted,
} from "../../../../lib/internal/carry/trees-ahead-asked.ts";
import { standsAhead } from "../../../../lib/internal/carry/trees-ahead-mark.ts";
import { cutAheadRead } from "../../../../lib/internal/carry/trees-ahead-record.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import { namedAhead, roomy } from "./support/cut-ahead.ts";
import { bareOrigin, exec, folder, removeAll } from "./support/machines.ts";
import { TREES } from "./support/room.ts";
import { worktreesCarried } from "./support/worktrees-carried.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carriedWorktrees, arrivingHome } = worktreesCarried(made);

/** A session's `count` worktrees carried from kestrel, and osprey, where they are asked cut ahead. */
async function askedOf(count: number) {
	const origin = await bareOrigin(made);
	const { from, handed } = await carriedWorktrees(origin, count);
	const { home } = await arrivingHome(origin);
	const at: TreesAheadAt = {
		exec,
		home,
		trees: join(home, TREES),
		// The handover lies at <workspaces>/<quest>/handover/<machine>.
		workspaces: dirname(dirname(dirname(from))),
		records: folder(made, "state"),
		machine: "osprey",
		now: Date.now(),
		disk: roomy,
	};
	const file = join(from, `${SESSION}.ahead.json`);
	/** Writes the session's ahead file, naming `trees` under its `trees` key. */
	const names = (trees: unknown) =>
		writeFileSync(
			file,
			JSON.stringify({ session: SESSION, quest: QUEST, trees, other: "x" }),
		);
	/** Asks it of the session, with `values` over those it is asked with. */
	const ask = async (
		values: Record<string, string | undefined> = {},
		positionals: readonly string[] = ["trees-ahead", QUEST],
		marks: { readonly whole?: boolean; readonly dropped?: boolean } = {},
	) => {
		const said: object[] = [];
		const code = await treesAheadAnswered(
			positionals,
			{ session: SESSION, from: "kestrel", ...values },
			at,
			(line) => said.push(line),
			marks,
		);
		return { code, said };
	};
	return { at, home, file, names, ask, named: namedAhead(handed) };
}

describe("pi-carry trees-ahead", () => {
	it("cuts the trees the session's ahead file names and says them counted, on one line", async () => {
		const { at, home, names, ask, named } = await askedOf(2);
		names(named);

		const { code, said } = await ask();

		expect(code).toBe(0);
		expect(said).toEqual([
			{
				kind: "trees-ahead",
				session: SESSION,
				from: "kestrel",
				cut: 2,
				stands: 0,
				left: 0,
				taken: 0,
				kept: 0,
				bytes: expect.any(Number),
			},
		]);
		expect(standsAhead(join(home, TREES, "app-1"), home)?.from).toBe("kestrel");
		expect(
			cutAheadRead(
				cutAheadRecord(at.records, {
					quest: QUEST,
					session: SESSION,
					from: "kestrel",
				}),
			).length,
			"written down in this machine's state, by the machine it runs on",
		).toBe(2);
	}, 60_000);

	it("takes away no tree cut for the session by another hypha's ask, which names none", async () => {
		const { at, home, file, names, ask, named } = await askedOf(2);
		names(named);
		await ask();
		// Another hypha's scratch, whose file names the same session and no tree.
		const others = join(at.workspaces, "QEST-OTHER", "handover", "kestrel");
		mkdirSync(others, { recursive: true });
		writeFileSync(
			join(others, basename(file)),
			JSON.stringify({ session: SESSION, trees: [] }),
		);

		const { code, said } = await ask({}, ["trees-ahead", "QEST-OTHER"]);

		expect(code).toBe(0);
		expect(said).toEqual([expect.objectContaining({ taken: 0, kept: 0 })]);
		expect(standsAhead(join(home, TREES, "app-0"), home)?.session).toBe(
			SESSION,
		);
		expect(standsAhead(join(home, TREES, "app-1"), home)?.session).toBe(
			SESSION,
		);
	}, 60_000);

	it("says those that stand already, asked again, and takes away one named no more", async () => {
		const { home, names, ask, named } = await askedOf(2);
		names(named);
		await ask();
		names(named.slice(0, 1));

		const { code, said } = await ask();

		expect(code).toBe(0);
		expect(said).toEqual([
			expect.objectContaining({ cut: 0, stands: 1, taken: 1, bytes: 0 }),
		]);
		expect(
			existsSync(join(home, TREES, "app-1")),
			"the tree named no more",
		).toBe(false);
	}, 60_000);

	it("takes away every tree it cut where no ahead file stands, or it names no trees", async () => {
		const { home, file, names, ask, named } = await askedOf(2);
		names(named);
		await ask();
		rmSync(file);

		const gone = await ask();

		expect(gone.code).toBe(0);
		expect(gone.said).toEqual([expect.objectContaining({ taken: 2 })]);
		expect(existsSync(join(home, TREES, "app-0")), "a tree taken away").toBe(
			false,
		);

		names(named);
		await ask();
		writeFileSync(file, JSON.stringify({ session: SESSION }));
		const unnamed = await ask();
		expect(unnamed.said).toEqual([expect.objectContaining({ taken: 2 })]);
	}, 60_000);

	it("cuts nothing a file names that is no tree as an arrival would take one, and says why a tree is left", async () => {
		const { home, names, ask, named } = await askedOf(2);
		const [first, second] = named;
		names([
			{ ...first, branch: "--upload-pack=touch" },
			{ ...second, origin: "https://example.com/another.git" },
			"no tree at all",
		]);

		const { code, said } = await ask();

		expect(code).toBe(0);
		expect(said).toEqual([
			expect.objectContaining({
				cut: 0,
				left: 1,
				why: [
					"No checkout the fence guards holds its origin here, so its arrival clones it.",
				],
			}),
		]);
		expect(existsSync(join(home, TREES, "app-0")), "a tree never cut").toBe(
			false,
		);
	}, 60_000);

	it("takes no tree away on a file that stands and is no JSON, or is no plain file, and says it failed", async () => {
		const { home, file, names, ask, named } = await askedOf(2);
		names(named);
		await ask();
		writeFileSync(file, "{ not json");

		const cut = await ask();

		expect(cut.code).toBe(1);
		expect(cut.said).toEqual([
			{
				kind: "failed",
				why: `The trees named ahead for ${SESSION} weren't all cut or taken away: its ahead file is no JSON, or is past the size one is read to, so what stands cut ahead stays as it is`,
			},
		]);
		rmSync(file);
		mkdirSync(file);
		const folder = await ask();
		expect(folder.code).toBe(1);
		expect(folder.said).toEqual([
			{
				kind: "failed",
				why: expect.stringContaining("its ahead file is no plain file"),
			},
		]);
		for (const name of ["app-0", "app-1"]) {
			expect(standsAhead(join(home, TREES, name), home)?.session, name).toBe(
				SESSION,
			);
		}
	}, 60_000);

	it("says no refusal of a git that left no tree uncut, as one in a repository beside the trees is", async () => {
		const { home, names, ask, named } = await askedOf(1);
		names(named);
		// A neighbour the look for a checkout reads, whose settings name a program.
		const beside = join(home, TREES, "beside");
		mkdirSync(beside, { recursive: true });
		await exec("git", ["-C", beside, "init", "-q"]);
		await exec("git", ["-C", beside, "config", "filter.x.smudge", "./smudge"]);

		const { code, said } = await ask();

		expect(code).toBe(0);
		expect(said).toEqual([expect.objectContaining({ cut: 1, left: 0 })]);
		expect(said[0]).not.toHaveProperty("why");
	}, 60_000);

	it("takes away every tree it cut where the landing is dropped, though the file still names them", async () => {
		const { home, names, ask, named } = await askedOf(2);
		names(named);
		await ask();

		const { code, said } = await ask({}, undefined, { dropped: true });

		expect(code).toBe(0);
		expect(said).toEqual([
			{
				kind: "trees-ahead",
				session: SESSION,
				from: "kestrel",
				dropped: true,
				cut: 0,
				stands: 0,
				left: 0,
				taken: 2,
				kept: 0,
				bytes: 0,
			},
		]);
		expect(existsSync(join(home, TREES, "app-0")), "a tree left").toBe(false);
		expect(existsSync(join(home, TREES, "app-1")), "a tree left").toBe(false);
	}, 60_000);

	it("is asked wrongly with no session, another word, a machine that is no name, or this machine", async () => {
		const { ask } = await askedOf(1);
		const how = {
			kind: "failed",
			why: "Say whose trees are cut ahead: pi-carry trees-ahead <hypha> --session <id> --from <machine> [--dropped].",
		};

		expect(await ask({}, undefined, { whole: true })).toEqual({
			code: 64,
			said: [how],
		});
		expect(await ask({ session: undefined })).toEqual({
			code: 64,
			said: [how],
		});
		expect(await ask({ session: "../x" })).toEqual({ code: 64, said: [how] });
		expect(await ask({ to: "skiff" })).toEqual({ code: 64, said: [how] });
		expect(await ask({ from: "a b" })).toEqual({ code: 64, said: [how] });
		expect(await ask({}, ["trees-ahead"])).toEqual({ code: 64, said: [how] });
		expect(await ask({}, ["trees-ahead", "../x"])).toEqual({
			code: 64,
			said: [how],
		});
		expect(await ask({}, ["trees-ahead", QUEST, "more"])).toEqual({
			code: 64,
			said: [how],
		});
		expect(await ask({ from: "osprey" })).toEqual({
			code: 64,
			said: [
				{
					kind: "failed",
					why: `${SESSION} runs on osprey, this machine, where its trees stand already.`,
				},
			],
		});
	}, 60_000);
});

describe("what came of a session's trees named ahead, counted", () => {
	it("counts each kind, sums the bytes of those cut, and says each reason once, three at the most", () => {
		const cut = { cut: "a".repeat(40), at: "2026-12-18T00:00:00.000Z" };

		expect(
			treesAheadCounted([
				{ did: "cut", path: "/t/a", bytes: 5, ...cut },
				{ did: "cut", path: "/t/b", bytes: 7, ...cut },
				{ did: "stands", path: "/t/c" },
				{ did: "left", path: "/t/d", why: "one" },
				{ did: "left", path: "/t/e", why: "one" },
				{ did: "kept", path: "/t/f", why: "two" },
				{ did: "left", path: "/t/g", why: "three" },
				{ did: "left", path: "/t/h", why: "four" },
				{ did: "taken", path: "/t/i" },
			]),
		).toEqual({
			cut: 2,
			stands: 1,
			left: 4,
			taken: 1,
			kept: 1,
			bytes: 12,
			why: ["one", "two", "three"],
		});
		expect(treesAheadCounted([])).toEqual({
			cut: 0,
			stands: 0,
			left: 0,
			taken: 0,
			kept: 0,
			bytes: 0,
		});
	});
});
