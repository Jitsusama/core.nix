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
 */

import { execFileSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	type CommitStatus,
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import { restoreSessionModes } from "../../../../lib/guardian/policy.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
// For the time it gives a case that drives real git on a busy machine.
import "../../../support/git-fixture.ts";
import { mergingBackend, panelChange } from "../../support/merging-backend.ts";
import {
	activate,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

const KEY = "delta:quay/world";

/** The status the repository says its gate's yes is written as. */
const STATUS = "gate-tool/ready";

/** Where a repository says that status, from its checkout's top. */
const YES_FILE = ".pi/merge-gate-yes.json";

/** What the repository says of its gate's yes, unless a case says otherwise. */
const YES = { status: STATUS, minutes: 2 };

/** What a host says of a merge whose head lacks the status. */
const STATUS_WANTED = `merging pull request 438 failed: gh: Repository rule violations found\n\nRequired status check "${STATUS}" is expected.\n\n (HTTP 405)`;

/** What a host holds of the topic's statuses, or that it reads none. */
type Held = CommitStatus[] | Error | undefined;

/** One file of a commit, as fast-import reads it. */
function file(path: string, content: string): string {
	return `M 100644 inline ${path}\ndata ${Buffer.byteLength(content)}\n${content}\n`;
}

/** One commit on `branch`, from `from` where it has a parent, holding `files`. */
function commit(
	branch: string,
	from: string | undefined,
	files: string,
): string {
	return [
		`commit refs/heads/${branch}`,
		"committer Test <test@example.com> 1700000000 +0000",
		`data ${branch.length}`,
		branch,
		...(from === undefined ? [] : [`from refs/heads/${from}`]),
		files,
	].join("\n");
}

/** Write `stream` into the bare repository at `origin`, signing nothing. */
function imported(origin: string, stream: string): void {
	execFileSync("git", ["--git-dir", origin, "fast-import", "--quiet"], {
		input: stream,
	});
}

let root: string;
let origin: string;
let checkout: string;

/** The commit `name` is at on origin, in full. */
function at(name: string): string {
	return execFileSync(
		"git",
		["--git-dir", origin, "rev-parse", `refs/heads/${name}`],
		{ encoding: "utf8" },
	).trim();
}

/** Move origin's main to where `branch` is, as a merge landing does. */
function mainMovesTo(branch: string): void {
	execFileSync("git", [
		"--git-dir",
		origin,
		"update-ref",
		"refs/heads/main",
		`refs/heads/${branch}`,
	]);
}

/** Each head the gate was run with, in order. */
function gateRan(): string[] {
	const kept = join(root, "ran");
	return existsSync(kept)
		? readFileSync(kept, "utf8").split("\n").filter(Boolean)
		: [];
}

/**
 * A repository at origin whose main names a gate that keeps each head
 * it is run with and exits `exit`, and says of its yes what `yes`
 * holds (nothing where that is null); a `topic` that adds topic.txt
 * to main, a `quiet` that adds another file to it and a `clash` that
 * adds topic.txt too; and a checkout cloned from it.
 */
function repository({
	yes = YES,
	exit = 0,
}: {
	yes?: unknown;
	exit?: number;
} = {}): void {
	writeFileSync(
		join(root, "gate.sh"),
		`echo "$1" >> ${JSON.stringify(join(root, "ran"))}\necho "the gate's own word" >&2\nexit ${exit}\n`,
	);
	const gate = { command: `sh ${join(root, "gate.sh")}`, minutes: 1 };
	execFileSync("git", [
		"init",
		"-q",
		"--bare",
		"--initial-branch=main",
		origin,
	]);
	imported(
		origin,
		[
			commit(
				"main",
				undefined,
				file(".pi/merge-gate.json", JSON.stringify(gate)) +
					(yes === null ? "" : file(YES_FILE, JSON.stringify(yes))) +
					file("shared.txt", "shared\n"),
			),
			commit("topic", "main", file("topic.txt", "the change's\n")),
			commit("quiet", "main", file("other.txt", "another's\n")),
			commit("clash", "main", file("topic.txt", "another's\n")),
			"",
		].join("\n"),
	);
	execFileSync("git", ["clone", "-q", origin, checkout]);
}

/** A yes on the topic as its gate writes one, said with main where `main` is. */
function yesSaid(
	main = "main",
	part: Partial<CommitStatus> = {},
): CommitStatus {
	return {
		context: STATUS,
		state: "success",
		description: `ready said yes to ${at("topic").slice(0, 12)}, with main at ${at(main).slice(0, 12)}`,
		at: new Date(Date.now() - 20_000).toISOString(),
		...part,
	};
}

/**
 * A host of quay/world whose change 438 stands at the topic, and that
 * holds `held` as the topic's statuses, newest first, and none on any
 * other commit; `asked` keeps each commit its statuses were asked for.
 * `held` left out, it is a host that reads no commit's statuses.
 */
function host(
	held?: CommitStatus[] | Error,
	ending: "merged" | { refused: string } = "merged",
) {
	const asked: string[] = [];
	const { provider, merges } = mergingBackend(
		{ ...panelChange(at("topic")), base: "main" },
		ending,
		held === undefined
			? undefined
			: async (commit) => {
					asked.push(commit);
					if (held instanceof Error) throw held;
					return commit === at("topic") ? held : [];
				},
	);
	registerReviewProvider(provider);
	return { merges, asked };
}

/**
 * Merge 438 from the checkout, answering what the tool said, or what
 * it threw where the host's merge failed, and the details beside it.
 */
async function merged(): Promise<{ text: string; details: unknown }> {
	const stub = activate();
	try {
		const answer = (await toolNamed(stub, "review_offer").execute(
			"1",
			{
				action: "merge",
				person: "The bar keeps its branch.",
				change: "438",
				repo: checkout,
			},
			undefined,
			undefined,
			HEADLESS,
		)) as { content: { text: string }[]; details?: unknown };
		return {
			text: answer.content.map((part) => part.text).join(""),
			details: answer.details,
		};
	} catch (error) {
		return {
			text: error instanceof Error ? error.message : String(error),
			details: undefined,
		};
	}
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

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "gate-yes-"));
	// The origin's folder ends as the repository is named, so the
	// checkout reads as one of quay/world.
	mkdirSync(join(root, "quay"));
	origin = join(root, "quay", "world.git");
	checkout = join(root, "checkout");
});
afterEach(() => {
	vi.unstubAllEnvs();
	clearReviewProviders();
	clearTargetBindings();
	rmSync(packageConfigPath(), { force: true });
	restoreSessionModes({});
	rmSync(root, { recursive: true, force: true });
});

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

	it("where the checkout doesn't hold where main stands on origin now", async () => {
		repository();
		const { merges } = host([yesSaid("main")]);
		imported(
			origin,
			`${commit("late", "main", file("late.txt", "after the clone\n"))}\n`,
		);
		mainMovesTo("late");

		const { text } = await merged();

		ranAsBefore(merges, text);
	});

	it("where this machine's config names the gate, whose word wins, and asks the host for none", async () => {
		repository();
		const { merges, asked } = host([yesSaid()]);
		mkdirSync(dirname(packageConfigPath()), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({
				version: 1,
				sections: {
					review: {
						merge: {
							gates: {
								[KEY]: { command: `sh ${join(root, "gate.sh")}`, minutes: 1 },
							},
						},
					},
				},
			}),
		);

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
