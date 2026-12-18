/**
 * A push to the branch of the person's own open pull, made on the
 * person's own machine for a machine the host refuses.
 *
 * Git is real here and the host is a bare repository in a temporary
 * folder, so what is proven is what crosses and what lands: a
 * checkout that can't reach its host bundles what its branch holds,
 * the other side unpacks it beside the commits it leans on and pushes
 * it, and the host's branch moves only where the host's own word of
 * the pull lets it. `gh` alone is a stand-in, answering what the host
 * would say of the pull.
 */

import { execFile } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../../lib/core/exec/index.ts";
import {
	type HomePush,
	lineWritten,
	pushingHome,
} from "../../../../../lib/core/review/posting/home/push.ts";
import {
	carriedBy,
	pushAsked,
	pushAtHome,
} from "../../../../../lib/core/review/posting/home/push-at-home.ts";
import type { HomeRoad, Ran } from "../../../../../lib/core/web/at-home.ts";

const HOSTS = ["--host", "github.com"];
const PAGE = "https://github.com/harbour/quay/tree/ada/fix";
const BRANCH = "ada/fix";

/** Git with no settings of the machine's, as one writer. */
const ENV = {
	...process.env,
	GIT_CONFIG_GLOBAL: "/dev/null",
	GIT_CONFIG_SYSTEM: "/dev/null",
	GIT_AUTHOR_NAME: "Ada",
	GIT_AUTHOR_EMAIL: "ada@example.test",
	GIT_COMMITTER_NAME: "Ada",
	GIT_COMMITTER_EMAIL: "ada@example.test",
};

/** A command run for real, answered as an exec answers. */
const real: Exec = (command, args) =>
	new Promise((answer) => {
		execFile(
			command,
			args,
			{ env: ENV, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 },
			(error, stdout, stderr) => {
				const code = error === null ? 0 : Number(error.code) || 1;
				answer({ code, stdout, stderr });
			},
		);
	});

let root: string;
let host: string;
let cloud: string;

/** Git run in `folder`, its answer trimmed; a failure fails the case. */
async function git(folder: string, ...args: string[]): Promise<string> {
	const ran = await real("git", ["-C", folder, ...args]);
	if (ran.code !== 0) throw new Error(`git ${args.join(" ")}: ${ran.stderr}`);
	return ran.stdout.trim();
}

/** One more commit on the cloud checkout's branch, and its name. */
async function commit(file: string, text: string): Promise<string> {
	writeFileSync(join(cloud, file), text);
	await git(cloud, "add", file);
	await git(cloud, "commit", "-q", "-m", `say ${text.trim()}`);
	return git(cloud, "rev-parse", "HEAD");
}

