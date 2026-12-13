/**
 * The one ref that names the newest main a gate or a net judged whole,
 * and the script that alone moves it: forward along main's landings
 * for as long as each one's tree is one a run recorded, never back,
 * and never to or over a main no run judged.
 */

import { execFile, execFileSync } from "node:child_process";
import {
	chmodSync,
	copyFileSync,
	existsSync,
	mkdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterAll, afterEach, describe, expect, it } from "vitest";
import {
	bareOrigin,
	cloneAt,
	commit,
	folder,
	removeAll,
} from "../lib/internal/carry/support/machines.ts";
import { git, withoutGitSettings } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs changes alone.
import "../../scripts/judged-main.sh";
import {
	folderRead,
	scriptsAtTop,
	scriptsReading,
} from "./support/gate-folder.ts";

/**
 * The script as it reads a package that is its repository's top, so
 * these cases read the same whichever way the gates' word for the
 * package's folder stands (support/gate-folder.ts).
 */
const SCRIPT = join(scriptsAtTop(), "judged-main.sh");
const REF = "refs/judged/main";

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

/** A machine a gate runs on: a clone of an origin, and its list of trees. */
interface Machine {
	readonly origin: string;
	readonly clone: string;
	readonly list: string;
}

async function machine(): Promise<Machine> {
	const origin = await bareOrigin(made);
	const clone = await cloneAt(origin, join(folder(made, "gate"), "clone"));
	return { origin, clone, list: join(folder(made, "state"), "judged-trees") };
}

/** What the script said and how it ended. */
interface Said {
	readonly code: number;
	readonly out: string;
	readonly err: string;
}

/** The git the script would find, for a stand-in that runs it. */
const GIT = execFileSync("bash", ["-c", "command -v git"], {
	encoding: "utf8",
}).trim();

/**
 * Runs the script on `on` with `words`, from `cwd` where one is named,
 * told `more` over what every run is told: none of the person's git
 * settings, no remote or state folder the suite was started with, and
 * no maintenance left running in a folder the case then removes. It
 * is the script at `script`, where a case runs another than the one
 * that reads the package as its repository's top.
 */
function run(
	on: Machine,
	words: string[],
	cwd = on.clone,
	more: Record<string, string | undefined> = {},
	script = SCRIPT,
): Promise<Said> {
	const {
		JUDGED_MAIN_REMOTE: _remote,
		XDG_STATE_HOME: _state,
		...inherited
	} = withoutGitSettings(process.env);
	return new Promise((resolve) => {
		execFile(
			"bash",
			[script, ...words],
			{
				cwd,
				env: {
					...inherited,
					GIT_CONFIG_GLOBAL: "/dev/null",
					GIT_CONFIG_NOSYSTEM: "1",
					GIT_CONFIG_COUNT: "1",
					GIT_CONFIG_KEY_0: "maintenance.auto",
					GIT_CONFIG_VALUE_0: "false",
					JUDGED_MAIN_TREES: on.list,
					...more,
				},
			},
			(error, out, err) => {
				const code = typeof error?.code === "number" ? error.code : 0;
				resolve({ code: error ? code || 1 : 0, out, err });
			},
		);
	});
}

/** A landing on origin's main holding `file`: its commit and its tree. */
async function landing(
	on: Machine,
	file: string,
): Promise<{ commit: string; tree: string }> {
	const id = await commit(on.clone, file, `${file}\n`);
	await git(on.clone, "push", "-q", "origin", "HEAD:main");
	return { commit: id, tree: await git(on.clone, "rev-parse", `${id}^{tree}`) };
}

/** The commit origin's ref names, by its whole name alone, or nothing. */
const named = (on: Machine) =>
	git(on.origin, "show-ref", "--verify", "-s", REF).catch(() => "");

const lines = (on: Machine) =>
	existsSync(on.list)
		? readFileSync(on.list, "utf8").split("\n").filter(Boolean)
		: [];

