/**
 * A repository says its own merge gate, and a merge on any machine
 * runs it.
 *
 * A gate was named only in the config of the machine a merge was asked
 * on. A cloud machine's config named none, so on 16 December eight
 * merges of one repository there went to its host unread and were each
 * refused for a status only that repository's gate writes. The gate is
 * now also read from the checkout, in `.pi/merge-gate.json` as origin's
 * own branch holds it, so a change can't edit the gate it is held to,
 * and never in a session whose commands run fenced, which could write
 * what it is read from.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	type Change,
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import { restoreSessionModes } from "../../../../lib/guardian/policy.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import {
	MERGES_ONLY,
	signedInAs,
	stubProvider,
	unused,
} from "../../../support/stub-provider.ts";
import {
	activate,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

const AT = "b8210c7420448a5390ca3b2d8bc65c5ceab2af0f";
const KEY = "delta:quay/world";

/** Where a repository says its gate, from its checkout's top. */
const GATE_FILE = ".pi/merge-gate.json";

/** A gate that passes the head and reads no base. */
const PASSES = { command: `test ${AT} =`, base: "queued" };

/** A gate that refuses every head. */
const REFUSES = { command: "false", base: "queued" };

/** What a host says of a merge whose head lacks the status `named`. */
function statusWanted(named: string): string {
	return `merging pull request 438 failed: gh: Repository rule violations found\n\nRequired status check "${named}" is expected.\n\n (HTTP 405)`;
}

/** The same, of a status named as a program and its verb. */
const STATUS_WANTED = statusWanted("gate-tool/ready");

const proposal: Change = {
	ref: {
		provider: "delta",
		repo: { key: KEY },
		id: "438",
		label: "quay/world#438",
	},
	title: "Make a Panel Cover What It Is Drawn Over",
	body: "",
	state: "open",
	draft: false,
	author: { id: "Jitsusama" },
	base: "main",
	head: "jitsusama/validate-pr-arc",
	headCommit: AT,
	url: "https://example.invalid/438",
};

/**
 * A backend that merges when asked, or answers a merge with the words
 * it is given; its change lands on main, or on the `base` it is given.
 */
function backend(how: string | { base: string } = { base: "main" }) {
	const refusing = typeof how === "string" ? how : undefined;
	const base = typeof how === "string" ? "main" : how.base;
	const merges: unknown[] = [];
	const provider = stubProvider({
		id: "delta",
		priority: 50,
		claimRepo: () => ({ key: KEY }),
		claimReference: (input) => ({
			provider: "delta",
			repo: { key: KEY },
			id: input,
			label: `quay/world#${input}`,
		}),
		capabilities: { authoring: MERGES_ONLY },
		facets: {
			conversation: signedInAs("Jitsusama"),
			changes: {
				fetch: async () => ({ ...proposal, base }),
				diff: unused("diff a change"),
			},
			authoring: {
				propose: unused("propose a change"),
				edit: unused("edit a change"),
				close: unused("close a change"),
				merge: async (
					_change: unknown,
					{ trailer: _trailer, ...request }: { trailer?: string },
				) => {
					if (refusing !== undefined) throw new Error(refusing);
					merges.push(request);
					return { kind: "merged" as const, commit: "deadbeefcafe" };
				},
			},
		},
	});
	return { provider, merges };
}

let repo: string;
let scratch: string;
beforeEach(async () => {
	repo = await freshRepo("repo-gate");
	scratch = mkdtempSync(join(tmpdir(), "repo-gate-"));
	await git(
		repo,
		"remote",
		"add",
		"origin",
		"https://example.invalid/quay/world.git",
	);
});
afterEach(() => {
	vi.unstubAllEnvs();
	clearReviewProviders();
	clearTargetBindings();
	rmSync(packageConfigPath(), { force: true });
	restoreSessionModes({});
	disposeRepo(repo);
	rmSync(scratch, { recursive: true, force: true });
});

/** Commit `gate` as the repository's gate file, where the checkout stands. */
async function commitGate(gate: unknown): Promise<void> {
	mkdirSync(join(repo, ".pi"), { recursive: true });
	writeFileSync(join(repo, GATE_FILE), JSON.stringify(gate));
	await git(repo, "add", GATE_FILE);
	await git(repo, "commit", "-q", "-m", "say the gate");
}

/**
 * Have origin's `branch` be where the checkout stands, as a fetch
 * leaves it, and main be the branch the clone says is origin's own.
 */
async function originHasIt(branch = "main"): Promise<void> {
	await git(repo, "update-ref", `refs/remotes/origin/${branch}`, "HEAD");
	await git(
		repo,
		"symbolic-ref",
		"refs/remotes/origin/HEAD",
		"refs/remotes/origin/main",
	);
}