beforeEach(async () => {
	root = mkdtempSync(join(tmpdir(), "push-at-home-"));
	host = join(root, "host.git");
	cloud = join(root, "cloud");
	await real("git", ["init", "-q", "--bare", "-b", "main", host]);
	// As the host this stands for answers a commit asked for by its name.
	await git(host, "config", "uploadpack.allowAnySHA1InWant", "true");
	await real("git", ["init", "-q", "-b", "main", cloud]);
	await git(cloud, "remote", "add", "origin", host);
	await commit("base.txt", "the base\n");
	await git(cloud, "push", "-q", "origin", "main");
	await git(cloud, "checkout", "-q", "-b", BRANCH);
	await commit("fix.txt", "one\n");
	await git(cloud, "push", "-q", "origin", BRANCH);
	// From here the host refuses the checkout: it knows it by its page.
	await git(
		cloud,
		"remote",
		"set-url",
		"origin",
		"https://github.com/harbour/quay.git",
	);
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

/** What the host says of its pulls, as `gh` would be answered. */
interface HostSays {
	readonly pulls?: (head: string) => unknown[];
	readonly trunk?: string;
	/** Whether the pull stands in a merge queue, or is set to merge itself. */
	readonly queued?: boolean;
	readonly mergesItself?: boolean;
}

/** What the host says of how a pull is to merge, as its graph answers. */
const mergingSaid = (says: HostSays) => ({
	data: {
		repository: {
			pullRequest: {
				isInMergeQueue: says.queued ?? false,
				autoMergeRequest: says.mergesItself
					? { enabledAt: "2026-12-17T10:00:00Z" }
					: null,
			},
		},
	},
});

/** The home side's exec: git for real, `gh` answered from the host. */
function atHome(says: HostSays): Exec {
	return async (command, args) => {
		if (command !== "gh") return real(command, args);
		const route = args.at(-1) ?? "";
		const head = await git(host, "rev-parse", `refs/heads/${BRANCH}`);
		const own = [
			{
				number: 7,
				user: { login: "ada" },
				head: { ref: BRANCH, sha: head, repo: { full_name: "Harbour/quay" } },
			},
		];
		const answered = args.includes("graphql")
			? mergingSaid(says)
			: route === "user"
				? { login: "Ada" }
				: route.endsWith("/pulls")
					? (says.pulls?.(head) ?? own)
					: { default_branch: says.trunk ?? "main" };
		return { code: 0, stdout: JSON.stringify(answered), stderr: "" };
	};
}

/** The road, whose other end is the program run here on what was fed. */
function road(says: HostSays = {}) {
	const record: Record<string, unknown>[] = [];
	const asked: (readonly string[])[] = [];
	const made: HomeRoad = {
		home: async () => "kestrel",
		acts: async (words, _signal, input): Promise<Ran> => {
			asked.push(words);
			const folder = mkdtempSync(join(root, "act-"));
			const ended = await pushAtHome(
				{
					exec: atHome(says),
					record: (line) => record.push(line),
					folder,
					address: () => host,
					settings: [],
				},
				[...HOSTS, words.at(-1) ?? ""],
				Buffer.from(input ?? ""),
			);
			return "out" in ended
				? { code: 0, stdout: ended.out, stderr: "" }
				: {
						code: ended.code,
						stdout: "",
						stderr: `pi-branch-push-at-home: ${ended.why}`,
					};
		},
	};
	return { made, record, asked };
}

/** The push the tree's publisher asks for, of the branch as it stands. */
async function push(over: Partial<HomePush> = {}): Promise<HomePush> {
	return {
		treePath: cloud,
		remote: "origin",
		branch: BRANCH,
		pushing: await git(cloud, "rev-parse", "HEAD"),
		replace: false,
		lease: undefined,
		...over,
	};
}

/** What the host holds the branch at. */
const hostHead = () => git(host, "rev-parse", `refs/heads/${BRANCH}`);

describe("a push the person's own machine makes for a refused one", () => {
	it("lands the commits on the pull's branch, asked by the branch's page with what it carries fed", async () => {
		const two = await commit("fix.txt", "two\n");
		const { made, record, asked } = road();

		const went = await pushingHome({ exec: real, road: made, strict: false })(
			await push(),
		);

		expect(went).toEqual({
			kind: "sent",
			road: "mycelium act branch-push --on kestrel",
		});
		expect(await hostHead()).toBe(two);
		expect(asked).toEqual([
			["act", "branch-push", "--on", "kestrel", "--input", "--", PAGE],
		]);
		expect(record).toMatchObject([
			{ act: "branch-push", page: PAGE, pull: 7, ended: 0 },
		]);
	});

	it("replaces what the host holds where the host still holds the head last read", async () => {
		const one = await hostHead();
		await git(cloud, "commit", "-q", "--amend", "-m", "say it anew");
		const anew = await git(cloud, "rev-parse", "HEAD");
		const { made } = road();

		const went = await pushingHome({ exec: real, road: made, strict: false })(
			await push({ replace: true, lease: one }),
		);

		expect(went.kind).toBe("sent");
		expect(await hostHead()).toBe(anew);
	});

	it("replaces nothing where the host holds another head than the one last read", async () => {
		const one = await hostHead();
		const stale = await git(cloud, "rev-parse", "main");
		await git(cloud, "commit", "-q", "--amend", "-m", "say it anew");
		const { made, record } = road();

		const went = await pushingHome({ exec: real, road: made, strict: false })(
			await push({ replace: true, lease: stale }),
		);

		expect(went).toMatchObject({ kind: "refused" });
		expect(went.kind === "refused" ? went.reason : "").toContain(
			`the host holds ${BRANCH} at ${one}, and the push names ${stale} as the head it last read`,
		);
		expect(await hostHead()).toBe(one);
		expect(record).toMatchObject([{ ended: 4, pull: 7 }]);
	});

	it("drops nothing the host holds where the push does not replace", async () => {
		const one = await hostHead();
		await git(cloud, "update-ref", "-d", `refs/remotes/origin/${BRANCH}`);
		await git(cloud, "commit", "-q", "--amend", "-m", "say it anew");
		const { made, record } = road();

		const went = await pushingHome({ exec: real, road: made, strict: false })(
			await push(),
		);

		expect(went.kind === "refused" ? went.reason : "").toContain(
			`the host holds commits on ${BRANCH} that the push would drop`,
		);
		expect(await hostHead()).toBe(one);
		expect(record).toMatchObject([{ ended: 4 }]);
	});

	it("says the host held the commit already, and pushes nothing twice", async () => {
		const two = await commit("fix.txt", "two\n");
		await real("git", ["-C", cloud, "push", "-q", host, BRANCH]);
		const { made, record } = road();

		const went = await pushingHome({ exec: real, road: made, strict: false })(
			await push(),
		);

		expect(went.kind).toBe("sent");
		expect(await hostHead()).toBe(two);
		expect(record).toMatchObject([
			{
				ended: 0,
				answered: JSON.stringify({ head: two, pull: 7, already: true }),
			},
		]);
	});

	it.each([
		[
			"no open pull has the branch as its head",
			{ pulls: () => [] },
			"the host says 0 open pulls of Ada have ada/fix of harbour/quay as their head",
		],
		[
			"the pull is another's",
			{
				pulls: (head: string) => [
					{
						number: 8,
						user: { login: "robin" },
						head: {
							ref: BRANCH,
							sha: head,
							repo: { full_name: "harbour/quay" },
						},
					},
				],
			},
			"the host says 0 open pulls of Ada",
		],
		[
			"the pull's branch is a fork's",
			{
				pulls: (head: string) => [
					{
						number: 9,
						user: { login: "ada" },
						head: { ref: BRANCH, sha: head, repo: { full_name: "ada/quay" } },
					},
				],
			},
			"the host says 0 open pulls of Ada",
		],
		[
			"the branch is the default one",
			{ trunk: BRANCH },
			"ada/fix is the default branch of harbour/quay",
		],
		[
			"the pull is set to merge itself",
			{ mergesItself: true },
			"the host says pull 7 of harbour/quay is set to merge itself, so a push to it could reach the default branch with no new read",
		],
		[
			"the pull stands in a merge queue",
			{ queued: true },
			"the host says pull 7 of harbour/quay stands in a merge queue, so a push to it could reach the default branch with no new read",
		],
	])("pushes nothing where %s", async (_what, says, why) => {
		const one = await hostHead();
		await commit("fix.txt", "two\n");
		const { made, record } = road(says);

		const went = await pushingHome({ exec: real, road: made, strict: false })(
			await push(),
		);

		expect(went.kind === "refused" ? went.reason : "").toContain(why);
		expect(await hostHead()).toBe(one);
		expect(record).toMatchObject([{ ended: 5 }]);
	});

	it("asks nothing from a strict session, and says whom to tell", async () => {
		await commit("fix.txt", "two\n");
		const { made, asked } = road();

		const went = await pushingHome({ exec: real, road: made, strict: true })(
			await push(),
		);

		expect(went.kind === "refused" ? went.reason : "").toContain(
			"this session is fenced strict, which asks its node for no act",
		);
		expect(asked).toEqual([]);
	});

	it("makes nothing to send where the branch holds nothing its remote lacks", async () => {
		const { made, asked } = road();

		const went = await pushingHome({ exec: real, road: made, strict: false })(
			await push(),
		);

		expect(went.kind === "refused" ? went.reason : "").toContain(
			"git made no bundle of what ada/fix holds that origin does not",
		);
		expect(asked).toEqual([]);
	});
});

describe("what the program at home reads before it asks the host", () => {
	it("reads the row's hosts, then the branch's page", () => {
		expect(pushAsked([...HOSTS, PAGE])).toEqual({
			ok: true,
			page: PAGE,
			host: "github.com",
			owner: "harbour",
			repo: "quay",
			branch: BRANCH,
		});
	});

	it.each([
		["no host at all", [PAGE]],
		["a pull's page", [...HOSTS, "https://github.com/harbour/quay/pull/7"]],
		["a branch that climbs", [...HOSTS, `${PAGE}/../main`]],
		["a branch that opens with a dash", [...HOSTS, PAGE.replace("ada/", "-")]],
		["an owner that is a step up", [...HOSTS, PAGE.replace("harbour", "..")]],
		["a page with a query", [...HOSTS, `${PAGE}?a=1`]],
		["a host in capitals", [...HOSTS, PAGE.replace("github", "GitHub")]],
	])("reads nothing for %s", (_what, words) => {
		expect(pushAsked(words)).toMatchObject({ ok: false });
	});

	it("holds the page to the repositories its row names, where it names any", () => {
		const listed = (...repos: string[]) =>
			pushAsked([...HOSTS, ...repos.flatMap((repo) => ["--repo", repo]), PAGE]);

		expect(listed("wharf/pier", "Harbour/Quay")).toMatchObject({ ok: true });
		expect(listed("harbour/*")).toMatchObject({ ok: true });
		expect(listed("wharf/*", "harbour/pier")).toEqual({
			ok: false,
			why: "harbour/quay is not on this machine's list of repositories a branch is pushed to for another machine",
		});
		expect(listed("harbour"), "a repository named by half").toMatchObject({
			ok: false,
		});
	});

	it("refuses a host its row does not list", () => {
		expect(pushAsked(["--host", "hub.com", PAGE])).toEqual({
			ok: false,
			why: "github.com is not on this machine's list of hosts a branch is pushed to for another machine",
		});
	});

	it("reads what a bundle carries, and refuses one of another branch or commit", async () => {
		const one = await hostHead();
		const two = await commit("fix.txt", "two\n");
		const file = join(root, "read.bundle");
		await git(cloud, "bundle", "create", file, BRANCH, "--not", "--remotes");
		const bundle = readFileSync(file);
		const ref = `refs/heads/${BRANCH}`;

		expect(carriedBy(bundle, ref, two)).toEqual({ head: two, leans: [one] });
		expect(carriedBy(bundle, "refs/heads/main", two)).toMatchObject({
			unread: expect.stringContaining("not refs/heads/main alone"),
		});
		expect(carriedBy(bundle, ref, one)).toMatchObject({
			unread: expect.stringContaining(`alone at ${one}`),
		});
		expect(carriedBy(Buffer.from("no bundle\n\n"), ref, two)).toEqual({
			unread: "what follows the line is no bundle of git's",
		});
	});

	it("ends in no shape where what was fed opens with no line, and keeps a line of it", async () => {
		const record: Record<string, unknown>[] = [];
		const ended = await pushAtHome(
			{
				exec: atHome({}),
				record: (line) => record.push(line),
				folder: root,
				address: () => host,
				settings: [],
			},
			[...HOSTS, PAGE],
			Buffer.from(`${lineWritten({ head: "abc", replace: false })}rest`),
		);

		expect(ended).toMatchObject({ code: 3 });
		expect(record).toMatchObject([
			{ act: "branch-push", ended: 3, page: PAGE },
		]);
	});
});