describe("a tree a run judged, recorded", () => {
	it("is written into the machine's list once, however often it is said", async () => {
		const on = await machine();
		const { tree } = await landing(on, "one");

		const first = await run(on, ["record", tree]);
		const again = await run(on, ["record", tree]);

		expect([first.code, again.code, lines(on)]).toEqual([0, 0, [tree]]);
		expect(first.out, "says where it was written").toContain(on.list);
		expect(again.out).toContain("already");
	});

	it("is kept in the account's state folder where no list is named", async () => {
		const on = await machine();
		const { tree } = await landing(on, "one");
		const state = folder(made, "state-home");

		const said = await run(on, ["record", tree], on.clone, {
			JUDGED_MAIN_TREES: undefined,
			XDG_STATE_HOME: state,
		});

		expect([
			said.code,
			readFileSync(
				join(state, "pi", "agentic-harness.pi", "judged-trees"),
				"utf8",
			),
		]).toEqual([0, `${tree}\n`]);
	});

	it.each([
		["nothing", []],
		["a short id", ["abc1234"]],
		["a branch's name", ["main"]],
		["an id a letter too long", ["a".repeat(41)]],
		["an id in capitals", ["A".repeat(40)]],
	])(
		"is refused where it is %s, and nothing is written",
		async (_what, words) => {
			const on = await machine();

			const said = await run(on, ["record", ...words]);

			expect([said.code, lines(on)]).toEqual([1, []]);
			expect(said.err).toContain("judged-main.sh record TREE");
		},
	);

	it("keeps the list to its newest two thousand", async () => {
		const on = await machine();
		const { tree } = await landing(on, "one");
		const old = Array.from({ length: 2000 }, (_, at) =>
			at.toString(16).padStart(40, "0"),
		);
		writeFileSync(on.list, `${old.join("\n")}\n`);

		await run(on, ["record", tree]);

		expect([lines(on).length, lines(on)[0], lines(on).at(-1)]).toEqual([
			2000,
			old[1],
			tree,
		]);
	});
});

