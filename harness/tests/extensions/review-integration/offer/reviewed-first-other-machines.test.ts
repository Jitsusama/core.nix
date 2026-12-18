/**
 * A council held on another machine: a change no ledger here holds
 * one for is asked of the machines named, at the gate's ask, before
 * it is refused, and a refusal says how old each mirror it read is.
 *
 * Another machine's rounds were seen here only through a folder
 * something outside the harness copied them into, and on 17 December
 * nothing did: a round written on one machine was unseen on another
 * eight minutes on. The gate now asks each machine named, through its
 * node, for the ledger it holds on the change, and lays what comes
 * back beside the mirrors.
 *
 * That day's refusal also named the mirror as asked and nothing of its
 * age, so it read as no council anywhere, and the way through looked
 * like a second round. A refusal now says each mirror's age, and that
 * a round run on another machine counts once its mirror carries it.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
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
const MINUTE_MS = 60_000;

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

/** A finished council in `ledger`, of another repository, held on the range `id`. */
async function councilIn(ledger: string, id: string) {
	await councilHeld(
		ledger,
		rangeOf("github:example/other", id),
		"0".repeat(40),
	);
}

/** Date every ledger file in `ledger` as written `ms` ago. */
function writtenAgo(ledger: string, ms: number) {
	const at = new Date(Date.now() - ms);
	for (const name of readdirSync(ledger))
		utimesSync(join(ledger, name), at, at);
}

