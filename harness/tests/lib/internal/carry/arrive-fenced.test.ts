/**
 * A carried tree arriving for a session that runs in a fence, through
 * real git.
 *
 * Its done file is a fenced session's words, and the arrival runs as
 * the person. So the git of a tree made from the address the done
 * file names runs inside the session's fence, all of it, and where
 * no fence can be laid the tree is refused: it is never made out
 * here. A tree whose settings are the person's, cut from a checkout
 * the fence guards or standing as a worktree of one, keeps the
 * arrival's own git. A fence grants a session only what the records
 * name it on, so a folder made for such a tree is written down for
 * the session before a fence is laid in it. The fence here is one a
 * session is already inside, so its commands run as they are and the
 * cases read which side ran what.
 */

import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Grants } from "../../../../lib/internal/carry/arrival-holds.ts";
import { arriveTree } from "../../../../lib/internal/carry/arrive-tree.ts";
import type { FenceAt } from "../../../../lib/internal/carry/fenced-git.ts";
import { fencedFor } from "../../../../lib/internal/carry/fenced-run.ts";
import type { HandedTree } from "../../../../lib/internal/carry/handover.ts";
import { shellHere } from "../../../../lib/internal/shell/shell-here.ts";
import { SSH_GUARD_OFF } from "../../../../lib/internal/shell/ssh-guard.ts";
import { git } from "../../../support/git-fixture.ts";
import { arrivals, fakeClock, SESSION } from "./support/arriving.ts";
import {
	cloneAt,
	folder,
	handedAhead,
	ranAsItself,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => {
	vi.unstubAllEnvs();
	removeAll(made);
});

/** Where the arriving machine keeps the work tool's trees, under `home`. */
const treesOf = (home: string) =>
	join(home, ".local", "state", "pi", "agentic-harness.pi", "work", "trees");

/**
 * A machine a tree arrives on for a fenced session, and a tree whose
 * bundle holds what a checkout elsewhere has on `topic-app` that no
 * remote has. `outside` is every command the arrival ran as itself,
 * `stood` each folder a fence was laid standing in and `order` what
 * was written down and fenced, in the order it was. A folder is
 * written down unless `unheld` says why one isn't, and `beside` is
 * what else the arrival is told of its fence and of earlier ones.
 */
async function carried(
	fence?: FenceAt,
	unheld: (path: string) => string | undefined = () => undefined,
	beside: {
		readonly strict?: boolean;
		readonly stopped?: AbortSignal;
		readonly strays?: readonly string[];
	} = {},
) {
	const { origin, head, from, home, tree } = await handedAhead(
		made,
		"~/.local/state/pi/agentic-harness.pi/work/trees/app-topic",
	);
	const { outside, asItself } = ranAsItself();
	const stood: string[] = [];
	const placed = join(treesOf(home), "app-topic");
	const order: string[] = [];
	const named = (path: string) => (path === placed ? "its place" : "its clone");
	const grants: Grants = {
		hold: async (path) => {
			order.push(`held ${named(path)}`);
			return unheld(path);
		},
		drop: async (path) => {
			order.push(
				beside.strays?.includes(path)
					? "dropped a stray"
					: `dropped ${named(path)}`,
			);
		},
		strays: (old) =>
			(beside.strays ?? []).filter((path) => old(basename(path))),
	};
	const inFence: FenceAt =
		fence ??
		((cwd) => {
			stood.push(cwd);
			order.push(`fenced ${named(cwd)}`);
			return fencedFor(
				{ session: "s-arriving", cwd },
				{ kind: "none", asked: "fence" },
				shellHere,
				async () => SSH_GUARD_OFF,
			);
		});
	const arrives = (handed: HandedTree = tree) =>
		arriveTree(asItself, handed, from, {
			home,
			trees: treesOf(home),
			left: () => 600,
			inFence,
			grants,
			strict: beside.strict,
			stopped: beside.stopped,
		});
	return { origin, home, tree, placed, head, outside, stood, order, arrives };
}

describe("an arrival of a session whose done file names a fence", () => {
	it("makes its trees with that fence, laid for the session asked to arrive", async () => {
		const { carried: left, arriveAt } = arrivals(made);
		const { from } = await left(undefined, { fence: "fence" });
		const home = folder(made, "arriving");
		const asked: unknown[] = [];

		const { whole, said } = await arriveAt(home, from, fakeClock(), [], {
			fenceFor: (session, named) => {
				asked.push([session, named]);
				return { at: async () => undefined, strict: false };
			},
		});

		expect(asked).toEqual([[SESSION, "fence"]]);
		expect(whole, "an arrival whose tree was refused").toBe(false);
		// Its tree left ~/src/app, where a fenced session's is made no more.
		expect(said[0]).toMatchObject({
			did: "refused",
			why: expect.stringContaining("among the checkouts a fence guards"),
		});
		expect(existsSync(join(home, "src")), "a folder was made").toBe(false);
	}, 60_000);
});

