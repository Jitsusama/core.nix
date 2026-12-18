/**
 * hgate-run.sh as the net under a landing, and what it tells main's
 * judged-main.sh: run as hgate-run.test.ts runs it, against an origin
 * whose main holds a stand-in gate. A net judges a main already made
 * against the main before it, with that main's own gate, or, told
 * SINCE_JUDGED, against the main the judged ref names as it begins.
 */

import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when the
// script it runs, its stand-in gate, the gate that one stands in
// for and the script starts by its name, or one of the four a case
// lays on its main as they stand, changes alone.
import "../../scripts/gate-lists.sh";
import "../../scripts/gate-objects.sh";
import "../../scripts/gate-store-kept.sh";
import "../../scripts/hgate-run.sh";
import "../../scripts/judged-main.sh";
import "../../scripts/lent-check.sh";
import "./hgate-run-check.sh";
import {
	CHECK,
	endedAs,
	gateOf,
	JUDGED,
	judgedOf,
	kept,
	keptGone,
	landed,
	pushed,
	RUN,
	ran,
	read,
	SLOW,
	told,
} from "./support/hgate-run.ts";

afterEach(keptGone);

const NET = { NET: "1", BRANCH: "main" };

describe("hgate-run.sh as a net under a landing", SLOW, () => {
	it("judges a main against the main before it, which its own origin answers", async () => {
		const on = await kept();
		const before = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await landed(on);
		const tree = await git(on.checkout, "rev-parse", "HEAD^{tree}");

		const { code, result, lines } = await ran(on, sha, NET);

		expect(code).toBe(0);
		expect(result).toContain(
			`net: main ${sha} judged against the main before it, ${before}\n`,
		);
		expect(result).toContain(
			`lent-check-gate: main's gate judged ${sha} against ${before}, `,
		);
		expect(result).toContain(`\ntree ${tree} main ${before} load `);
		expect(lines.at(-1)).toMatch(endedAs(0));
	});

	it("judges with the gate of the main it is laid at, though main has moved on since", async () => {
		const on = await kept();
		const sha = await landed(on, {
			"scripts/lent-check.sh": gateOf("the landing's"),
		});
		await landed(on, { "scripts/lent-check.sh": gateOf("a later main's") });

		const { result } = await ran(on, sha, NET);

		expect(result).toContain("lent-check-gate: the landing's gate judged\n");
		expect(result).not.toContain("a later main's gate judged");
	});

	it("ends 96 at a commit origin's main doesn't hold, whose own gate would judge it", async () => {
		const on = await kept();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await pushed(on, {
			"scripts/lent-check.sh": gateOf("the head's"),
		});

		const { code, result } = await ran(on, sha, { NET: "1" });

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: a net is of a commit main holds, and origin's main ${main} doesn't hold this one\n`,
		);
		expect(result).not.toContain("the head's gate judged");
	});

	it("ends 96 at a main with no parent to be judged against", async () => {
		const on = await kept();
		await git(on.checkout, "checkout", "-q", "--orphan", "alone");
		await git(on.checkout, "commit", "-q", "-m", "a first commit");
		await git(on.checkout, "push", "-q", "origin", "+HEAD:main");
		const sha = await git(on.checkout, "rev-parse", "HEAD");

		const { code, result } = await ran(on, sha, NET);

		expect(code).toBe(96);
		expect(result).toContain(
			"stopped: the head has no first parent to be judged against\n",
		);
	});

	it("leaves no clone, no gate and no copy of the origin behind it", async () => {
		const on = await kept();
		const sha = await landed(on);

		const { code } = await ran(on, sha, NET);

		expect(code).toBe(0);
		for (const name of ["work", "gate", "before.git"])
			expect(
				existsSync(join(on.run, name)),
				`${name} is still in the run folder`,
			).toBe(false);
	});
});

/** A kept machine whose main holds judged-main.sh's stand-in beside its gate. */
const telling = (more: Record<string, string> = {}) =>
	kept({
		"scripts/lent-check.sh": CHECK,
		"scripts/judged-main.sh": JUDGED,
		host: "unowed\n",
		...more,
	});

describe("hgate-run.sh as a net since the judged main", SLOW, () => {
	/** A net told to judge since the main `names`, which the ref names. */
	const since = (names: string) => ({
		...NET,
		SINCE_JUDGED: "1",
		FAKE_JUDGED_NAMES: names,
	});

	it("judges a main against the main the judged ref names, and records its tree since that main", async () => {
		const on = await telling();
		const judged = await git(on.checkout, "rev-parse", "HEAD");
		await landed(on, { "between.txt": "a landing no net judged\n" });
		const sha = await landed(on);
		const tree = await git(on.checkout, "rev-parse", "HEAD^{tree}");
		const from = `file://${on.bare}`;

		const { code, result, lines } = await ran(on, sha, since(judged));

		expect(code).toBe(0);
		expect(result).toContain(
			`net: main ${sha} judged against ${judged}, the main the judged ref named as the run began, 2 landing(s) behind it\n`,
		);
		expect(result).toContain(
			`lent-check-gate: main's gate judged ${sha} against ${judged}, `,
		);
		expect(told(on)).toEqual([
			`read in work from ${from}`,
			`move in work from ${from}`,
			`record ${tree} ${judged} in work from ${from}`,
			`move in work from ${from}`,
		]);
		expect(result).toContain(`judged: record ${tree} ${judged} rc=0\n`);
		expect(lines.at(-1)).toMatch(endedAs(0));
	});

	// The scripts as they stand, on an origin of the test's own: what
	// the stand-in is only told, done.
	it("moves the judged ref to the main it judged, over the landings between, by main's own judged-main.sh", async () => {
		const own = (name: string) => ({
			[`scripts/${name}`]: readFileSync(join(dirname(RUN), name), "utf8"),
		});
		const on = await telling({
			...own("judged-main.sh"),
			...own("gate-objects.sh"),
			...own("gate-lists.sh"),
			...own("gate-store-kept.sh"),
		});
		const judged = await git(on.checkout, "rev-parse", "HEAD");
		await git(on.bare, "update-ref", "refs/judged/main", judged);
		await landed(on, { "between.txt": "a landing no net judged\n" });
		const sha = await landed(on);

		const { code } = await ran(on, sha, { ...NET, SINCE_JUDGED: "1" });

		expect(code).toBe(0);
		expect(await git(on.bare, "rev-parse", "refs/judged/main")).toBe(sha);
		expect(read(join(on.run, "out", "judged.log"))).toContain(
			`moved from ${judged} to ${sha}, stepping over 1 main(s)`,
		);
	});

	it.each([
		["this main", "is this main", false],
		["a main past it", "holds this main", true],
	])(
		"ends 0, judging and recording nothing, where the judged ref names %s",
		async (_which, how, past) => {
			const on = await telling();
			const sha = await landed(on);
			const names = past ? await landed(on, { "past.txt": "past\n" }) : sha;

			const { code, result } = await ran(on, sha, since(names));

			expect(code).toBe(0);
			expect(result).toContain(
				`net: the judged ref names ${names}, which ${how}, so nothing was judged\n`,
			);
			expect(result).not.toContain("part install");
			expect(told(on)).toEqual([`read in work from file://${on.bare}`]);
		},
	);

	it("ends 96 where the judged ref names no main", async () => {
		const on = await telling();
		const sha = await landed(on);

		const { code, result } = await ran(on, sha, since(""));

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the judged ref names no main, or couldn't be read (out/judged.log says which), so there is no judged main to judge ${sha} since`,
		);
		expect(result).not.toContain("part install");
	});

	it("ends 96 where the judged ref names a commit that is none of main's landings", async () => {
		const on = await telling();
		const stray = await pushed(on);
		await git(on.checkout, "checkout", "-q", "--detach", "origin/main");
		const sha = await landed(on);

		const { code, result } = await ran(on, sha, since(stray));

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: the judged ref names ${stray}, which isn't among origin's main's first parents, so it is no main to judge ${sha} since\n`,
		);
	});

	it("ends 96 where main holds no judged-main.sh to read the ref by", async () => {
		const on = await kept();
		const judged = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await landed(on);

		const { code, result } = await ran(on, sha, since(judged));

		expect(code).toBe(96);
		expect(result).toContain(
			`stopped: main ${sha} holds no scripts/judged-main.sh, so nothing reads the judged ref`,
		);
	});

	it.each([
		["with no NET beside it", { SINCE_JUDGED: "1" }, "without NET=1"],
		[
			"that is neither 1 nor nothing",
			{ ...NET, SINCE_JUDGED: "0" },
			"SINCE_JUDGED is '0'",
		],
	])("refuses a SINCE_JUDGED %s", async (_what, given, says) => {
		const on = await telling();
		const sha = await landed(on);

		const { code, err, result } = await ran(on, sha, given);

		expect(code).toBe(99);
		expect(err).toContain(says);
		expect(result).toBe("");
	});
});

