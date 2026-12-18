/**
 * Where the own-council gate reads the two ends of a change's range,
 * and what it says of an end the checkout lacks.
 *
 * On one cloud machine five sessions in a day were refused a proposal
 * of a pushed branch with "Push the branch": their tree, cut from a
 * monorepo, held the branch and no main or origin/main, only main as
 * another remote views it.
 */

import { execFile } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { runDir } from "../../../../../extensions/review-integration/engine.ts";
import {
	councilFirst,
	councilOwed,
	witnessCouncilsWith,
} from "../../../../../extensions/review-integration/reviewed-first.ts";
import type { Exec } from "../../../../../lib/core/exec/index.ts";
import {
	type ChangeRef,
	createRunStore,
} from "../../../../../lib/core/review/index.ts";
import {
	disposeRepo,
	freshRepo,
	git,
} from "../../../../support/git-fixture.ts";

const REPO = "github:example/tools";

const exec: Exec = async (command, args) =>
	new Promise((done) =>
		execFile(command, [...args], (error, stdout, stderr) =>
			done({
				code: error ? Number(error.code ?? 1) : 0,
				stdout: String(stdout),
				stderr: String(stderr),
			}),
		),
	);

/** As much of the end of `said` as `way` is long, to hold against it. */
function endOf(said: string | undefined, way: string): string | undefined {
	return said?.slice(-way.length);
}

/** A finished council whose reviewers read `witness`. */
async function councilRead(witness: string) {
	const range: ChangeRef = {
		provider: "local-range",
		repo: { key: REPO },
		id: "main..topic",
		label: "main..topic",
	};
	await createRunStore(runDir()).record(range, {
		id: `council-${witness}`,
		round: "council",
		startedAt: new Date().toISOString(),
		participants: [{ id: "hawk", role: "reviewer" }],
		outcomes: [{ participantId: "hawk", findingIds: [] }],
		witness,
	});
}