describe("the ref that names the newest judged main, moved", () => {
	it("names nothing while no tree is recorded on the machine", async () => {
		const on = await machine();
		await landing(on, "one");

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, ""]);
		expect(said.out).toContain("no tree is recorded");
	});

	it("names the main whose tree a net recorded", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, one.commit]);
		expect(said.out).toContain(`moved from nothing to ${one.commit}`);
	});

	it("names the newest of the mains whose trees were recorded", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await landing(on, "two");
		const three = await landing(on, "three");
		await landing(on, "four");
		await run(on, ["record", one.tree]);
		await run(on, ["record", three.tree]);

		await run(on, ["move"]);

		expect(await named(on)).toBe(three.commit);
	});

	it("is never moved back by a run that ends after a newer main's", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		const two = await landing(on, "two");
		await run(on, ["record", two.tree]);
		await run(on, ["move"]);
		await run(on, ["record", one.tree]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, two.commit]);
		expect(said.out).toContain(`stays at ${two.commit}`);
	});

	it("names a landing whose tree a gate judged before it landed, with no net", async () => {
		const on = await machine();
		await landing(on, "one");
		// The head's merge with main, as a gate judges it before it lands.
		await git(on.clone, "checkout", "-q", "-b", "head");
		const head = await commit(on.clone, "head", "head\n");
		const judged = await git(on.clone, "rev-parse", `${head}^{tree}`);
		await run(on, ["record", judged]);
		const before = await run(on, ["move"]);
		const still = await named(on);
		await git(on.clone, "checkout", "-q", "main");
		await git(on.clone, "merge", "-q", "--no-ff", "-m", "land", "head");
		await git(on.clone, "push", "-q", "origin", "HEAD:main");
		const landed = await git(on.clone, "rev-parse", "HEAD");

		await run(on, ["move"]);

		expect([before.code, still, await named(on)]).toEqual([0, "", landed]);
	});

	it("names no commit that main reaches by a second parent alone", async () => {
		const on = await machine();
		await landing(on, "one");
		await git(on.clone, "checkout", "-q", "-b", "head");
		const head = await commit(on.clone, "head", "head\n");
		await git(on.clone, "checkout", "-q", "main");
		await commit(on.clone, "two", "two\n");
		await git(on.clone, "merge", "-q", "--no-ff", "-m", "land", "head");
		await git(on.clone, "push", "-q", "origin", "HEAD:main");
		await run(on, [
			"record",
			await git(on.clone, "rev-parse", `${head}^{tree}`),
		]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, ""]);
	});

	it("moves on from where it stands once a newer main is judged", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);
		await run(on, ["move"]);
		const two = await landing(on, "two");
		await run(on, ["record", two.tree]);

		const said = await run(on, ["move"]);

		expect(await named(on)).toBe(two.commit);
		expect(said.out).toContain(`moved from ${one.commit} to ${two.commit}`);
	});

	// A run judges what a landing brought against the main before it, so
	// the tree it records is proven only where that main was too.
	it("steps over no main that no run judged, and moves past it once one has", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);
		await run(on, ["move"]);
		const two = await landing(on, "two");
		const three = await landing(on, "three");
		await run(on, ["record", three.tree]);

		const held = await run(on, ["move"]);
		const stood = await named(on);
		await run(on, ["record", two.tree]);
		const moved = await run(on, ["move"]);

		expect([held.code, stood]).toEqual([0, one.commit]);
		expect(held.out).toContain(`stays at ${one.commit}`);
		expect(held.out).toContain(`${two.commit}, the main next ahead of it`);
		expect(held.out).toContain(`git push origin :${REF}`);
		expect(moved.out).toContain(`moved from ${one.commit} to ${three.commit}`);
	});

	it("refuses to move a ref that names a commit main doesn't hold", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await git(on.clone, "checkout", "-q", "-b", "stray");
		const stray = await commit(on.clone, "stray", "stray\n");
		await git(on.clone, "push", "-q", "origin", `${stray}:${REF}`);
		await run(on, ["record", one.tree]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([1, stray]);
		expect(said.err).toContain("doesn't hold");
		expect(said.err, "says what takes it away").toContain(`:${REF}`);
	});

	it("reads main as the branch, whatever tag shares its name", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await git(on.clone, "checkout", "-q", "-b", "stray");
		const stray = await commit(on.clone, "stray", "stray\n");
		await git(on.clone, "push", "-q", "origin", `${stray}:refs/tags/main`);
		await run(on, [
			"record",
			await git(on.clone, "rev-parse", `${stray}^{tree}`),
		]);
		await run(on, ["record", one.tree]);

		await run(on, ["move"]);

		expect(await named(on)).toBe(one.commit);
	});

	it("pushes to no branch whose name ends as the ref's does", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		const two = await landing(on, "two");
		// Git sends a push of the ref to this branch while the ref isn't there.
		const branch = `refs/heads/${REF}`;
		await git(on.clone, "push", "-q", "origin", `${one.commit}:${branch}`);
		await run(on, ["record", two.tree]);

		const said = await run(on, ["move"]);

		expect([
			said.code,
			await named(on),
			await git(on.origin, "rev-parse", branch),
		]).toEqual([1, "", one.commit]);
		expect(said.err).toContain(branch);
	});

	it("reads the ref by its whole name, whatever branch ends the same", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		const two = await landing(on, "two");
		await git(on.origin, "update-ref", REF, two.commit);
		await git(on.origin, "update-ref", `refs/heads/${REF}`, one.commit);

		const said = await run(on, ["read", on.origin]);

		expect([said.code, said.out.trim()]).toEqual([0, two.commit]);
	});

	it("reads each landing's own tree, whatever the clone holds in its place", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await git(on.clone, "checkout", "-q", "-b", "stray");
		const stray = await commit(on.clone, "stray", "stray\n");
		await git(on.clone, "replace", one.commit, stray);
		await run(on, [
			"record",
			await git(on.clone, "rev-parse", `${stray}^{tree}`),
		]);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, ""]);
	});

	it("is never moved back by a machine whose list holds an older main alone", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		const two = await landing(on, "two");
		await run(on, ["record", two.tree]);
		await run(on, ["move"]);
		const other = { ...on, list: join(folder(made, "other"), "judged-trees") };
		await run(other, ["record", one.tree]);

		const said = await run(other, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, two.commit]);
	});

	it("leaves the ref where another run moved it between its read and its push", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);
		await run(on, ["move"]);
		const two = await landing(on, "two");
		const three = await landing(on, "three");
		await run(on, ["record", two.tree]);
		// A git that moves origin's ref ahead just as the script's push begins.
		const bin = folder(made, "bin");
		writeFileSync(
			join(bin, "git"),
			`#!/usr/bin/env bash\ncase " $* " in *" push "*) "${GIT}" -C "${on.origin}" update-ref ${REF} ${three.commit} ;; esac\nexec "${GIT}" "$@"\n`,
		);
		chmodSync(join(bin, "git"), 0o755);

		const said = await run(on, ["move"], on.clone, {
			PATH: `${bin}:${process.env.PATH}`,
		});

		expect([said.code, await named(on)]).toEqual([0, three.commit]);
		expect(said.out).toContain("by another run");
	});

	it("ends 1, the ref where it was, where origin refuses the push", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);
		// A lock left on the ref in origin, which no push gets past.
		mkdirSync(join(on.origin, "refs", "judged"), { recursive: true });
		writeFileSync(join(on.origin, "refs", "judged", "main.lock"), "");

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([1, ""]);
		expect(said.err).toContain("refused the push");
	});

	it("reads and moves by the remote it is told, an address as well as a name", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);
		await git(on.clone, "remote", "set-url", "origin", join(on.origin, "gone"));

		const said = await run(on, ["move"], on.clone, {
			JUDGED_MAIN_REMOTE: on.origin,
		});

		expect([said.code, await named(on)]).toEqual([0, one.commit]);
	});

	it("takes no remote that opens with a dash, which git reads as an option", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);

		const moved = await run(on, ["move"], on.clone, {
			JUDGED_MAIN_REMOTE: "--upload-pack=true",
		});
		const read = await run(on, ["read", "--upload-pack=true"]);

		expect([moved.code, read.code, await named(on)]).toEqual([1, 1, ""]);
		expect(moved.err).toContain("opens with a dash");
		expect(read.err).toContain("opens with a dash");
	});

	it("runs none of the clone's hooks, which a session there could write", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);
		const hooks = join(on.clone, ".git", "hooks");
		mkdirSync(hooks, { recursive: true });
		writeFileSync(join(hooks, "pre-push"), "#!/bin/sh\nexit 1\n");
		chmodSync(join(hooks, "pre-push"), 0o755);

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([0, one.commit]);
	});

	it("shows no sign-in an address carries", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);

		// Nothing listens there, so the asking fails at once.
		const said = await run(on, ["move"], on.clone, {
			JUDGED_MAIN_REMOTE: "http://kestrel:hunter2@127.0.0.1:9/harness",
		});

		expect([said.code, await named(on)]).toEqual([1, ""]);
		expect(said.err).toContain("http://127.0.0.1:9/harness");
		expect(said.err).not.toContain("hunter2");
	});

	it("stays where it sits off main's landings until each main beside it and the one that brought it in are judged", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await git(on.clone, "checkout", "-q", "-b", "head");
		const head = await commit(on.clone, "head", "head\n");
		await git(on.clone, "checkout", "-q", "main");
		const two = await commit(on.clone, "two", "two\n");
		await git(on.clone, "merge", "-q", "--no-ff", "-m", "land", "head");
		await git(on.clone, "push", "-q", "origin", "HEAD:main");
		await git(on.clone, "push", "-q", "origin", `${head}:${REF}`);
		const landed = await git(on.clone, "rev-parse", "HEAD");
		const treeOf = (id: string) => git(on.clone, "rev-parse", `${id}^{tree}`);
		await run(on, ["record", one.tree]);
		await run(on, ["record", await treeOf(landed)]);

		// A machine whose list holds the main beside it alone.
		const other = { ...on, list: join(folder(made, "other"), "judged-trees") };
		await run(other, ["record", await treeOf(two)]);

		const beside = await run(on, ["move"]);
		const behind = await run(other, ["move"]);
		const stood = await named(on);
		await run(on, ["record", await treeOf(two)]);
		const moved = await run(on, ["move"]);

		expect([beside.code, behind.code, stood]).toEqual([0, 0, head]);
		expect(beside.out).toContain(`stays at ${head}: ${two}, `);
		expect(behind.out).toContain(`stays at ${head}: ${landed}, `);
		expect([moved.code, await named(on)]).toEqual([0, landed]);
	});

	it("moves nothing where main can't be fetched", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);
		await git(on.clone, "remote", "set-url", "origin", join(on.origin, "gone"));

		const said = await run(on, ["move"]);

		expect([said.code, await named(on)]).toEqual([1, ""]);
		expect(said.err).toContain("couldn't be read");
	});

	it("refuses outside a clone of the repository", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);

		// The folder stands in no repository, wherever the suite's own does.
		const elsewhere = folder(made, "elsewhere");
		const said = await run(on, ["move"], elsewhere, {
			GIT_CEILING_DIRECTORIES: join(elsewhere, ".."),
		});

		expect([said.code, await named(on)]).toEqual([1, ""]);
		expect(said.err).toContain("clone of the repository");
	});
});

