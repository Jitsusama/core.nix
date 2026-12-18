/**
 * A merge goes on a gate's yes that already stands on the head at its
 * host, and runs the gate wherever one doesn't.
 *
 * On 17 December a worker machine's gate program was older than the
 * one its repository's own branch builds, and twice refused a head
 * that already held the gate's yes, written as a commit status by a
 * run on another machine. A repository now says which status its
 * gate's yes is written as, in `.pi/merge-gate-yes.json` beside the
 * gate's file, and a merge reads the head's statuses before it runs
 * the gate: a fresh success on the exact head, said with a base that
 * origin's base still holds and has moved no path of the change's
 * since, goes to the merge with the gate not run again.
 *
 * The same day a head was refused three times in nine minutes because
 * main took another merge while the gate read it, as it did every
 * minute. Such a move is now weighed as a yes's base is: a main that
 * holds the one the gate read and has moved no path of the change's
 * goes on to the merge, and under any other the gate reads the head
 * again, three reads at most, with no word of a rebase.
 *
 * And the same day a host refused a merge whose every read here had
 * passed, because main took another merge between the last of them
 * and the host's own; the same merge asked again seconds later went
 * through. Such a merge now holds the head to its gate again, as the
 * base then stands, and asks the host again, three times at most.
 *
 * On 18 December a change lowered a held count to main's own figure,
 * a file whose check weighs the whole tree. Two merges after its yes
 * added repeated lines in files it never touched, the yes was taken a
 * minute old since main had moved no path of the change's, and main
 * failed that check for six minutes. A repository now names such paths
 * beside the status, as `wholeTree`, and a change that moves one keeps
 * a yes, or a read of its gate, only for the very main it was said
 * with.
 *
 * Long because every case is one way a yes, or a read of the gate, is
 * held to the base a merge lands on, and each stands on the one
 * origin, checkout, gate script and host that
 * ../../support/gate-yes-origin.ts builds.
 */