describe("a council held on another machine", () => {
	let repo: string;
	let head: string;
	const range = () => ({
		repo: REPO,
		checkout: repo,
		base: "main",
		head: "topic",
	});

	beforeEach(async () => {
		rmSync(runDir(), { recursive: true, force: true });
		rmSync(mirroredRunsDir(), { recursive: true, force: true });
		witnessCouncilsWith(undefined);
		({ repo, head } = await topicRepo("reviewed-first-other-machines"));
	});

	afterEach(() => {
		disposeRepo(repo);
		rmSync(mirroredRunsDir(), { recursive: true, force: true });
		askRoundsBy(undefined);
		witnessCouncilsWith(async () => true);
	});

	describe("asking the machines named for a change's rounds", () => {
		let asked: string[][];
		const change = hostedChange("7");
		const topic = (
			over: { page?: string; headCommit?: string } = { page: PAGE },
		) => ({ ...range(), change, ...over });

		/** A road to `machines`, each answering as `answers` says, an ask written down. */
		const road = (
			machines: readonly string[],
			answers: Record<
				string,
				{ code: number; stdout?: string; stderr?: string }
			>,
		): RoundsRoad => ({
			machines: async () => machines,
			acts: async (words) => {
				asked.push([...words]);
				const answer = answers[words[3] ?? ""] ?? { code: 0 };
				return { stdout: "", stderr: "", ...answer };
			},
		});

		beforeEach(() => {
			asked = [];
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
			expect(asked, "kestrel's node is asked for the act, by the page").toEqual(
				[["act", "council-rounds", "--on", "kestrel", "--", PAGE]],
			);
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
			expect(
				existsSync(mirroredRunsDir()),
				"an empty answer lays nothing",
			).toBe(false);
		});

		it("counts the machines asked where they are many", async () => {
			const many = ["kestrel", "osprey", "skiff", "tern", "kestrel-2"];
			const down = { code: 255, stderr: "mycelium act: no link\n" };
			askRoundsBy(
				road(many, {
					osprey: down,
					skiff: down,
					tern: down,
					"kestrel-2": down,
				}),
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

	describe("saying how old a mirrored ledger is", () => {
		const mirror = (node: string) => join(mirroredRunsDir(), node);
		const topic = range;

		it("says how old the newest file of a mirror it read is", async () => {
			await councilIn(mirror("kestrel"), "origin/main..older");
			writtenAgo(mirror("kestrel"), 3 * 60 * MINUTE_MS);
			await councilIn(mirror("kestrel"), "origin/main..newer");
			const [, newer = ""] = readdirSync(mirror("kestrel")).sort((a, b) =>
				a.includes("newer") === b.includes("newer")
					? 0
					: a.includes("newer")
						? 1
						: -1,
			);
			const at = new Date(Date.now() - 9.5 * MINUTE_MS);
			utimesSync(join(mirror("kestrel"), newer), at, at);

			expect(
				await councilFirst(exec, topic(), "proposed"),
				"the mirror's age is its newest file's, in whole minutes",
			).toContain("those mirrored from kestrel (newest file 9 min old).");
		});

		it("says each mirror's own age, in name order", async () => {
			await councilIn(mirror("kestrel"), "origin/main..topic");
			writtenAgo(mirror("kestrel"), 5 * 60 * MINUTE_MS + MINUTE_MS);
			await councilIn(mirror("aardvark"), "origin/main..topic");
			writtenAgo(mirror("aardvark"), 45_500);

			expect(
				await councilFirst(exec, topic(), "proposed"),
				"seconds under two minutes, hours past two hours",
			).toMatch(
				/those mirrored from aardvark \(newest file 4[5-9] s old\), kestrel \(newest file 5 h old\)\./,
			);
		});

		it("says a mirror that holds no file at all", async () => {
			mkdirSync(mirror("kestrel"), { recursive: true });

			expect(
				await councilFirst(exec, topic(), "proposed"),
				"an empty mirror is asked, and said to hold nothing",
			).toContain("those mirrored from kestrel (no file).");
		});

		it("says a newest file dated ahead of this machine's clock", async () => {
			await councilIn(mirror("kestrel"), "origin/main..topic");
			writtenAgo(mirror("kestrel"), -10 * MINUTE_MS);

			expect(
				await councilFirst(exec, topic(), "proposed"),
				"a file from a clock ahead of this one has no age to say",
			).toContain(
				"those mirrored from kestrel (newest file dated ahead of this machine's clock).",
			);
		});

		it("says a round run on another machine counts once its mirror carries it", async () => {
			await councilIn(mirror("kestrel"), "origin/main..topic");

			const said = await councilFirst(exec, topic(), "proposed");
			expect(said, "the council is named as missing").toContain(
				"No council of ours has read main..topic",
			);
			expect(
				said,
				"a session whose round ran elsewhere is told to ask again, not to run another",
			).toContain(
				"A round run on another machine counts here once its mirror carries it: where one was held there on this change, ask again once that mirror holds it rather than running a second council. A mirror whose newest file is older than the round doesn't hold it yet.",
			);
		});

		it("says it of a hosted change this checkout doesn't hold", async () => {
			await councilIn(mirror("kestrel"), "origin/main..topic");

			const said = await councilFirst(
				exec,
				{
					...topic(),
					head: "elsewhere",
					change: hostedChange("7"),
					listed: async () => [],
				},
				"marked ready",
			);
			expect(said, "the refusal the other machine's round met").toContain(
				"No council of ours has been held on example/tools#7 itself",
			);
			expect(said, "the mirror's age is said there too").toMatch(
				/those mirrored from kestrel \(newest file \d+ s old\)\./,
			);
			expect(said, "and that the round counts once mirrored").toContain(
				"ask again once that mirror holds it rather than running a second council",
			);
		});

		it("says no round is waited on where the range can't be read", async () => {
			await councilIn(mirror("kestrel"), "origin/main..topic");

			const said = await councilFirst(
				exec,
				{ ...topic(), head: "elsewhere" },
				"proposed",
			);
			expect(said, "no council is named as missing").toContain("can't be told");
			expect(said, "the mirrors asked are still said, with their age").toMatch(
				/those mirrored from kestrel \(newest file \d+ s old\)\./,
			);
			expect(said, "a mirror mends no unread range").not.toContain(
				"once its mirror carries it",
			);
		});

		it("says nothing of mirrors where this machine has none", async () => {
			const said = await councilFirst(exec, topic(), "proposed");
			expect(said, "no mirror, so none to wait on").not.toContain(
				"another machine",
			);
		});

		it("says nothing of waiting on a mirror where none could be read", async () => {
			mkdirSync(join(mirroredRunsDir(), ".."), { recursive: true });
			writeFileSync(mirroredRunsDir(), "not a folder");

			const said = await councilFirst(exec, topic(), "proposed");
			expect(said, "the trouble is said").toContain("couldn't be listed");
			expect(said, "no mirror was read, so none carries a round").not.toContain(
				"once its mirror carries it",
			);
		});
	});
});
