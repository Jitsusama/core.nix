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
 * arrival's own git. The fence here is one a session is already
 * inside, so its commands run as they are and the cases read which
 * side ran what.
 */

import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { arriveTree } from "../../../../lib/internal/carry/arrive-tree.ts";
import type { FenceAt } from "../../../../lib/internal/carry/fenced-git.ts";
import { fencedFor } from "../../../../lib/internal/carry/fenced-run.ts";
import type { HandedTree } from "../../../../lib/internal/carry/handover.ts";
import { shellHere } from "../../../../lib/internal/shell/shell-here.ts";
import { SSH_GUARD_OFF } from "../../../../lib/internal/shell/ssh-guard.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAhead,
	cloneAt,
	exec,
	folder,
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
 * remote has. `outside` is every command the arrival ran as itself
 * and `stood` each folder a fence was laid standing in.
 */
async function carried(fence?: FenceAt) {
	const origin = await bareOrigin(made);
	const leaving = await cloneAhead(
		origin,
		join(folder(made, "leaving"), "app"),
		"app",
	);
	const head = await git(leaving, "rev-parse", "HEAD");
	const from = folder(made, "handover");
	await git(
		leaving,
		"bundle",
		"create",
		"-q",
		join(from, "app.bundle"),
		"origin/main..topic-app",
	);
	const home = folder(made, "arriving");
	const tree: HandedTree = {
		path: "~/.local/state/pi/agentic-harness.pi/work/trees/app-topic",
		origin,
		branch: "topic-app",
		head,
		needs: [],
		bundle: "app.bundle",
		own: true,
	};
	const outside: string[] = [];
	const asItself: Exec = (command, args) => {
		outside.push([command, ...args].join(" "));
		return exec(command, args);
	};
	const stood: string[] = [];
	const inFence: FenceAt =
		fence ??
		((cwd) => {
			stood.push(cwd);
			return fencedFor(
				{ session: "s-arriving", cwd },
				{ kind: "none", asked: "fence" },
				shellHere,
				async () => SSH_GUARD_OFF,
			);
		});
	const placed = join(treesOf(home), "app-topic");
	const arrives = (handed: HandedTree = tree) =>
		arriveTree(asItself, handed, from, {
			home,
			trees: treesOf(home),
			left: () => 600,
			inFence,
		});
	return { origin, home, tree, placed, head, outside, stood, arrives };
}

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
});