describe("the ref, where the gates read the package from a folder", () => {
	const FOLDER = folderRead();
	const copies: string[] = [];
	afterAll(() => {
		removeAll(copies);
	});
	/** The script beside gates whose word names the folder. */
	const READING = join(scriptsReading(copies, FOLDER), "judged-main.sh");
	const moved = (on: Machine) => run(on, ["move"], on.clone, {}, READING);

	/**
	 * A landing on origin's main holding `file`: its commit, its whole
	 * tree, and the folder's tree in it, or nothing where it holds none.
	 */
	async function landingOf(on: Machine, file: string) {
		mkdirSync(join(on.clone, dirname(file)), { recursive: true });
		const { commit: id, tree } = await landing(on, file);
		const inFolder = await git(on.clone, "rev-parse", `${id}:${FOLDER}`).catch(
			() => "",
		);
		return { commit: id, tree, inFolder };
	}

	it("names the main whose folder's tree a run recorded, and the next on from it", async () => {
		const on = await machine();
		const one = await landingOf(on, `${FOLDER}/one`);
		await run(on, ["record", one.inFolder]);

		const said = await moved(on);
		const first = await named(on);
		const two = await landingOf(on, `${FOLDER}/two`);
		await run(on, ["record", two.tree]);
		await moved(on);
		const byWhole = await named(on);
		await run(on, ["record", two.inFolder]);
		await moved(on);

		expect([said.code, first]).toEqual([0, one.commit]);
		expect([byWhole, await named(on)]).toEqual([one.commit, two.commit]);
	});

	it("reads the folder from the commit's top, wherever in the clone it is run", async () => {
		const on = await machine();
		const one = await landingOf(on, `${FOLDER}/one`);
		await run(on, ["record", one.inFolder]);

		const said = await run(on, ["move"], join(on.clone, FOLDER), {}, READING);

		expect([said.code, await named(on)]).toEqual([0, one.commit]);
	});

	it("names no main by its whole tree", async () => {
		const on = await machine();
		const one = await landingOf(on, `${FOLDER}/one`);
		await run(on, ["record", one.tree]);

		const said = await moved(on);

		expect([said.code, await named(on)]).toEqual([0, ""]);
		expect(said.out).toContain("stays at nothing");
	});

	it("names a main that moved nothing under the folder, by the tree the main before it left there", async () => {
		const on = await machine();
		const one = await landingOf(on, `${FOLDER}/one`);
		const beside = await landingOf(on, "beside");
		await run(on, ["record", one.inFolder]);

		await moved(on);

		expect(beside.inFolder).toBe(one.inFolder);
		expect(await named(on)).toBe(beside.commit);
	});

	/** A landing on origin's main that puts `entry` where the folder was. */
	async function swapping(on: Machine, entry?: string): Promise<string> {
		await git(on.clone, "rm", "-r", "-q", FOLDER);
		if (entry) {
			await git(on.clone, "update-index", "--add", "--cacheinfo", entry);
		}
		await git(on.clone, "commit", "-q", "-m", "no folder there");
		await git(on.clone, "push", "-q", "origin", "HEAD:main");
		return git(on.clone, "rev-parse", "HEAD");
	}

	it("stops at a main that holds no such folder, and names none from it back, though one behind it was judged", async () => {
		const on = await machine();
		const old = await landingOf(on, `${FOLDER}/old`);
		await run(on, ["record", old.inFolder]);
		const bare = await swapping(on);
		await landingOf(on, `${FOLDER}/one`);

		const said = await moved(on);

		expect([said.code, await named(on)]).toEqual([0, ""]);
		expect(said.out).toContain(
			`back to ${bare}, which holds no folder ${FOLDER}`,
		);
	});

	it("takes a submodule's entry at the folder for no folder, though its id names a tree a run recorded", async () => {
		const on = await machine();
		const one = await landingOf(on, `${FOLDER}/one`);
		await run(on, ["record", one.inFolder]);
		await moved(on);
		const forged = await swapping(on, `160000,${one.inFolder},${FOLDER}`);

		const said = await moved(on);

		expect(await named(on), "the ref stays at the main judged").toBe(
			one.commit,
		);
		expect(said.code).toBe(1);
		expect(said.err).toContain(`main (${forged}) holds no folder ${FOLDER}`);
	});

	it("fails where main's tip holds no such folder", async () => {
		const on = await machine();
		const one = await landingOf(on, "one");
		await run(on, ["record", one.tree]);

		const said = await moved(on);

		expect([said.code, await named(on)]).toEqual([1, ""]);
		expect(said.err).toContain(`holds no folder ${FOLDER}`);
	});
});