/** Where the checkout stands, as a sentence names a commit. */
async function standsAt(): Promise<string> {
	return (await git(repo, "rev-parse", "HEAD")).trim().slice(0, 12);
}

/** Write `review` as the package config's review section. */
function reviewIs(review: unknown): void {
	mkdirSync(dirname(packageConfigPath()), { recursive: true });
	writeFileSync(
		packageConfigPath(),
		JSON.stringify({ version: 1, sections: { review } }),
	);
}

/**
 * Merge 438 from the checkout, answering what the tool said, or what
 * it threw where the host's merge failed.
 */
async function merged(checkout = repo): Promise<string> {
	const stub = activate();
	try {
		const answer = (await toolNamed(stub, "review_offer").execute(
			"1",
			{
				action: "merge",
				person: "Nothing to see or try.",
				change: "438",
				repo: checkout,
			},
			undefined,
			undefined,
			HEADLESS,
		)) as { content: { text: string }[] };
		return answer.content.map((part) => part.text).join("");
	} catch (error) {
		return error instanceof Error ? error.message : String(error);
	}
}

describe("a merge where the machine's config names no gate and the repository says its own", () => {
	it("runs the repository's gate, and merges the head it passes", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(PASSES);
		await originHasIt();

		const text = await merged();

		expect(merges, text).toEqual([{ expectedHead: AT }]);
		expect(text).toMatch(/^✔ quay\/world#438 merged at deadbeefcafe\./u);
		expect(text).not.toContain("No merge gate");
	});

	it("merges nothing its gate refuses", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain("its merge gate refused it (exit 1)");
	});

	it("runs it for a merge asked from a folder inside the checkout", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();
		mkdirSync(join(repo, "inside"));

		const text = await merged(join(repo, "inside"));

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain("its merge gate refused it (exit 1)");
	});

	it("reads the gate as origin's own branch holds it, never as the change's base does", async () => {
		// A stacked change's base is its author's own lower branch: read
		// from there, a change would name the gate it is held to.
		const { provider, merges } = backend({ base: "lower" });
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();
		await commitGate(PASSES);
		await originHasIt("lower");

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain("its merge gate refused it (exit 1)");
	});

	it("reads it at the change's base where the clone doesn't say which branch is origin's own", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();
		await git(repo, "symbolic-ref", "-d", "refs/remotes/origin/HEAD");

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain("its merge gate refused it (exit 1)");
	});

	it("reads the gate as origin's branch holds it, never as the checkout has changed it", async () => {
		// The change under merge is what the checkout stands on: one that
		// could rewrite its own gate would be held to nothing.
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();
		await commitGate(PASSES);

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain("its merge gate refused it (exit 1)");
	});

	it("takes the minutes the repository names, in the form a machine's entry takes them", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate({ ...PASSES, minutes: 60 });
		await originHasIt();

		await merged();

		expect(merges).toEqual([{ expectedHead: AT }]);
	});

	it("refuses minutes no gate may have, naming the file they are written in", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate({ ...PASSES, minutes: 0 });
		await originHasIt();

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain(
			`${GATE_FILE} on origin/main.minutes should be a whole number from 1 to `,
		);
	});

	it("refuses a gate file that isn't JSON, and says where it was read and as of which commit", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		mkdirSync(join(repo, ".pi"), { recursive: true });
		writeFileSync(join(repo, GATE_FILE), "{ command");
		await git(repo, "add", GATE_FILE);
		await git(repo, "commit", "-q", "-m", "say the gate, badly");
		await originHasIt();

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toBe(
			`⊘ ${GATE_FILE} on origin/main isn't JSON, so the gate it names can't be read. It is read as origin/main in ${repo}, last fetched at ${await standsAt()}, holds it: mend it on main and fetch that, then merge again. Not merged.`,
		);
	});

	it("neither reads nor runs it in a session whose commands run fenced, and says so", async () => {
		// The gate runs outside the fence, and a fenced command can write
		// the refs and objects the file is read from.
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();
		vi.stubEnv("PI_SANDBOX", "fence");

		const text = await merged();

		expect(merges, "it merged, the gate unrun").toHaveLength(1);
		expect(text).toContain(
			`No merge gate is named for ${KEY} in this machine's config, and none was read from the repository (this session's commands run in the fence sandbox, where a command may have written what the repository's gate is read from, so it is neither read nor run outside it), so none ran.`,
		);
	});

	it("refuses a gate file out of shape, naming the file and the branch to mend it on", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate({ command: 5 });
		await originHasIt();

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain(`${GATE_FILE} on origin/main`);
		expect(text).toMatch(/Not merged\.$/u);
		expect(text).not.toContain("No merge gate");
	});
});

