/**
 * A change no ledger here holds a council for is asked of the machines
 * named, at the gate's ask, before it is refused.
 *
 * Another machine's rounds were seen here only through a folder
 * something outside the harness copied them into, and on 17 December
 * nothing did: a round written on one machine was unseen on another
 * eight minutes on. The gate now asks each machine named, through its
 * node, for the ledger it holds on the change, and lays what comes
 * back beside the mirrors.
 */

import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	mirroredRunsDir,
	runDir,
} from "../../../../extensions/review-integration/engine.ts";
import {
	askRoundsBy,
	councilFirst,
	witnessCouncilsWith,
} from "../../../../extensions/review-integration/reviewed-first.ts";
import type { RoundsRoad } from "../../../../extensions/review-integration/rounds-asked.ts";
import type { ChangeRef } from "../../../../lib/core/review/index.ts";
import {
	councilHeld,
	exec,
	rangeOf,
	topicRepo,
} from "../../../core/review/ask/support/council-held.ts";
import { disposeRepo } from "../../../support/git-fixture.ts";

const REPO = "github:example/tools";
const PAGE = "https://github.com/example/tools/pull/7";

function hostedChange(id: string): ChangeRef {
	return {
		provider: "github",
		repo: { key: REPO },
		id,
		label: `example/tools#${id}`,
	};
}

/** The text of the ledger another machine holds for `change`, a council having read `witness`. */
async function ledgerElsewhere(change: ChangeRef, witness: string) {
	const there = join(runDir(), "..", `there-${Date.now()}-${Math.random()}`);
	await councilHeld(there, change, witness);
	const [file = ""] = readdirSync(there);
	const text = readFileSync(join(there, file), "utf8");
	rmSync(there, { recursive: true, force: true });
	return { file, text };
}

