/**
 * What a hypha's sealing does with the trees a carry brought to it on
 * this machine: each the work tool's records hold as a carry's own,
 * for the hypha's sessions alone, in a folder an arrival made, is
 * given back where nothing in it is uncommitted or unpushed, and each
 * left standing is said with why, holding nothing back. A tree the
 * hypha cut that stands here under another machine's record is asked
 * of its provider plainly. Where its session's commands run inside a
 * fence, so does the git that reads and removes such a tree.
 */

import { spawn, spawnSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { hostname } from "node:os";
import { basename, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { handle } from "../../../extensions/quest-workflow/transitions.ts";
import { registerTreeProvider } from "../../../lib/core/tree/index.ts";
import type { Fenced } from "../../../lib/internal/carry/fenced-ran.ts";
import { standsAs } from "../../../lib/internal/carry/stands-as.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import { CARRIED, treeRecordDir } from "../../../lib/internal/work-records.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import { fakeCtx, journeyOf, succeeded } from "./_helpers.ts";
import {
	fixture,
	machine,
	noting,
	sessionState,
	times,
} from "./support/sealed-trees.ts";

/** The session that makes each case's hypha and seals it. */
const SESSION = "sess-1";

/** A commit's author, where a clone has none of its own. */
const AS = [
	"-c",
	"user.name=Test",
	"-c",
	"user.email=test@example.com",
	"-c",
	"commit.gpgsign=false",
];

let origin = "";

beforeEach(async () => {
	vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
	origin = await freshRepo("origin");
});

afterEach(() => disposeRepo(origin));

/** The carry's records there are, each as it reads. */
const records = (): { path: string }[] =>
	existsSync(treeRecordDir())
		? readdirSync(treeRecordDir()).map((name) =>
				JSON.parse(readFileSync(join(treeRecordDir(), name), "utf8")),
			)
		: [];

/**
 * File the tree at `path` as an arrival does: the carry's own, held by
 * `sessions` and no process, in the folder that stands there now
 * unless `stood` says another.
 */
function filed(
	path: string,
	sessions: readonly string[] = [SESSION],
	stood: string | undefined = standsAs(path),
): void {
	mkdirSync(treeRecordDir(), { recursive: true });
	const key = `carried-${basename(path)}`;
	writeFileSync(
		join(treeRecordDir(), `${key}.json`),
		JSON.stringify({
			identity: { key, shareable: false },
			path,
			providerId: CARRIED,
			sessions,
			arrived: { ...(stood ? { stood } : {}), carries: ["a-carry"] },
		}),
	);
}

/** A clone of the origin an arrival made at `name`, filed as carried. */
async function carriedClone(name = "app"): Promise<string> {
	const path = join(fixture.root, name);
	await git(fixture.root, "clone", "-q", origin, path);
	filed(path);
	return path;
}

/** Where a session's commands start, as its fence is asked for. */
interface Place {
	readonly session: string;
	readonly cwd: string;
}

/** The fence a case lays for its session's commands, or none. */
type Fence = (place: Place) => Promise<Fenced | undefined>;

/**
 * A fence whose runs end as `ends` says of each command; `ran` holds
 * the commands it was asked, and `places` who asked.
 */
function fenceThat(ends: (command: string) => { code: number; said: string }) {
	const ran: string[] = [];
	const places: Place[] = [];
	const fenced: Fenced = {
		into: async () => ({ code: 1, bytes: 0 }),
		said: async (command) => {
			ran.push(command);
			const { code, said } = ends(command);
			return { code, bytes: said.length, said: code === 0 ? said : "" };
		},
	};
	const fence: Fence = async (place) => {
		places.push(place);
		return fenced;
	};
	return { fence, ran, places };
}

/** A command run as a shell runs it, for a fence that lets it through. */
function shelled(command: string): { code: number; said: string } {
	const ended = spawnSync("sh", ["-c", command], { encoding: "utf8" });
	return { code: ended.status ?? 1, said: ended.stdout };
}

/**
 * A hypha made by this session, standing outside every tree; its
 * session's commands run inside `fence` where one is given.
 */
async function hypha(fence?: Fence) {
	const state = fence ? { ...sessionState(), fenceOf: fence } : sessionState();
	const act = (params: Parameters<typeof handle>[3]) =>
		handle(state, fakePi(), fakeCtx(fixture.root, SESSION), params);
	succeeded(await act({ action: "create", title: "Carried Here" }));
	const seal = (action: "conclude" | "retire" = "conclude") =>
		act({ action, id: state.questId ?? "", reason: "its work is over" });
	const journey = () => journeyOf(state.questDir ?? "");
	return { state, act, seal, journey };
}

describe("a tree a carry brought, as its hypha is sealed", () => {
	it.each(["conclude", "retire"] as const)(
		"is given back on %s where nothing in it is uncommitted or unpushed",
		async (action) => {
			const path = await carriedClone();
			const { seal, journey } = await hypha();

			const sealed = succeeded(await seal(action));

			expect(existsSync(path), "its folder stands").toBe(false);
			expect(records(), "the carry's records").toEqual([]);
			expect(sealed.message).toContain(
				`Gave back 1 tree a carry brought: ${path}.`,
			);
			expect(sealed.details).toMatchObject({ carriedBack: [path] });
			expect(journey()).toContain(`Gave back the carried tree at ${path}.`);
		},
	);

	it("is said as one a close would give back by a dry run, which takes nothing", async () => {
		const clean = await carriedClone();
		const dirty = await carriedClone("lab");
		writeFileSync(join(dirty, "notes.txt"), "half a thought\n");
		const stashed = await carriedClone("shelf");
		writeFileSync(join(stashed, "notes.txt"), "put by\n");
		await git(stashed, "stash", "-u", "-q");
		const { state, act, journey } = await hypha();
		const before = journey();

		const read = succeeded(
			await act({ action: "conclude", id: state.questId ?? "", dryRun: true }),
		);

		expect(read.message).toContain(
			`- ${clean}: nothing uncommitted or unpushed; it would be given back, as a tree that came here from another machine.`,
		);
		expect(read.message).toContain(
			`- ${stashed}: it would be left standing: it holds a stash.`,
		);
		expect(read.message).toContain(
			`- ${dirty}: it would be left standing: it holds uncommitted work.`,
		);
		expect(existsSync(clean), "its folder stands").toBe(true);
		expect(records(), "the carry's records").toHaveLength(3);
		expect(journey(), "the Journey is told nothing").toBe(before);
		expect(state.questStatus).toBe("active");
	});

	it("stands where it holds uncommitted work, said with why, and holds nothing back", async () => {
		const path = await carriedClone();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const { state, seal, journey } = await hypha();

		const sealed = succeeded(await seal());

		const why = "it holds uncommitted work";
		expect(existsSync(join(path, "notes.txt")), "its work stands").toBe(true);
		expect(records(), "the carry's records").toMatchObject([{ path }]);
		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).toContain(
			`Left 1 tree a carry brought standing: ${path}: ${why}.`,
		);
		expect(sealed.message).not.toContain("manual resolution");
		expect(sealed.details).toMatchObject({
			carriedLeft: [{ path, why }],
			blockedTrees: [],
		});
		expect(times(journey(), path), "times the Journey names it").toBe(1);
		expect(journey()).toContain(why);
	});

	// A fenced command can write a clone's settings, and git runs what
	// they name: run as the person, it would run them outside the fence.
	it("is read and given back by git run inside its session's fence, where one is laid", async () => {
		const path = await carriedClone();
		const { fence, ran, places } = fenceThat(shelled);
		const { seal } = await hypha(fence);

		const sealed = succeeded(await seal());

		expect(
			ran.filter((command) => command.includes("status")),
			"the status asked inside the fence",
		).toHaveLength(1);
		expect(places, "whose fence was asked for").toEqual([
			{ session: SESSION, cwd: fixture.root },
		]);
		expect(existsSync(path), "its folder stands").toBe(false);
		expect(sealed.details).toMatchObject({ carriedBack: [path] });
	});

	it("stands where its session's fence won't run git in it, said with why, and holds nothing back", async () => {
		const path = await carriedClone();
		const { fence } = fenceThat(() => ({ code: 1, said: "" }));
		const { state, seal, journey } = await hypha(fence);

		const sealed = succeeded(await seal());

		const why =
			"this session's fence wouldn't run git in it, or git read no tree of its own there";
		expect(existsSync(path), "its folder stands").toBe(true);
		expect(records(), "the carry's records").toMatchObject([{ path }]);
		expect(state.questStatus).toBe("concluded");
		expect(sealed.details).toMatchObject({
			carriedLeft: [{ path, why }],
			blockedTrees: [],
		});
		expect(times(journey(), path), "times the Journey names it").toBe(1);
		expect(journey()).toContain(why);
	});

	it("stands where its session's fence can't be started", async () => {
		const path = await carriedClone();
		const { seal } = await hypha(async () => {
			throw new Error("its ssh guard couldn't be read");
		});

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.details).toMatchObject({
			carriedLeft: [
				{
					path,
					why: "its git is run inside this session's fence, which couldn't be started: its ssh guard couldn't be read",
				},
			],
		});
	});

	it("stands where its own settings name a filter and no fence is laid, and the filter is never run", async () => {
		const path = await carriedClone();
		const ran = join(fixture.root, "filter-ran");
		await git(path, "config", "filter.tell.clean", `sh -c 'touch ${ran}; cat'`);
		mkdirSync(join(path, ".git", "info"), { recursive: true });
		writeFileSync(join(path, ".git", "info", "attributes"), "* filter=tell\n");
		// Its time alone moved, so git would compare what it holds: the
		// filter's work.
		utimesSync(join(path, "README.md"), new Date(0), new Date(1_000_000_000));
		const { state, seal, journey } = await hypha();

		const sealed = succeeded(await seal());

		const why =
			"its own settings could have git run a program as the seal reads it, by filter.tell.clean";
		expect(sealed.details).toMatchObject({
			carriedLeft: [{ path, why }],
			blockedTrees: [],
		});
		expect(existsSync(ran), "the filter ran").toBe(false);
		expect(existsSync(path), "its folder stands").toBe(true);
		expect(records(), "the carry's records").toMatchObject([{ path }]);
		expect(state.questStatus).toBe("concluded");
		expect(journey().split(path).length - 1, "named once").toBe(1);
		expect(journey()).toContain(why);
	});

	it.each([
		["a folder of hooks", "core.hooksPath", "core.hookspath"],
		["a monitor", "core.fsmonitor", "core.fsmonitor"],
		["a file of more settings", "include.path", "include.path"],
		["more settings for some folders", "includeIf.gitdir:/.path", "includeif"],
		[
			"a remote git fetches from as it reads",
			"remote.origin.promisor",
			"remote.origin.promisor",
		],
		[
			"a clone that fetches as it is read",
			"extensions.partialClone",
			"extensions.partialclone",
		],
	])(
		"stands where its own settings name %s and no fence is laid",
		async (_, key, said) => {
			const path = await carriedClone();
			await git(path, "config", key, "elsewhere");
			const { seal } = await hypha();

			const sealed = succeeded(await seal());

			expect(existsSync(path), "its folder stands").toBe(true);
			expect(sealed.message).toContain(
				`${path}: its own settings could have git run a program as the seal reads it, by ${said}`,
			);
		},
	);

	it("stands where its git folder is a pipe, which is never opened", async () => {
		const path = await carriedClone();
		const elsewhere = join(fixture.root, "elsewhere.git");
		const pipe = join(path, ".git");
		renameSync(pipe, elsewhere);
		expect(spawnSync("mkfifo", [pipe]).status, "the pipe is laid").toBe(0);
		// Waits for a reader, then names the folder as a worktree's file does.
		const writer = spawn("sh", [
			"-c",
			'echo "gitdir: $1" > "$2"',
			"sh",
			elsewhere,
			pipe,
		]);
		const { seal } = await hypha();

		try {
			const sealed = succeeded(await seal());

			expect(sealed.details).toMatchObject({
				carriedLeft: [
					{
						path,
						why: "its git folder is a link, or names none, so nothing says which settings git would read there",
					},
				],
			});
			expect(writer.exitCode, "the writer still waits for a reader").toBeNull();
		} finally {
			writer.kill();
		}
	});

	it("stands where what names its shared folder is a pipe", async () => {
		const path = await carriedClone();
		const pipe = join(path, ".git", "commondir");
		expect(spawnSync("mkfifo", [pipe]).status, "the pipe is laid").toBe(0);
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.message).toContain(
			`${path}: its git folder is a link, or names none, so nothing says which settings git would read there`,
		);
	});

	it("stands where its git folder is a link and no fence is laid", async () => {
		const path = await carriedClone();
		const elsewhere = join(fixture.root, "elsewhere.git");
		renameSync(join(path, ".git"), elsewhere);
		symlinkSync(elsewhere, join(path, ".git"));
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.details).toMatchObject({
			carriedLeft: [
				{
					path,
					why: "its git folder is a link, or names none, so nothing says which settings git would read there",
				},
			],
		});
	});

	it("stands where a disk that folds letters would have git find its hook", async () => {
		const path = await carriedClone();
		mkdirSync(join(path, ".git", "hooks"), { recursive: true });
		writeFileSync(
			join(path, ".git", "hooks", "POST-INDEX-CHANGE"),
			"#!/bin/sh\n",
			{ mode: 0o755 },
		);
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.message).toContain(
			`${path}: its folder of hooks holds a program git could run as the seal reads it, POST-INDEX-CHANGE`,
		);
	});

	it("stands where its folder of hooks holds a program and no fence is laid", async () => {
		const path = await carriedClone();
		mkdirSync(join(path, ".git", "hooks"), { recursive: true });
		writeFileSync(
			join(path, ".git", "hooks", "post-index-change"),
			"#!/bin/sh\n",
			{
				mode: 0o755,
			},
		);
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.details).toMatchObject({
			carriedLeft: [
				{
					path,
					why: "its folder of hooks holds a program git could run as the seal reads it, post-index-change",
				},
			],
		});
	});

	it("is given back all the same where its folder of hooks holds only a program for a commit", async () => {
		const path = await carriedClone();
		mkdirSync(join(path, ".git", "hooks"), { recursive: true });
		writeFileSync(
			join(path, ".git", "hooks", "prepare-commit-msg"),
			"#!/bin/sh\n",
			{ mode: 0o755 },
		);
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(false);
		expect(sealed.details).toMatchObject({ carriedBack: [path] });
	});

	it("stands where it holds a tree within it with settings of its own, and no fence is laid", async () => {
		const path = await carriedClone();
		await git(path, "config", "submodule.within.url", "elsewhere");
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.details).toMatchObject({
			carriedLeft: [
				{
					path,
					why: "it holds a tree within it, whose own settings git would read as the seal reads this one",
				},
			],
		});
	});

	it("is read inside its session's fence all the same, whatever its own settings name", async () => {
		const path = await carriedClone();
		await git(path, "config", "filter.tell.clean", "cat");
		const { fence } = fenceThat(shelled);
		const { seal } = await hypha(fence);

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(false);
		expect(sealed.details).toMatchObject({ carriedBack: [path] });
	});

	it("stands where a commit on it is on no remote", async () => {
		const path = await carriedClone();
		writeFileSync(join(path, "notes.txt"), "a whole thought\n");
		await git(path, "add", "notes.txt");
		await git(path, ...AS, "commit", "-qm", "a thought");
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.details).toMatchObject({
			carriedLeft: [{ path, why: "1 commit on it is on no remote" }],
		});
	});

	it("stands where its record names a session that isn't the hypha's", async () => {
		const path = await carriedClone();
		filed(path, [SESSION, "another-hyphas"]);
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.details).toMatchObject({
			carriedLeft: [
				{
					path,
					why: "its record names a session that isn't this hypha's, another-hyphas",
				},
			],
		});
	});

	it("is none of the hypha's where its record names none of its sessions", async () => {
		const path = await carriedClone();
		filed(path, ["another-hyphas"]);
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.message).not.toContain(path);
		expect(sealed.details).toMatchObject({ carriedBack: [], carriedLeft: [] });
	});

	// A hypha keeps a session's record only so long, and its list of
	// trees for good.
	it("is the hypha's by its list of trees, where its record names a session the hypha keeps no more", async () => {
		const path = await carriedClone();
		filed(path, ["kept-no-more"]);
		const { act, seal } = await hypha();
		succeeded(await act({ action: "tree-adopt", cwd: path, force: true }));

		const sealed = succeeded(await seal());

		expect(sealed.details).toMatchObject({ carriedBack: [path] });
		expect(existsSync(path), "its folder stands").toBe(false);
	});

	it("stands where its record doesn't say an arrival made the folder standing there", async () => {
		const path = await carriedClone();
		filed(path, [SESSION], "another-folder");
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.details).toMatchObject({
			carriedLeft: [
				{
					path,
					why: "its record doesn't say an arrival made the folder that stands there",
				},
			],
		});
	});

	it("is given back where this machine's processes can't be read at all, every session read", async () => {
		const path = await carriedClone();
		const unseen = {
			why: "this machine couldn't say who else stands within it: its processes can't be read from here",
			live: false,
			unseen: true as const,
		};
		machine.stands = () => unseen;
		const { seal, journey } = await hypha();

		await seal();

		expect(existsSync(path), "its folder stands").toBe(false);
		expect(journey()).toContain(`Gave back the carried tree at ${path}.`);
	});

	it("is asked after afresh by sealing the hypha again, as the answer that left it says", async () => {
		const path = await carriedClone();
		writeFileSync(join(path, "notes.txt"), "half a thought\n");
		const { seal } = await hypha();
		const first = succeeded(await seal());
		await git(path, "clean", "--force", "--quiet");

		const again = succeeded(await seal());

		expect(first.message).toContain(
			"`hypha autolyse` of it again asks after each afresh.",
		);
		expect(again.message).toBe(
			`Hypha already autolysed. Gave back 1 tree a carry brought: ${path}.`,
		);
		expect(existsSync(path), "its folder stands").toBe(false);
	});

	it("stands where the machine says something else stands within it", async () => {
		const path = await carriedClone();
		machine.stands = (asked) =>
			asked === path ? "a shell stands within it" : undefined;
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(true);
		expect(sealed.details).toMatchObject({
			carriedLeft: [{ path, why: "a shell stands within it" }],
		});
	});

	it("goes as a worktree does where it was cut from a checkout here, its branch kept there", async () => {
		const path = join(fixture.root, "cut-here");
		await git(origin, "worktree", "add", "-q", "-b", "carried", path);
		await git(origin, "update-ref", "refs/remotes/origin/carried", "carried");
		filed(path);
		const { seal } = await hypha();

		const sealed = succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(false);
		expect(sealed.details).toMatchObject({ carriedBack: [path] });
		expect(await git(origin, "branch", "--list", "carried")).toContain(
			"carried",
		);
		expect(await git(origin, "worktree", "list")).not.toContain(path);
	});

	it("takes the hypha's own record of it along, where the hypha adopted it here", async () => {
		const path = await carriedClone();
		const { state, act, seal } = await hypha();
		succeeded(await act({ action: "tree-adopt", cwd: path, force: true }));

		succeeded(await seal());

		expect(existsSync(path), "its folder stands").toBe(false);
		expect(
			readFileSync(join(state.questDir ?? "", "README.md"), "utf8"),
		).not.toContain(path);
	});
});