describe("hgate-run.sh telling main's judged-main.sh", SLOW, () => {
	it("moves, then at an end of 0 records the tree judged and moves again", async () => {
		const on = await telling();
		const sha = await pushed(on);
		const tree = await git(on.checkout, "rev-parse", "HEAD^{tree}");
		const from = `file://${on.bare}`;

		const { code, result } = await ran(on, sha);

		expect(code).toBe(0);
		expect(told(on)).toEqual([
			`move in work from ${from}`,
			`record ${tree} in work from ${from}`,
			`move in work from ${from}`,
		]);
		expect(result).toContain(`judged: record ${tree} rc=0\n`);
	});

	it("records nothing where the check failed", async () => {
		const on = await telling();
		const sha = await pushed(on, { ends: "3\n" });

		const { code, result } = await ran(on, sha);

		expect(code).toBe(3);
		expect(told(on)).toEqual([`move in work from file://${on.bare}`]);
		expect(result).not.toContain("judged: record");
	});

	it("records nothing where test:host went unsaid", async () => {
		const on = await kept({
			"scripts/lent-check.sh": CHECK,
			"scripts/judged-main.sh": JUDGED,
		});
		const sha = await pushed(on);

		const { code } = await ran(on, sha);

		expect(code).toBe(90);
		expect(told(on)).toEqual([`move in work from file://${on.bare}`]);
	});

	it("records nothing where the gate laid apart was written to", async () => {
		const on = await telling();
		const sha = await pushed(on, { spoils: "file\n" });

		const { code } = await ran(on, sha);

		expect(code).toBe(97);
		expect(told(on)).toEqual([`move in work from file://${on.bare}`]);
	});

	it("says nothing was recorded where main holds none, though the head brought one", async () => {
		const on = await kept();
		const main = await git(on.checkout, "rev-parse", "HEAD");
		const sha = await pushed(on, {
			"scripts/judged-main.sh": judgedOf("the head's"),
		});

		const { code, result } = await ran(on, sha);

		expect(code).toBe(0);
		expect(told(on)).toEqual([]);
		expect(result).toContain(
			`judged: unrecorded, main's ${main} holds no scripts/judged-main.sh\n`,
		);
	});

	it("runs main's, never the one a head rewrote", async () => {
		const on = await telling();
		const sha = await pushed(on, {
			"scripts/judged-main.sh": judgedOf("the head's"),
		});

		const { code } = await ran(on, sha);

		expect(code).toBe(0);
		expect(told(on)).toHaveLength(3);
		expect(told(on).join("\n")).not.toContain("the head's was told");
	});

	it("ends 0 all the same where the record failed, and says how it ended", async () => {
		const on = await telling();
		const sha = await pushed(on);
		const tree = await git(on.checkout, "rev-parse", "HEAD^{tree}");

		const { code, result, lines } = await ran(on, sha, {
			FAKE_JUDGED_EXIT: "7",
		});

		expect(code).toBe(0);
		expect(result).toContain(`judged: record ${tree} rc=7\n`);
		expect(lines.at(-1)).toMatch(endedAs(0));
	});

	it("names the origin the clone came from, though a net's own origin is its copy", async () => {
		const on = await telling();
		const sha = await landed(on);
		const tree = await git(on.checkout, "rev-parse", "HEAD^{tree}");
		const from = `file://${on.bare}`;

		const { code } = await ran(on, sha, NET);

		expect(code).toBe(0);
		expect(told(on)).toEqual([
			`move in work from ${from}`,
			`record ${tree} in work from ${from}`,
			`move in work from ${from}`,
		]);
	});
});