describe("the ends of a range in a tree that holds no main of its own", () => {
	let tree: string;
	let origin: string;
	let trunk: string;
	let tip: string;
	let fetches: string[][];

	/** A fetch that is counted and then run, or answered as `stood`. */
	const fetching =
		(stood?: Awaited<ReturnType<Exec>>): Exec =>
		async (command, args) => {
			fetches.push([...args]);
			return stood ?? exec(command, args);
		};

	/** The refs, settings and depth of the tree, as a fetch must leave them. */
	const standing = async () => ({
		refs: await git(tree, "for-each-ref", "refs/heads", "refs/remotes"),
		config: readFileSync(join(tree, ".git", "config"), "utf8"),
		shallow: await git(tree, "rev-parse", "--is-shallow-repository"),
	});

	beforeEach(async () => {
		rmSync(runDir(), { recursive: true, force: true });
		witnessCouncilsWith(undefined);
		fetches = [];
		tree = await freshRepo("reviewed-first-ends");
		trunk = await git(tree, "rev-parse", "HEAD");
		// The remote the branch is pushed to, which holds main; the tree
		// names it with no refspec, as a tree fetched by name does, so a
		// fetch from it writes no tracking ref.
		origin = mkdtempSync(join(tmpdir(), "reviewed-first-ends-origin-"));
		await git(tree, "clone", "-q", "--bare", tree, origin);
		await git(tree, "config", "remote.origin.url", origin);
		await git(tree, "switch", "-qc", "topic");
		await git(tree, "commit", "-q", "--allow-empty", "-m", "one");
		tip = await git(tree, "rev-parse", "HEAD");
		await git(tree, "push", "-q", "origin", "topic");
		await git(tree, "update-ref", "refs/remotes/origin/topic", tip);
		await git(tree, "branch", "-qD", "main");
	});

	afterEach(() => {
		disposeRepo(tree);
		rmSync(origin, { recursive: true, force: true });
		witnessCouncilsWith(async () => true);
	});

	/** Main as a remote other than origin views it. */
	const viewedBy = async (remote: string) => {
		await git(tree, "config", `remote.${remote}.url`, origin);
		await git(tree, "update-ref", `refs/remotes/${remote}/main`, trunk);
	};

	const topic = (over: { base?: string; head?: string } = {}) => ({
		repo: REPO,
		checkout: tree,
		base: "main",
		head: "topic",
		...over,
	});

	it("reads the base as the one other remote views it, and fetches nothing", async () => {
		await viewedBy("mirror");
		await councilRead(tip);

		expect(
			await councilFirst(exec, topic(), "proposed", fetching()),
		).toBeUndefined();
		expect(fetches).toEqual([]);
	});

	it("starts its council over the base as it was read there", async () => {
		await viewedBy("mirror");

		const wait = await councilOwed(exec, topic(), "proposed", fetching());

		expect(wait?.said).toContain("No council of ours has read main..topic");
		expect(wait?.start).toEqual({ base: "mirror/main", head: "origin/topic" });
	});

	it("fetches the base from the remote the head was pushed to where no name has it, and leaves the tree's refs, settings and depth as they were", async () => {
		await councilRead(tip);
		const before = await standing();

		expect(
			await councilFirst(exec, topic(), "proposed", fetching()),
		).toBeUndefined();

		expect(fetches).toHaveLength(1);
		expect(fetches[0]?.slice(-2)).toEqual(["origin", "refs/heads/main"]);
		expect(fetches[0]?.join(" ")).not.toMatch(/--depth|--shallow|--unshallow/);
		expect(await standing()).toEqual(before);
	});

	it("takes main under two other remotes as no one base, and fetches it", async () => {
		await viewedBy("mirror");
		await viewedBy("fork");
		await councilRead(tip);

		expect(
			await councilFirst(exec, topic(), "proposed", fetching()),
		).toBeUndefined();
		expect(fetches).toHaveLength(1);
	});

	it("says the base is the end it lacks and why the fetch failed, and ends on the fetch that mends it", async () => {
		await git(tree, "config", "remote.origin.url", join(origin, "gone"));

		const said = await councilFirst(exec, topic(), "proposed", fetching());

		expect(said).toContain(
			`main..topic isn't proposed: ${tree} holds its head and not its base: it has no origin/main, no main of its own and no other remote's main, and fetching main from origin failed (`,
		);
		expect(said).toContain("so whether our own council read it can't be told");
		expect(said).not.toContain("Push the branch");
		const way = ` Fetch main into that checkout (git -C ${tree} fetch --no-tags origin refs/heads/main:refs/remotes/origin/main), or pass repo naming a checkout that has it, then ask again.`;
		expect(endOf(said, way)).toBe(way);
	});

	it("says a fetch stopped at its bound ran past it", async () => {
		const said = await councilFirst(
			exec,
			topic(),
			"proposed",
			fetching({ code: 124, stdout: "", stderr: "" }),
		);

		expect(said).toContain(
			"fetching main from origin failed (git fetch ran past 60 s)",
		);
	});

	it("says the head is the end it lacks, and ends on the way to a checkout that has it", async () => {
		await viewedBy("mirror");

		const said = await councilFirst(
			exec,
			topic({ head: "nowhere" }),
			"proposed",
			fetching(),
		);

		expect(said).toContain(
			`${tree} holds its base and not its head: it has no origin/nowhere and no nowhere of its own`,
		);
		const way =
			" Pass repo naming the checkout nowhere is in, or fetch it into that one, then ask again.";
		expect(endOf(said, way)).toBe(way);
		expect(fetches).toEqual([]);
	});

	it("says the commit its host names as the head is the end it lacks", async () => {
		await viewedBy("mirror");

		const said = await councilFirst(
			exec,
			{ ...topic(), headCommit: "e".repeat(40) },
			"marked ready",
			fetching(),
		);

		expect(said).toContain(
			`${tree} holds its base and not its head: the commit eeeeeeeeeeee its host names for topic isn't there`,
		);
		const way =
			" Fetch topic into that checkout, or push it from there where its own topic is the newer, or pass repo naming a checkout that has it, then ask again.";
		expect(endOf(said, way)).toBe(way);
	});

	it("says both ends where it holds neither, and fetches nothing into a folder that may be another repository's", async () => {
		const said = await councilFirst(
			exec,
			topic({ head: "nowhere" }),
			"proposed",
			fetching(),
		);

		expect(said).toContain(
			`${tree} holds neither end: no main and no nowhere is there under a name it reads`,
		);
		const way =
			" Pass repo naming a checkout of this repository that has both, then ask again.";
		expect(endOf(said, way)).toBe(way);
		expect(fetches).toEqual([]);
	});

	it("says it holds both ends where git can't walk between them", async () => {
		await viewedBy("mirror");
		const unwalked: Exec = async (command, args) =>
			args.includes("rev-list")
				? { code: 128, stdout: "", stderr: "fatal: bad object" }
				: exec(command, args);

		const said = await councilFirst(unwalked, topic(), "proposed", fetching());

		expect(said).toContain(
			`${tree} holds both ends (mirror/main, origin/topic), and git couldn't list the commits between them or the branches that hold them`,
		);
		const way =
			" Ask again, and where it fails the same way pass repo naming another checkout that has it.";
		expect(endOf(said, way)).toBe(way);
	});
});