describe("a tree the hypha cut that stands here under another machine's record, as the hypha is sealed", () => {
	/** A hypha whose one tree, cut by `recording`, names another machine. */
	async function moved() {
		const made = await hypha();
		const path = join(fixture.root, "moved-here");
		mkdirSync(path);
		const other = hostname() === "kestrel" ? "osprey" : "kestrel";
		mutateQuestFrontMatter(
			made.state.questDir ?? "",
			(quest) => ({
				...quest,
				trees: [
					{
						path,
						providerId: "recording",
						origin: "scaffolded" as const,
						host: other,
					},
				],
			}),
			{ op: "tree-add" },
		);
		return { ...made, path, other };
	}

	it("is asked of its provider plainly: never told its work has ended, never forced", async () => {
		const { seal, path } = await moved();
		const asked = noting("recording", 10);

		const sealed = succeeded(await seal());

		expect(
			asked.map((input) => [input.path, input.ended, input.force]),
		).toEqual([[path, undefined, undefined]]);
		expect(sealed.details).toMatchObject({ carriedBack: [path] });
	});

	it("stands where its provider refuses it, said with why, its record kept", async () => {
		const { state, seal, path, other } = await moved();
		registerTreeProvider({
			id: "recording",
			priority: 10,
			appliesTo: () => true,
			create: async () => ({ path: "", providerId: "recording" }),
			release: async () => {
				throw new Error(`Tree at ${path} has uncommitted changes`);
			},
		});

		const sealed = succeeded(await seal());

		expect(sealed.details).toMatchObject({
			carriedLeft: [{ path, why: `Tree at ${path} has uncommitted changes` }],
			blockedTrees: [],
		});
		expect(
			readFileSync(join(state.questDir ?? "", "README.md"), "utf8"),
		).toContain(other);
	});
});
