/**
 * A switch to a commit that no daemon hears is judged by the session
 * that waits on it: from what its node says each machine the person
 * works at is built from, and the commit's host on whether that build
 * holds the commit.
 */

import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	judgingOwn,
	ownChecks,
} from "../../../extensions/mesh-workflow/peer/own-checks.ts";
import {
	hearsItself,
	switchHeard,
} from "../../../extensions/mesh-workflow/peer/own-signals.ts";
import type { Waiting } from "../../../extensions/mesh-workflow/wait.ts";
import {
	addWaiting,
	type Knowing,
	type WaitingItem,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";
import { fixture } from "./support/mesh.ts";

const QUEST = "QEST-20261217-OSPREY";
const OWNER = { session: "this-session", address: "OSPREY" };
const BUILT = "b".repeat(40);
const WANTED = "a1b2c3d";

let folder: string;
beforeEach(() => {
	folder = join(fixture.root, "waiting");
});

const item = (
	id: string,
	doneWhen: Knowing,
	over: Partial<WaitingItem> = {},
): WaitingItem => ({
	id,
	title: `Do ${id}`,
	why: "Only the person can try it on their machine",
	minutes: 2,
	window: null,
	quest: QUEST,
	ready: true,
	doneWhen,
	owner: OWNER,
	...over,
});

/** A host that answers a search with `repos` and a compare with `status`. */
const host = (repos: string, status: string | undefined) => {
	const asked: string[] = [];
	const gh = async (args: readonly string[]) => {
		const path = args[1] ?? "";
		asked.push(path);
		return path.startsWith("search/") ? repos : status;
	};
	return { asked, gh };
};

const osprey = { machine: "osprey", commit: BUILT, since: 1 };

describe("whether a machine the person works at is built from a commit or past it", () => {
	it("is so with no host asked where the build is the commit itself", async () => {
		const { asked, gh } = host("", undefined);
		const heard = switchHeard({ built: async () => [osprey], gh });

		expect(
			await heard({ signal: `switch:${BUILT.slice(0, 9)}` }),
			"the build's own name, cut short",
		).toBe(true);
		expect(asked).toEqual([]);
	});

	it("is so where the commit's host says the build is ahead of it, in the repository that holds it", async () => {
		const { asked, gh } = host("heron/nest\n", "ahead\n");
		const heard = switchHeard({ built: async () => [osprey], gh });

		expect(
			await heard({ signal: `switch:${WANTED}` }),
			"a build past the commit",
		).toBe(true);
		expect(asked).toEqual([
			`search/commits?q=hash:${WANTED}`,
			`repos/heron/nest/compare/${WANTED}...${BUILT}`,
		]);
	});

	it("is not so where the build is behind it, and that build is not asked of twice", async () => {
		const { asked, gh } = host("heron/nest\n", "behind\n");
		const heard = switchHeard({ built: async () => [osprey], gh });

		expect(
			await heard({ signal: `switch:${WANTED}` }),
			"a build before the commit",
		).toBe(false);
		expect(await heard({ signal: `switch:${WANTED}` }), "asked again").toBe(
			false,
		);
		expect(
			asked.filter((path) => path.includes("/compare/")),
			"one compare for one build",
		).toHaveLength(1);
	});

	it("is asked again where the host answered nothing, or a repository's name is no name", async () => {
		const silent = host("heron/nest\n", undefined);
		const heard = switchHeard({ built: async () => [osprey], gh: silent.gh });
		await heard({ signal: `switch:${WANTED}` });
		await heard({ signal: `switch:${WANTED}` });
		expect(
			silent.asked.filter((path) => path.includes("/compare/")),
			"a host that gave no answer is asked again",
		).toHaveLength(2);

		const odd = host("../../users\n", "ahead\n");
		const never = switchHeard({ built: async () => [osprey], gh: odd.gh });
		expect(
			await never({ signal: `switch:${WANTED}` }),
			"a name that would leave the repositories' path",
		).toBe(false);
		expect(odd.asked.filter((path) => path.includes("/compare/"))).toEqual([]);
	});

	it("holds an item that names a machine to that machine, and says nothing where no node answers", async () => {
		const { gh } = host("heron/nest\n", "ahead\n");
		const heard = switchHeard({ built: async () => [osprey], gh });
		expect(
			await heard({ signal: `switch:${WANTED}`, machine: "skiff" }),
			"a machine no node says a build of",
		).toBe(false);
		expect(
			await heard({ signal: `switch:${WANTED}`, machine: "osprey" }),
			"the machine it names",
		).toBe(true);

		const quiet = switchHeard({ built: async () => undefined, gh });
		expect(await quiet({ signal: `switch:${WANTED}` }), "no node").toBe(false);
		expect(await heard({ signal: "boot" }), "no switch to a commit").toBe(
			false,
		);
	});
});

describe("the signals a session hears itself where no daemon does", () => {
	const held = [
		item("switched", { signal: `switch:${WANTED}` }),
		item(
			"soon",
			{ by: "person" },
			{
				ready: false,
				readyWhen: { signal: `switch:${WANTED}` },
				where: { machine: "osprey" },
			},
		),
		item("booted", { signal: "boot" }),
		item(
			"another's",
			{ signal: `switch:${WANTED}` },
			{ owner: { session: "another", address: "SKIFF" } },
		),
	];

	it("are a switch to a commit alone", () => {
		expect(
			["switch:a1b2c3d", "switch", "boot", "file:/x", "device:key"].map(
				hearsItself,
			),
		).toEqual([true, false, false, false, false]);
	});

	it("are its own items' where it hears them, with the machine each names", () => {
		expect(ownChecks(held, OWNER, false, true)).toEqual([
			{ id: "switched", state: "done", signal: `switch:${WANTED}` },
			{
				id: "soon",
				state: "ready",
				signal: `switch:${WANTED}`,
				machine: "osprey",
			},
		]);
		expect(ownChecks(held, OWNER, false), "where it hears none").toEqual([]);
	});

	it("settle the item once one is heard, in its hypha's own file", async () => {
		const asked: unknown[] = [];
		const waiting: Waiting = {
			folder,
			quest: () => QUEST,
			window: () => undefined,
			owner: () => OWNER,
			hears: async (one) => {
				asked.push(one);
				return asked.length > 1;
			},
		};
		addWaiting(folder, item("switched", { signal: `switch:${WANTED}` }));
		const judging = judgingOwn(waiting);
		const runs = async () => false;

		expect(await judging.look(runs), "not yet built from it").toBe(false);
		expect(waitingOf(folder, QUEST).map((one) => one.id)).toEqual(["switched"]);

		expect(await judging.look(runs), "built from it now").toBe(true);
		expect(waitingOf(folder, QUEST)).toEqual([]);
		expect(asked[0]).toEqual({ signal: `switch:${WANTED}` });
	});
});