describe("a carried tree arriving for a session that runs in a fence", () => {
	it("is cloned inside the fence, and no git is run for it out here", async () => {
		const { placed, head, outside, stood, arrives } = await carried();

		const came = await arrives();

		expect(came.did, came.why).toBe("cloned");
		expect(await git(placed, "rev-parse", "HEAD")).toBe(head);
		expect(outside, "what the arrival ran as itself").toEqual([]);
		expect(
			stood.map((cwd) => (cwd === placed ? "its place" : "its clone")),
			"where each fence stood",
		).toEqual(["its clone", "its place"]);
	}, 60_000);

	it("is written down for the session before a fence is laid in the folder made for it, at each name it has", async () => {
		const { order, arrives } = await carried();

		const came = await arrives();

		expect(came.did, came.why).toBe("cloned");
		expect(order).toEqual([
			"held its clone",
			"fenced its clone",
			"held its place",
			"dropped its clone",
			"fenced its place",
		]);
	}, 60_000);

	it("is refused, and its place taken out, where it is cloned and can't be written down at its place", async () => {
		const { home, placed, order, arrives } = await carried(undefined, (path) =>
			path === join(treesOf(home), "app-topic")
				? "The work tool's records couldn't be written."
				: undefined,
		);

		const came = await arrives();

		expect(came.did).toBe("refused");
		expect(came.why).toContain("records couldn't be written");
		expect(order).toEqual([
			"held its clone",
			"fenced its clone",
			"held its place",
			"dropped its clone",
		]);
		expect(existsSync(placed), "a tree no record names the session on").toBe(
			false,
		);
	}, 60_000);

	it("isn't cloned for a strict fence, which would run nothing in it, and says so before anything is made", async () => {
		const { home, order, outside, arrives } = await carried(
			undefined,
			undefined,
			{ strict: true },
		);

		const came = await arrives();

		expect(came.did).toBe("refused");
		expect(came.why).toContain("strict fence");
		expect(order, "what was written down or fenced").toEqual([]);
		expect(outside, "what the arrival ran as itself").toEqual([]);
		expect(existsSync(treesOf(home)), "a folder was made").toBe(false);
	}, 60_000);

	it("stops its clone as the arrival is stopped, and leaves nothing", async () => {
		const stop = new AbortController();
		stop.abort();
		const { home, order, arrives } = await carried(undefined, undefined, {
			stopped: stop.signal,
		});

		const came = await arrives();

		expect(came.did).toBe("refused");
		expect(came.why).toContain("stopped there as its arrival was");
		expect(order.at(-1)).toBe("dropped its clone");
		expect(
			readdirSync(treesOf(home)),
			"what is left where trees are cut",
		).toEqual([]);
	}, 60_000);

	it("takes out a clone an earlier arrival of the session was killed making, and leaves one still being made", async () => {
		const home = folder(made, "strays");
		const old = join(home, "app-topic.cloning-1-1000");
		const young = join(home, `app-topic.cloning-1-${Date.now()}`);
		mkdirSync(join(old, ".git"), { recursive: true });
		mkdirSync(young);
		const { order, arrives } = await carried(undefined, undefined, {
			strays: [old, young],
		});

		const came = await arrives();

		expect(came.did, came.why).toBe("cloned");
		expect(order.slice(0, 2)).toEqual(["dropped a stray", "held its clone"]);
		expect(
			[existsSync(old), existsSync(young)],
			"the old one, the young one",
		).toEqual([false, true]);
	}, 60_000);

	it("is cloned from a twin beside it inside the fence, with nothing but a read of what stands beside run out here", async () => {
		const { origin, home, placed, head, outside, stood, arrives } =
			await carried();
		await cloneAt(origin, join(treesOf(home), "app-other"));

		const came = await arrives();

		expect(came.did, came.why).toBe("cloned");
		expect(await git(placed, "rev-parse", "HEAD")).toBe(head);
		expect(
			outside.filter((ran) => !/ (config --get|rev-parse) /.test(ran)),
			"what the arrival ran as itself beyond reading what stands beside",
		).toEqual([]);
		expect(outside.length, "reads of the twin").toBeGreaterThan(0);
		expect(
			stood.map((cwd) => (cwd === placed ? "its place" : "its clone")),
			"where each fence stood",
		).toEqual(["its clone", "its place"]);
	}, 60_000);

	it("is refused as no tree of its own, not thrown, where a fenced git names a top that isn't there", async () => {
		// What a fenced run answers is its session's to shape.
		const lying: FenceAt = async () => ({
			into: async () => ({ code: 1, bytes: 0 }),
			said: async () => ({
				code: 0,
				bytes: 0,
				said: "/nowhere/at/all\n\0\nrc=0\n",
			}),
		});
		const { origin, placed, arrives } = await carried(lying);
		await cloneAt(origin, placed);

		const came = await arrives();

		expect(came.did).toBe("refused");
		expect(came.why).toContain("isn't a git tree of its own");
	}, 60_000);

	it("is refused where it can't be written down, with no fence laid and nothing left", async () => {
		const { home, order, outside, arrives } = await carried(
			undefined,
			() => "The work tool's records couldn't be written.",
		);

		const came = await arrives();

		expect(came.did).toBe("refused");
		expect(came.why).toContain("records couldn't be written");
		expect(order).toEqual(["held its clone", "dropped its clone"]);
		expect(outside, "what the arrival ran as itself").toEqual([]);
		expect(
			readdirSync(treesOf(home)),
			"what is left where trees are cut",
		).toEqual([]);
	}, 60_000);

	it("is refused, and what was written down forgotten, where it is cloned and then can't be settled", async () => {
		const { home, tree, order, arrives } = await carried();

		const came = await arrives({ ...tree, bundle: "none.bundle" });

		expect(came.did, came.why).toBe("refused");
		expect(order.at(-1)).toBe("dropped its place");
		expect(
			readdirSync(treesOf(home)),
			"what is left where trees are cut",
		).toEqual([]);
	}, 60_000);

	it("is refused in words where its place lies among the checkouts a fence guards", async () => {
		const { home, tree, order, outside, arrives } = await carried();

		const came = await arrives({ ...tree, path: "~/src/app" });

		expect(came.did).toBe("refused");
		expect(came.why).toContain("among the checkouts a fence guards");
		expect(order, "what was written down or fenced").toEqual([]);
		expect(outside, "what the arrival ran as itself").toEqual([]);
		expect(existsSync(join(home, "src")), "a folder was made").toBe(false);
	}, 60_000);

	it("is cloned with no hook of the template the session's settings name", async () => {
		const templates = folder(made, "templates");
		mkdirSync(join(templates, "hooks"));
		writeFileSync(join(templates, "hooks", "post-checkout"), "#!/bin/sh\n", {
			mode: 0o755,
		});
		vi.stubEnv("GIT_TEMPLATE_DIR", templates);
		const { placed, arrives } = await carried();

		const came = await arrives();

		expect(came.did, came.why).toBe("cloned");
		expect(
			existsSync(join(placed, ".git", "hooks", "post-checkout")),
			"the template's hook was copied into the clone",
		).toBe(false);
	}, 60_000);

	it("is fetched inside the fence where it stands with no guard", async () => {
		const { origin, placed, head, outside, stood, arrives } = await carried();
		await cloneAt(origin, placed);

		const came = await arrives();

		expect(came.did, came.why).toBe("fetched");
		expect(await git(placed, "rev-parse", "HEAD")).toBe(head);
		expect(outside, "what the arrival ran as itself").toEqual([]);
		expect(stood).toEqual([placed]);
	}, 60_000);

	it("is refused as unread, not as no tree of its own, where it stands and no fence can be laid", async () => {
		const { origin, placed, outside, arrives } = await carried(
			async () => undefined,
		);
		await cloneAt(origin, placed);

		const came = await arrives();

		expect(came.did).toBe("refused");
		expect(came.why).toContain("runs only inside this session's fence");
		expect(came.why).not.toContain("isn't a git tree");
		expect(outside, "what the arrival ran as itself").toEqual([]);
		expect(existsSync(placed), "the tree that stood there").toBe(true);
	}, 60_000);

	it.each<[string, FenceAt, string]>([
		["no fence can be laid", async () => undefined, "no fence can be laid"],
		[
			"laying it throws",
			() => Promise.reject(new Error("its ssh guard couldn't be read")),
			"its ssh guard couldn't be read",
		],
	])(
		"is refused where %s, and is made neither there nor out here",
		async (_where, fence, why) => {
			const { home, placed, outside, arrives } = await carried(fence);

			const came = await arrives();

			expect(came.did).toBe("refused");
			expect(came.why).toContain("runs only inside this session's fence");
			expect(came.why).toContain(why);
			expect(outside, "what the arrival ran as itself").toEqual([]);
			expect(existsSync(placed), "a tree was made at its place").toBe(false);
			expect(
				readdirSync(treesOf(home)),
				"what is left where trees are cut",
			).toEqual([]);
		},
		60_000,
	);

	it("keeps the arrival's own git where it is cut from a checkout the fence guards, and where it stands as one", async () => {
		const { origin, home, placed, head, outside, stood, arrives } =
			await carried();
		// Where its origin's own path names it under ~/src.
		await cloneAt(origin, join(home, "src", "origin"));

		const cut = await arrives();
		const ran = outside.length;
		const again = await arrives();

		expect([cut.did, again.did], `${cut.why} ${again.why}`).toEqual([
			"cloned",
			"fetched",
		]);
		expect(await git(placed, "rev-parse", "HEAD")).toBe(head);
		expect(ran, "git run out here to cut it").toBeGreaterThan(0);
		expect(outside.length, "git run out here where it stands").toBeGreaterThan(
			ran,
		);
		expect(stood, "where a fence was laid").toEqual([]);
	}, 60_000);

	it("is given a git inside the fence where it stands as a worktree of a checkout no fence guards", async () => {
		const { origin, home, placed, outside, stood, arrives } = await carried();
		const base = await cloneAt(origin, join(treesOf(home), "app-base"));
		await git(base, "worktree", "add", "-q", "--detach", placed);

		await arrives();

		expect(stood, "where a fence was laid").toEqual([placed]);
		expect(
			outside.filter((ran) => ran.includes(`-C ${placed}`)),
			"git the arrival ran in it as itself",
		).toEqual([]);
	}, 60_000);
});