import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import {
	type CommitStatus,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import {
	anOriginEachCase,
	at,
	checkout,
	commit,
	file,
	gateRan,
	host,
	imported,
	KEY,
	landing,
	mainMovesTo,
	merged,
	origin,
	repository,
	root,
	STATUS,
	short,
	YES,
	YES_FILE,
	yesSaid,
} from "../../support/gate-yes-origin.ts";
import {
	type MergeEndings,
	mergingBackend,
	panelChange,
	reviewIs,
} from "../../support/merging-backend.ts";

/** What a host says of a merge whose head lacks the status. */
const STATUS_WANTED = `merging pull request 438 failed: gh: Repository rule violations found\n\nRequired status check "${STATUS}" is expected.\n\n (HTTP 405)`;

/** What a host holds of the topic's statuses, or that it reads none. */
type Held = CommitStatus[] | Error | undefined;

/**
 * Origin holds a `late` on main that adds another file, and that the
 * checkout, cloned before it, doesn't hold.
 */
function lateOnOrigin(): void {
	const added = commit("late", "main", file("late.txt", "after the clone\n"));
	imported(origin, `${added}\n`);
}

/** Where git writes what it fetched: a folder there fails every fetch. */
const fetchedTo = () => join(checkout, ".git", "FETCH_HEAD");

/** The checkout can fetch nothing from here on. */
const fetchesFail = () => execFileSync("mkdir", [fetchedTo()]);

/** What a gate runs as it reads: each of `steps` at its own read, in order, and nothing after. */
function inTurn(...steps: string[]): string {
	const ran = JSON.stringify(join(root, "ran"));
	return [
		`case $(wc -l < ${ran} | tr -d ' ') in`,
		...steps.map((step, read) => `${read + 1}) ${step} ;;`),
		"esac",
	].join("\n");
}

/** That the gate ran with the topic and the merge went on its pass, as before. */
function ranAsBefore(merges: unknown[], text: string): void {
	expect(gateRan(), "the gate ran with the head").toEqual([at("topic")]);
	expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
	expect(text).toMatch(/^✔ quay\/world#438 merged at deadbeefcafe\./u);
	expect(text, "no yes is said to have stood").not.toContain(
		"was not run again here",
	);
	expect(text, "a gate that passed says nothing of the yes").not.toContain(
		"The gate's yes was not taken",
	);
}

anOriginEachCase();

describe("a merge whose gate's yes already stands on the head at its host", () => {
	it("goes to the merge without running the gate, and says the yes it went on", async () => {
		repository();
		const yes = yesSaid();
		const { merges, asked } = host([yes]);

		const { text, details } = await merged();

		expect(gateRan(), "the gate was not run").toEqual([]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(asked, "the head's statuses, by its whole name").toEqual([
			at("topic"),
		]);
		expect(text).toContain(
			` Its merge gate \`sh ${join(root, "gate.sh")}\` was not run again here: the gate's yes already stood on ${at("topic").slice(0, 12)} at its host, as the status "${STATUS}" written at ${yes.at?.slice(0, 16)}Z, under a minute before: ${JSON.stringify(yes.description)}. Origin's main still stands at ${at("main").slice(0, 12)}.`,
		);
		expect(details).toMatchObject({ merged: true, mergeGate: "standing" });
	});

	it("goes on a yes said with a main that origin's main still holds, where main has moved no path the change moves", async () => {
		repository();
		const yes = yesSaid("main");
		const { merges } = host([yes]);
		const saidWith = at("main").slice(0, 12);
		mainMovesTo("quiet");

		const { text } = await merged();

		expect(gateRan(), "the gate was not run").toEqual([]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			` Origin's main, now at ${at("quiet").slice(0, 12)}, holds ${saidWith} and has moved no path since that the change moves.`,
		);
	});

	it("fetches main where the checkout doesn't hold where it stands on origin now, and goes on the yes", async () => {
		repository();
		const { merges } = host([yesSaid("main")]);
		const saidWith = at("main").slice(0, 12);
		lateOnOrigin();
		mainMovesTo("late");

		const { text } = await merged();

		expect(gateRan(), "the gate was not run").toEqual([]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			` Origin's main, now at ${at("late").slice(0, 12)}, holds ${saidWith} and has moved no path since that the change moves.`,
		);
	});

	it("takes the newest status of the name, with others of other names above it", async () => {
		repository();
		const { merges } = host([
			{ context: "ci/build", state: "failure" },
			yesSaid(),
			yesSaid("main", { state: "failure" }),
		]);

		const { text } = await merged();

		expect(gateRan(), "the gate was not run").toEqual([]);
		expect(merges, text).toHaveLength(1);
	});

	it("says so where the host then refuses the merge for that status", async () => {
		repository();
		host([yesSaid()], { refused: STATUS_WANTED });

		const { text } = await merged();

		expect(text).toContain(
			`quay/world#438 was not merged: its host wants the status "${STATUS}" on ${at("topic").slice(0, 12)}, though a yes of its merge gate was read as standing there before the merge was asked, so the gate was not run here. Where a no has since been written over that yes, merge again and the gate runs here; where it is another check still running, wait for it.`,
		);
		expect(text, "the host's own words are kept").toContain(
			`Required status check "${STATUS}" is expected.`,
		);
	});
});

describe("a merge whose gate's yes doesn't stand on the head runs the gate as before", () => {
	it("where the host holds the status on another commit", async () => {
		repository();
		const { provider, merges } = mergingBackend(
			{ ...panelChange(at("topic")), base: "main" },
			"merged",
			async (asked) => (asked === at("quiet") ? [yesSaid()] : []),
		);
		registerReviewProvider(provider);

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where the newest status of the name is a failure over an earlier success", async () => {
		repository();
		const { merges } = host([yesSaid("main", { state: "failure" }), yesSaid()]);

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where the status is pending", async () => {
		repository();
		const { merges } = host([yesSaid("main", { state: "pending" })]);

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where the success is older than the repository lets a yes stand", async () => {
		repository();
		const { merges } = host([
			yesSaid("main", { at: new Date(Date.now() - 150_000).toISOString() }),
		]);

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it.each([
		["says no time", undefined],
		["says a time that is none", "yesterday"],
		[
			"says a time ahead of this machine's clock",
			new Date(Date.now() + 600_000).toISOString(),
		],
	])("where the success %s", async (_what, time) => {
		repository();
		const { at: _at, ...timeless } = yesSaid();
		const { merges } = host([
			time === undefined ? timeless : { ...timeless, at: time },
		]);

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where the host's statuses can't be read", async () => {
		repository();
		const { merges } = host(new Error("gh: HTTP 502"));

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where the host reads no commit's statuses", async () => {
		repository();
		const { merges } = host();

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where the repository names no status, and asks the host for none", async () => {
		repository({ yes: null });
		const { merges, asked } = host([yesSaid()]);

		const { text } = await merged();

		ranAsBefore(merges, text);
		expect(asked, "no status was asked for").toEqual([]);
	});

	it("where the repository's word on its yes can't be read as one", async () => {
		repository({ yes: { status: STATUS, minuts: 2 } });
		const { merges, asked } = host([yesSaid()]);

		const { text } = await merged();

		ranAsBefore(merges, text);
		expect(asked, "no status was asked for").toEqual([]);
	});

	it("where the status doesn't say the main it was said with", async () => {
		repository();
		const { merges } = host([
			yesSaid("main", {
				description: `ready said yes to ${at("topic").slice(0, 12)}`,
			}),
		]);

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where main has moved a path the change moves since the yes", async () => {
		repository();
		const { merges } = host([yesSaid("main")]);
		mainMovesTo("clash");

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where the main the yes was said with is no ancestor of origin's main now", async () => {
		repository();
		const { merges } = host([yesSaid("quiet")]);

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where this machine's config names the gate, whose word wins, and asks the host for none", async () => {
		repository();
		const { merges, asked } = host([yesSaid()]);
		reviewIs({
			merge: {
				gates: {
					[KEY]: { command: `sh ${join(root, "gate.sh")}`, minutes: 1 },
				},
			},
		});

		const { text } = await merged();

		ranAsBefore(merges, text);
		expect(asked, "no status was asked for").toEqual([]);
	});
});

describe("a gate that refuses a head whose yes was looked for and not taken", () => {
	it("says why the yes wasn't taken, ahead of the gate's own refusal", async () => {
		repository({ exit: 1 });
		const stale = yesSaid("main", {
			at: new Date(Date.now() - 150_000).toISOString(),
		});
		const { merges } = host([stale]);

		const { text } = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(gateRan()).toEqual([at("topic")]);
		expect(text.split("\n")[0]).toBe(
			`⊘ The gate's yes was not taken from the host (the newest status "${STATUS}" on ${at("topic").slice(0, 12)} was written at ${stale.at?.slice(0, 16)}Z, more than the 2 minutes ago a yes stands for), so the gate ran here.`,
		);
		expect(text.split("\n")[1]).toBe(
			`The merge gate \`sh ${join(root, "gate.sh")}\` refused ${at("topic").slice(0, 12)} (exit 1), so it was not merged.`,
		);
		expect(text).toContain("the gate's own word");
	});

	it.each([
		[
			"a failure",
			(): Held => [yesSaid("main", { state: "failure" })],
			() =>
				`the newest status "${STATUS}" on ${at("topic").slice(0, 12)} is failure, not success`,
		],
		[
			"no status of the name",
			(): Held => [{ context: "ci/build", state: "success" }],
			() =>
				`the host holds no status "${STATUS}" on ${at("topic").slice(0, 12)}`,
		],
		[
			"a host that can't be read",
			(): Held => new Error("gh: HTTP 502"),
			() =>
				`the statuses on ${at("topic").slice(0, 12)} couldn't be read: gh: HTTP 502`,
		],
		[
			"a host that reads no statuses",
			(): Held => undefined,
			() => "delta reads no commit's statuses",
		],
		[
			"a main no ancestor of origin's",
			(): Held => [yesSaid("quiet")],
			() =>
				`${at("quiet").slice(0, 12)}, the main the yes was said with, is no ancestor of ${at("main").slice(0, 12)}, where main stands on origin now`,
		],
	])("names %s as why", async (_what, held, why) => {
		repository({ exit: 1 });
		const { merges } = host(held());

		const { text } = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text.split("\n")[0]).toBe(
			`⊘ The gate's yes was not taken from the host (${why()}), so the gate ran here.`,
		);
	});

	it("names the path main has moved that the change moves too", async () => {
		repository({ exit: 1 });
		host([yesSaid("main")]);
		const saidWith = at("main").slice(0, 12);
		mainMovesTo("clash");

		const { text } = await merged();

		expect(text.split("\n")[0]).toBe(
			`⊘ The gate's yes was not taken from the host (main has moved topic.txt since ${saidWith}, the main the yes was said with, and the change moves it too), so the gate ran here.`,
		);
	});

	it("says nothing of a yes where the repository names no status", async () => {
		repository({ yes: null, exit: 1 });
		host([yesSaid()]);

		const { text } = await merged();

		expect(text.split("\n")[0]).toBe(
			`⊘ The merge gate \`sh ${join(root, "gate.sh")}\` refused ${at("topic").slice(0, 12)} (exit 1), so it was not merged.`,
		);
	});
});

describe("a merge of a change that moves a path its repository weighs against the whole tree", () => {
	/** What the repository says of its yes, naming `paths` as weighed against the whole tree. */
	const naming = (...paths: string[]) => ({ ...YES, wholeTree: paths });

	/** Why the topic, which moves `path`, keeps no yes once main has moved to `quiet`. */
	const weighed = (path: string, saidWith: string, was: string) =>
		`the change moves ${path}, which ${YES_FILE} names as weighed against the whole tree, and main has moved other.txt since ${saidWith}, the main ${was}`;

	it("runs the gate where main has moved elsewhere since a yes a minute old, and says why as it merges", async () => {
		repository({ yes: naming("topic.txt") });
		const { merges } = host([
			yesSaid("main", { at: new Date(Date.now() - 60_000).toISOString() }),
		]);
		const saidWith = short("main");
		mainMovesTo("quiet");

		const { text, details } = await merged();

		expect(gateRan(), "the gate ran with the head").toEqual([at("topic")]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			`merged at deadbeefcafe. The gate's yes was not taken from the host (${weighed("topic.txt", saidWith, "the yes was said with")}), so the gate ran here.`,
		);
		expect(details, "the gate ran").not.toHaveProperty("mergeGate");
	});

	it("merges nothing where the gate then refuses, and opens its refusal with why it ran", async () => {
		repository({ yes: naming("topic.txt"), exit: 1 });
		const { merges } = host([yesSaid("main")]);
		const saidWith = short("main");
		mainMovesTo("quiet");

		const { text } = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text.split("\n")[0]).toBe(
			`⊘ The gate's yes was not taken from the host (${weighed("topic.txt", saidWith, "the yes was said with")}), so the gate ran here.`,
		);
	});

	it("reads a named folder as all that is under it", async () => {
		repository({ yes: naming("counts/"), moves: "counts/held.txt", exit: 1 });
		host([yesSaid("main")]);
		const saidWith = short("main");
		mainMovesTo("quiet");

		const { text } = await merged();

		expect(gateRan(), "the gate ran with the head").toEqual([at("topic")]);
		expect(text.split("\n")[0]).toContain(
			`(${weighed("counts/held.txt", saidWith, "the yes was said with")})`,
		);
	});

	it("goes on a yes said with the very main that origin's main still stands at", async () => {
		repository({ yes: naming("topic.txt") });
		const { merges } = host([yesSaid()]);

		const { text, details } = await merged();

		expect(gateRan(), "the gate was not run").toEqual([]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(` Origin's main still stands at ${short("main")}.`);
		expect(details).toMatchObject({ merged: true, mergeGate: "standing" });
	});

	it("goes on the yes of a change that moves no named path, as where none is named", async () => {
		// One begins as the change's path does and is no folder over it.
		repository({ yes: naming("shared.txt", "topic", "counts") });
		const { merges } = host([yesSaid("main")]);
		const saidWith = short("main");
		mainMovesTo("quiet");

		const { text } = await merged();

		expect(gateRan(), "the gate was not run").toEqual([]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			` Origin's main, now at ${short("quiet")}, holds ${saidWith} and has moved no path since that the change moves.`,
		);
	});

	it("reads the gate again where main moved at all while the gate read the head", async () => {
		repository({
			yes: naming("topic.txt"),
			during: inTurn(landing("quiet")),
		});
		const was = short("main");
		const { merges } = host([]);

		const { text } = await merged();

		expect(gateRan(), "the gate read the head twice").toEqual([
			at("topic"),
			at("topic"),
		]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			`merged at deadbeefcafe. main moved on origin from ${was} to ${short("quiet")} while the merge gate read ${short("topic")}: ${weighed("topic.txt", was, "the gate read")}. So the gate read ${short("topic")} again with origin's main at ${short("quiet")}, and passed it.`,
		);
	});

	it("lets the gate's read stand through such a move for a change that moves no named path", async () => {
		repository({ yes: naming("shared.txt"), during: landing("quiet") });
		const { merges } = host([]);

		const { text } = await merged();

		expect(gateRan(), "the gate read the head once").toEqual([at("topic")]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			", and moved no path the change moves, so the gate's read stands.",
		);
	});

	it.each([
		["is no list", "topic.txt"],
		["holds what is no path", ["topic.txt", 7]],
		["names nothing", [""]],
		["names a path from the machine's top", ["/topic.txt"]],
		["names a path that climbs out of the repository", ["../topic.txt"]],
	])(
		"takes no yes, as from any file it can't read as one, where wholeTree %s",
		async (_what, wholeTree) => {
			repository({ yes: { ...YES, wholeTree }, exit: 1 });
			const { asked } = host([yesSaid()]);

			const { text } = await merged();

			expect(gateRan(), "the gate ran with the head").toEqual([at("topic")]);
			expect(asked, "no status was asked for").toEqual([]);
			expect(text.split("\n")[0]).toBe(
				`⊘ The gate's yes was not taken from the host (${YES_FILE} on origin/main should be { "status": ..., "minutes": ... } and may hold "wholeTree" beside them, with status the name of the commit status the gate's yes is written as, minutes a whole number from 1 to 60 and wholeTree a list of paths from the repository's top, each a file or a folder with all under it), so the gate ran here.`,
			);
		},
	);
});

describe("a merge whose checkout can't fetch where origin's main stands now", () => {
	it("merges nothing and runs no gate, since the gate is believed only as origin has it now", async () => {
		repository();
		const { merges } = host([yesSaid("main")]);
		lateOnOrigin();
		mainMovesTo("late");
		fetchesFail();

		const { text } = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(gateRan(), "no gate ran").toEqual([]);
		expect(text.split("\n")[0]).toContain(
			`⊘ Whether ${KEY} names a merge gate couldn't be read in ${checkout}: fetching main from origin failed (exit `,
		);
	});
});

describe("a merge whose base moved on origin while its gate read the head", () => {
	/**
	 * What the merge said, main having moved as `during` says, and
	 * origin having moved as `since` does after the checkout was cloned.
	 */
	async function movedWhileRead(during: string, since = () => {}) {
		repository({ yes: null, during });
		since();
		const was = at("main").slice(0, 12);
		const { merges } = host();
		const { text, details } = await merged();
		expect(gateRan(), "the gate ran once").toEqual([at("topic")]);
		const moved = `main moved on origin from ${was} to ${at("main").slice(0, 12)} while the merge gate read ${at("topic").slice(0, 12)}`;
		return { merges, text, details, moved };
	}

	/**
	 * What the merge said, the gate running `during` at its reads, on a
	 * host holding what `held` gives once the repository stands; `first`
	 * is what is said of main's move to `clash` under the first read.
	 */
	async function readAgain(during: string, held?: () => CommitStatus[]) {
		repository({ yes: held === undefined ? null : YES, during });
		imported(
			origin,
			[
				commit("clash2", "clash", file("topic.txt", "another's again\n")),
				commit("clash3", "clash2", file("topic.txt", "and again\n")),
				"",
			].join("\n"),
		);
		const was = short("main");
		const { merges } = host(held?.());
		const { text, details } = await merged();
		const first = `main moved on origin from ${was} to ${short("clash")} while the merge gate read ${short("topic")}: main has moved topic.txt since ${was}, the main the gate read, and the change moves it too.`;
		return { merges, text, details, first, was };
	}

	it("goes on to the merge where main holds the one the gate read and moved no path the change moves", async () => {
		const { merges, text, details, moved } = await movedWhileRead(
			landing("quiet"),
		);

		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			`merged at deadbeefcafe. ${moved}, and moved no path the change moves, so the gate's read stands.`,
		);
		expect(
			details,
			"the gate ran, so no yes is said to stand",
		).not.toHaveProperty("mergeGate");
	});

	it("reads the gate again where main moved a path the change moves, and merges on its yes", async () => {
		const { merges, text, first } = await readAgain(inTurn(landing("clash")));

		expect(gateRan(), "the gate read the head twice").toEqual([
			at("topic"),
			at("topic"),
		]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			`merged at deadbeefcafe. ${first} So the gate read ${short("topic")} again with origin's main at ${short("clash")}, and passed it.`,
		);
	});

	it("reads the gate again where main no longer holds the one the gate read", async () => {
		const { merges, text, was } = await readAgain(inTurn(landing("apart")));

		expect(gateRan(), "the gate read the head twice").toHaveLength(2);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			`: ${was}, the main the gate read, is no ancestor of ${short("apart")}, where main stands on origin now. So the gate read ${short("topic")} again with origin's main at ${short("apart")}, and passed it.`,
		);
	});

	it("gives the gate's own refusal where it refuses the head at its second read", async () => {
		const { merges, text, first } = await readAgain(
			inTurn(landing("clash"), 'echo "rebase onto main" >&2; exit 1'),
		);

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toBe(
			[
				`⊘ ${first} So the gate read ${short("topic")} again with origin's main at ${short("clash")}, and refused it.`,
				`The merge gate \`sh ${join(root, "gate.sh")}\` refused ${short("topic")} (exit 1), so it was not merged.`,
				"rebase onto main",
			].join("\n"),
		);
	});

	it("says to merge again as it stands, with no word of a rebase, where main moved a path of the change's under each of three reads", async () => {
		const { merges, text, first } = await readAgain(
			inTurn(landing("clash"), landing("clash2"), landing("clash3")),
		);

		expect(gateRan(), "the gate read the head three times").toHaveLength(3);
		expect(merges, "a pair nothing built isn't merged").toEqual([]);
		expect(text).toContain(`⊘ ${first} main moved on origin from `);
		expect(text).toMatch(
			/\. So origin's main moved under the change at each of the gate's 3 reads of [0-9a-f]{12}, and none is of the pair that would merge\. Not merged; merge again as it stands, and the gate reads it against main as it stands then\.$/u,
		);
		expect(text, "a rebase would cost the head its gate").not.toContain(
			"rebase",
		);
	});

	it("goes on the gate's yes where it stands on the head with main where it moved to, the gate not run again", async () => {
		const { merges, text, details, first } = await readAgain(
			inTurn(landing("clash")),
			() => [yesSaid("clash")],
		);

		expect(gateRan(), "the gate read the head once").toEqual([at("topic")]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			`merged at deadbeefcafe. ${first} Its merge gate \`sh ${join(root, "gate.sh")}\` was not run again here: the gate's yes already stood on ${short("topic")} at its host,`,
		);
		expect(text).toContain(` Origin's main still stands at ${short("clash")}.`);
		expect(details).toMatchObject({ merged: true, mergeGate: "standing" });
	});

	it("fetches main where the checkout doesn't hold where it moved to, and goes on to the merge", async () => {
		const { merges, text, moved } = await movedWhileRead(
			landing("late", false),
			lateOnOrigin,
		);

		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(`${moved}, and moved no path the change moves,`);
	});

	it.each([
		[
			"main couldn't be fetched",
			() => `${landing("late", false)} && mkdir ${JSON.stringify(fetchedTo())}`,
			lateOnOrigin,
			() => `fetching main from origin in ${checkout} failed (exit `,
		],
		[
			"a read of the checkout failed",
			() =>
				`${landing("quiet")} && git -C ${JSON.stringify(checkout)} config diff.algorithm none-such`,
			() => {},
			() =>
				`reading what main has moved since ${at("quiet~1").slice(0, 12)} in ${checkout} failed (exit 128): `,
		],
		[
			"the checkout still lacks the head",
			() => landing("quiet"),
			() =>
				imported(
					origin,
					`${commit("topic", "topic^0", file("more.txt", "pushed since\n"))}\n`,
				),
			() =>
				`the checkout at ${checkout} doesn't hold the head ${at("topic").slice(0, 12)}`,
		],
	])(
		"says to merge again as it stands, with no word of a rebase, where %s",
		async (_cause, during, since, why) => {
			const { merges, text, moved } = await movedWhileRead(during(), since);

			expect(text).toContain(
				`⊘ ${moved}, and whether it moved a path the change moves couldn't be read: ${why()}`,
			);
			expect(text).toMatch(/\. Not merged; merge again as it stands\.$/u);
			expect(text, "a rebase would cost the head its gate").not.toContain(
				"rebase",
			);
			expect(merges, "nothing merged").toEqual([]);
		},
	);
});

describe("a merge its host refuses because the base moved as it merged", () => {
	/** What GitHub says of a merge whose base took another merge as it merged. */
	const BASE_MOVED =
		"merging pull request 438 failed: gh: Base branch was modified. Review and try the merge again. (HTTP 405)";

	/**
	 * Merges that the host refuses so `times` and then takes, doing
	 * `meanwhile` as it refuses each; `asked` counts the merges asked.
	 */
	function refusedFirst(times: number, meanwhile = () => {}) {
		const told = { asked: 0 };
		const endings: MergeEndings = (asked) => {
			told.asked = asked;
			if (asked > times) return "merged";
			meanwhile();
			return { refused: BASE_MOVED };
		};
		return { told, endings };
	}

	it("holds the head to its gate again and asks the merge again, saying so", async () => {
		repository({ yes: null });
		const { told, endings } = refusedFirst(1);
		const { merges } = host(undefined, endings);

		const { text, details } = await merged();

		expect(told.asked, "the merge was asked twice").toBe(2);
		expect(gateRan(), "the gate read the head before each").toEqual([
			at("topic"),
			at("topic"),
		]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			"✔ quay/world#438 merged at deadbeefcafe. Its host refused the merge once because main moved as it merged, so the head was held to its merge gate again and the merge asked again.",
		);
		expect(details).toMatchObject({ merged: true, askedAgain: 1 });
	});

	it("goes on the gate's yes where it still stands on the head, the gate not run", async () => {
		repository();
		const { told, endings } = refusedFirst(2);
		const { merges } = host([yesSaid()], endings);

		const { text, details } = await merged();

		expect(told.asked, "the merge was asked three times").toBe(3);
		expect(gateRan(), "the gate was not run").toEqual([]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text).toContain(
			`merged at deadbeefcafe. Its host refused the merge twice because main moved as it merged, so the head was held to its merge gate again and the merge asked again. Its merge gate \`sh ${join(root, "gate.sh")}\` was not run again here:`,
		);
		expect(details).toMatchObject({
			merged: true,
			mergeGate: "standing",
			askedAgain: 2,
		});
	});

	it("runs the gate where the yes it went on no longer stands for main as it moved", async () => {
		repository();
		const { told, endings } = refusedFirst(1, () => mainMovesTo("clash"));
		const { merges } = host([yesSaid()], endings);

		const { text, details } = await merged();

		expect(told.asked, "the merge was asked twice").toBe(2);
		expect(gateRan(), "the gate read the head once main had moved").toEqual([
			at("topic"),
		]);
		expect(merges, text).toEqual([{ expectedHead: at("topic") }]);
		expect(text, "the yes is not said to have stood").not.toContain(
			"was not run again here",
		);
		expect(details, "the gate ran").not.toHaveProperty("mergeGate");
	});

	it("gives the gate's own refusal where it refuses the head then, and asks the merge no more", async () => {
		repository({
			yes: null,
			during: inTurn("true", 'echo "rebase onto main" >&2; exit 1'),
		});
		const { told, endings } = refusedFirst(1);
		const { merges } = host(undefined, endings);

		const { text } = await merged();

		expect(told.asked, "the merge was asked once").toBe(1);
		expect(merges, "nothing merged").toEqual([]);
		expect(text).toBe(
			[
				"⊘ The host of quay/world#438 refused the merge because main moved as it merged, and the merge was not asked again:",
				`The merge gate \`sh ${join(root, "gate.sh")}\` refused ${short("topic")} (exit 1), so it was not merged.`,
				"rebase onto main",
			].join("\n"),
		);
	});

	it("is not asked again of a head that moved since, which is held to the one it merged", async () => {
		repository({ yes: null });
		const pushed = at("quiet");
		const push = { now: () => {} };
		const { told, endings } = refusedFirst(1, () => push.now());
		const { merges, change } = host(undefined, endings);
		push.now = () => {
			change.headCommit = pushed;
		};
		const head = short("topic");

		const { text } = await merged();

		expect(told.asked, "the merge was asked once").toBe(1);
		expect(merges, "nothing merged").toEqual([]);
		expect(gateRan(), "the gate read no other head").toEqual([at("topic")]);
		expect(text).toContain(
			`⊘ The host of quay/world#438 refused the merge because main moved as it merged, and the merge was not asked again:\nquay/world#438 moved to ${pushed.slice(0, 12)} before its merge gate ran, not ${head}. Not merged;`,
		);
	});

	it("stops at three askings where the host says so each time, and says to merge again as it stands", async () => {
		repository({ yes: null });
		const { told, endings } = refusedFirst(3);
		const { merges } = host(undefined, endings);

		const { text } = await merged();

		expect(told.asked, "the merge was asked three times").toBe(3);
		expect(gateRan(), "the gate read the head before each").toHaveLength(3);
		expect(merges, "nothing merged").toEqual([]);
		expect(text).toBe(
			`${BASE_MOVED}\nThe host said so each of the 3 times the merge was asked here, the head held to its merge gate before each. Not merged; merge again as it stands.`,
		);
		expect(text, "a rebase would cost the head its gate").not.toContain(
			"rebase",
		);
	});

	it.each([
		[
			"for a head that moved",
			"merging pull request 438 failed: gh: Head branch was modified. Review and try the merge again. (HTTP 409)",
		],
		[
			"as not mergeable",
			"merging pull request 438 failed: gh: Pull Request is not mergeable (HTTP 405)",
		],
	])("asks once a merge its host refuses %s", async (_why, refused) => {
		repository({ yes: null });
		const told = { asked: 0 };
		const { merges } = host(undefined, (asked) => {
			told.asked = asked;
			return { refused };
		});

		const { text } = await merged();

		expect(told.asked, "the merge was asked once").toBe(1);
		expect(gateRan(), "the gate read the head once").toHaveLength(1);
		expect(merges, "nothing merged").toEqual([]);
		expect(text).toBe(refused);
	});
});

describe("a merge in a session whose commands run in a sandbox", () => {
	it("reads no yes and runs no gate, as before", async () => {
		repository();
		const { merges, asked } = host([yesSaid()]);
		vi.stubEnv("PI_SANDBOX", "fence");

		const { text } = await merged();

		expect(merges, "it merged, the gate unrun").toHaveLength(1);
		expect(gateRan(), "the gate was not run").toEqual([]);
		expect(asked, "no status was asked for").toEqual([]);
		expect(text).toContain(
			`No merge gate is named for ${KEY} in this machine's config, and none was read from the repository (this session's commands run in the fence sandbox,`,
		);
		expect(text).not.toContain("was not run again here");
	});
});