describe("a merge where the machine's config names a gate too", () => {
	it("runs the machine's, which may name another than the repository's", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();
		reviewIs({ merge: { gates: { [KEY]: PASSES } } });

		const text = await merged();

		expect(merges, text).toEqual([{ expectedHead: AT }]);
	});
});

describe("a merge where neither names a gate", () => {
	/** That none ran, and `why` none was read from the repository. */
	const ungated = (why: string) =>
		`No merge gate is named for ${KEY} in this machine's config, and none was read from the repository (${why}), so none ran.`;

	it("says none ran, and the commit origin's branch was last fetched at, where it holds no gate file", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await originHasIt();

		const text = await merged();

		expect(merges, "it merged").toHaveLength(1);
		expect(text).toContain(
			` ${ungated(`origin/main in ${repo}, last fetched at ${await standsAt()}, holds no ${GATE_FILE}`)} `,
		);
	});

	it("reads no gate from a checkout of another repository", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();
		await git(
			repo,
			"remote",
			"set-url",
			"origin",
			"https://example.invalid/other/place.git",
		);

		const text = await merged();

		expect(merges, "it merged").toHaveLength(1);
		expect(text).toMatch(
			new RegExp(
				`none was read from the repository \\(${repo} is a checkout of \\S+, not of ${KEY}\\), so none ran\\.`,
				"u",
			),
		);
	});

	it("names the status a host refuses the merge for, and why no gate ran to earn it", async () => {
		const { provider } = backend(STATUS_WANTED);
		registerReviewProvider(provider);
		await originHasIt();

		const text = await merged();

		expect(text).toContain(
			`quay/world#438 was not merged: its host wants the status "gate-tool/ready" on ${AT.slice(0, 12)}, and no merge gate ran that might have earned it, since origin/main in ${repo}, last fetched at ${await standsAt()}, holds no ${GATE_FILE}.`,
		);
		expect(text, "a check still running reads the same").toContain(
			"Where it is a check still running, wait for it;",
		);
		expect(text, "the host's own words are kept").toContain(
			'Required status check "gate-tool/ready" is expected.',
		);
	});

	it("names what a program of the status's name would be asked, where one is on this machine", async () => {
		const { provider } = backend(STATUS_WANTED);
		registerReviewProvider(provider);
		await originHasIt();
		const bin = join(scratch, "bin");
		mkdirSync(bin);
		writeFileSync(join(bin, "gate-tool"), "#!/bin/sh\nexit 0\n");
		chmodSync(join(bin, "gate-tool"), 0o755);
		vi.stubEnv("PATH", `${bin}${delimiter}${process.env.PATH ?? ""}`);

		const text = await merged();

		expect(text).toContain(
			`A program of the status's name is on this machine: where \`gate-tool ready ${AT}\`, run in a checkout of the repository at that head, is what writes it, run that, then merge again.`,
		);
	});

	it("names no command where no program of the status's name is here", async () => {
		const { provider } = backend(STATUS_WANTED);
		registerReviewProvider(provider);
		await originHasIt();

		const text = await merged();

		expect(text).not.toContain("A program of the status's name");
		expect(text).toContain(
			`the repository names that gate in ${GATE_FILE} on its own branch`,
		);
	});

	it("names no command for a status whose first word is only a word the shell knows", async () => {
		// `test` is a builtin, and a status called test/unit names no gate.
		const { provider } = backend(statusWanted("test/unit"));
		registerReviewProvider(provider);
		await originHasIt();
		vi.stubEnv("PATH", join(scratch, "nothing-here"));

		const text = await merged();

		expect(text).toContain('its host wants the status "test/unit"');
		expect(text).not.toContain("A program of the status's name");
	});
});

describe("a merge its gate passed that the host still refuses for a status", () => {
	it("says the gate left none, and that it may be a check still running", async () => {
		const { provider } = backend(STATUS_WANTED);
		registerReviewProvider(provider);
		await commitGate(PASSES);
		await originHasIt();

		const text = await merged();

		expect(text).toContain(
			`quay/world#438 was not merged: its host wants the status "gate-tool/ready" on ${AT.slice(0, 12)}, which its merge gate \`${PASSES.command}\`, though it passed, did not leave there. Where it is a check still running, wait for it; where the gate is what writes it, running the gate by hand in ${repo} shows why it wasn't written.`,
		);
	});
});