describe("asking the machines named for a change's rounds", () => {
	let repo: string;
	let head: string;
	let asked: string[][];
	const change = hostedChange("7");
	const topic = (
		over: { page?: string; headCommit?: string } = { page: PAGE },
	) => ({
		repo: REPO,
		checkout: repo,
		base: "main",
		head: "topic",
		change,
		...over,
	});

	/** A road to `machines`, each answering as `answers` says, an ask written down. */
	const road = (
		machines: readonly string[],
		answers: Record<string, { code: number; stdout?: string; stderr?: string }>,
	): RoundsRoad => ({
		machines: async () => machines,
		acts: async (words) => {
			asked.push([...words]);
			const answer = answers[words[3] ?? ""] ?? { code: 0 };
			return { stdout: "", stderr: "", ...answer };
		},
	});

	beforeEach(async () => {
		rmSync(runDir(), { recursive: true, force: true });
		rmSync(mirroredRunsDir(), { recursive: true, force: true });
		witnessCouncilsWith(undefined);
		asked = [];
		({ repo, head } = await topicRepo("reviewed-first-asked-there"));
	});

	afterEach(() => {
		disposeRepo(repo);
		rmSync(mirroredRunsDir(), { recursive: true, force: true });
		askRoundsBy(undefined);
		witnessCouncilsWith(async () => true);
	});

	it("lets a change through on a round the machine asked holds", async () => {
		const there = await ledgerElsewhere(change, head);
		askRoundsBy(
			road(["kestrel"], { kestrel: { code: 0, stdout: `[${there.text}]` } }),
		);

		expect(
			await councilFirst(exec, topic(), "marked ready"),
			"the round kestrel holds at the head counts",
		).toBeUndefined();
		expect(asked, "kestrel's node is asked for the act, by the page").toEqual([
			["act", "council-rounds", "--on", "kestrel", "--", PAGE],
		]);
		expect(
			readFileSync(join(mirroredRunsDir(), "kestrel", there.file), "utf8"),
			"its ledger is laid beside the mirrors, as it was written",
		).toBe(there.text);
		expect(
			existsSync(runDir()),
			"nothing is written into this machine's ledger",
		).toBe(false);
	});

	it("asks by the head commit too, and lays a range's ledger that read it", async () => {
		const range = await ledgerElsewhere(rangeOf(REPO, `main..${head}`), head);
		askRoundsBy(
			road(["kestrel"], { kestrel: { code: 0, stdout: `[${range.text}]` } }),
		);

		await councilFirst(
			exec,
			topic({ page: PAGE, headCommit: head }),
			"marked ready",
		);

		expect(asked, "the head commit goes under the page").toEqual([
			[
				"act",
				"council-rounds",
				"--on",
				"kestrel",
				"--",
				`${PAGE}/commits/${head}`,
			],
		]);
		expect(
			readFileSync(join(mirroredRunsDir(), "kestrel", range.file), "utf8"),
			"a council held on the range before it was put up is laid",
		).toBe(range.text);
	});

	it("asks no machine where this machine's ledger holds the council", async () => {
		await councilHeld(runDir(), change, head);
		askRoundsBy(road(["kestrel"], {}));

		expect(await councilFirst(exec, topic(), "marked ready")).toBeUndefined();
		expect(asked, "a council here costs no ask").toEqual([]);
	});

	it("asks no machine of a change with no page", async () => {
		askRoundsBy(road(["kestrel"], {}));

		const said = await councilFirst(exec, topic({}), "proposed");
		expect(said).toContain("No council of ours has read main..topic");
		expect(asked, "a range has no page to ask by").toEqual([]);
	});

	it("says a machine asked holds none", async () => {
		askRoundsBy(road(["kestrel", "osprey"], {}));

		const said = await councilFirst(exec, topic(), "marked ready");
		expect(said, "each machine named is asked").toContain(
			"Asked kestrel and osprey for the rounds each holds on this change: kestrel and osprey hold none.",
		);
		expect(existsSync(mirroredRunsDir()), "an empty answer lays nothing").toBe(
			false,
		);
	});

	it("counts the machines asked where they are many", async () => {
		const many = ["kestrel", "osprey", "skiff", "tern", "kestrel-2"];
		const down = { code: 255, stderr: "mycelium act: no link\n" };
		askRoundsBy(
			road(many, { osprey: down, skiff: down, tern: down, "kestrel-2": down }),
		);

		expect(await councilFirst(exec, topic(), "marked ready")).toContain(
			'Asked 5 machines for the rounds each holds on this change: osprey couldn\'t be asked ("no link"); skiff couldn\'t be asked ("no link"); tern couldn\'t be asked ("no link"); 1 more gave no ledger either; kestrel holds none.',
		);
	});

	it("says in its own words a machine that couldn't be asked", async () => {
		askRoundsBy(
			road(["kestrel"], {
				kestrel: {
					code: 255,
					stderr: "mycelium act: kestrel declares no act council-rounds\n",
				},
			}),
		);

		expect(
			await councilFirst(exec, topic(), "marked ready"),
			"the node's line is quoted, without its opening",
		).toContain(
			'Asked kestrel for the rounds each holds on this change: kestrel couldn\'t be asked ("kestrel declares no act council-rounds").',
		);
	});

	it("lays no answer that is another change's ledger", async () => {
		const other = await ledgerElsewhere(hostedChange("8"), head);
		askRoundsBy(
			road(["kestrel"], { kestrel: { code: 0, stdout: `[${other.text}]` } }),
		);

		const said = await councilFirst(exec, topic(), "marked ready");
		expect(said, "the answer is said and not counted").toContain(
			"kestrel's answer wasn't laid whole (its ledger of example/tools#8 is not of the change asked of)",
		);
		expect(existsSync(mirroredRunsDir()), "nothing is laid").toBe(false);
	});

	it("says a round a machine holds that read none of the change's commits", async () => {
		const there = await ledgerElsewhere(change, "0".repeat(40));
		askRoundsBy(
			road(["kestrel"], { kestrel: { code: 0, stdout: `[${there.text}]` } }),
		);

		const said = await councilFirst(exec, topic(), "marked ready");
		expect(said, "the change still waits").toContain(
			"No council of ours has read main..topic",
		);
		expect(said, "what kestrel handed back is said as laid").toContain(
			"kestrel's ledger of example/tools#7 was laid in its mirror here",
		);
	});
});