describe("the ref that names the newest judged main, read", () => {
	it("says the commit it names, from a remote's address alone", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		await run(on, ["record", one.tree]);
		await run(on, ["move"]);

		const said = await run(on, ["read", on.origin], folder(made, "reader"));

		expect([said.code, said.out.trim()]).toEqual([0, one.commit]);
	});

	it("records and reads where the script lies alone, with no gates' file beside it", async () => {
		const on = await machine();
		const one = await landing(on, "one");
		const alone = join(folder(made, "alone"), "judged-main.sh");
		copyFileSync(SCRIPT, alone);

		const recorded = await run(on, ["record", one.tree], on.clone, {}, alone);
		await run(on, ["move"]);
		const said = await run(on, ["read", on.origin], on.clone, {}, alone);

		expect(lines(on)).toEqual([one.tree]);
		expect([recorded.code, said.code, said.out.trim()]).toEqual([
			0,
			0,
			one.commit,
		]);
	});

	it("fails, saying so, where it names none yet", async () => {
		const on = await machine();

		const said = await run(on, ["read"]);

		expect([said.code, said.out]).toEqual([1, ""]);
		expect(said.err).toContain("names no main");
	});

	it("says what it takes where it is told nothing", async () => {
		const on = await machine();

		const said = await run(on, []);

		expect(said.code).toBe(1);
		expect(said.err).toContain("record TREE, move, or read");
	});
});
