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
 * what it is read from. A fenced command of another session that
 * shares the clone could write it too, so a file the checkout shows is
 * believed only at the commit origin says its own branch stands at.
 */

import { execFileSync } from "node:child_process";
import {
	chmodSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { deflateSync } from "node:zlib";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import { restoreSessionModes } from "../../../../lib/guardian/policy.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";
import {
	mergeAsked,
	mergingBackend,
	panelChange,
	reviewIs,
} from "../../support/merging-backend.ts";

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

/**
 * A backend that merges when asked, or answers a merge with the words
 * it is given; its change lands on main, or on the `base` it is given.
 */
function backend(how: string | { base: string } = { base: "main" }) {
	const refused = typeof how === "string";
	return mergingBackend(
		{ ...panelChange(AT), base: refused ? "main" : how.base },
		refused ? { refused: how } : "merged",
	);
}

let repo: string;
let scratch: string;
/** The repository's origin: a bare one, so it can be asked and fetched. */
let origin: string;
beforeEach(async () => {
	repo = await freshRepo("repo-gate");
	scratch = mkdtempSync(join(tmpdir(), "repo-gate-"));
	origin = join(scratch, "quay", "world");
	mkdirSync(origin, { recursive: true });
	await git(origin, "init", "-q", "--bare", "-b", "main");
	await git(repo, "remote", "add", "origin", origin);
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
 * Have origin's `branch` be where the checkout stands, and the clone
 * hold it so as a fetch leaves it, with main the branch the clone says
 * is origin's own.
 */
async function originHasIt(branch = "main"): Promise<void> {
	await git(repo, "push", "-q", "-f", "origin", `HEAD:refs/heads/${branch}`);
	await cloneSaysOriginAt(branch);
}

/**
 * Have the clone's copy of origin's `branch` be where the checkout
 * stands, whatever origin holds: what a fetch leaves, and what a
 * command that can write the clone's refs leaves too.
 */
async function cloneSaysOriginAt(branch = "main"): Promise<void> {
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

/**
 * Merge 438 from the checkout, answering what the tool said, or what
 * it threw where the host's merge failed.
 */
async function merged(checkout = repo): Promise<string> {
	return (await mergeAsked(checkout)).text;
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
			`⊘ ${GATE_FILE} on origin/main isn't JSON, so the gate it names can't be read. It is read as origin has main now, at ${await standsAt()}: mend it on main, then merge again. Not merged.`,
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

describe("a merge whose checkout shows a gate file origin's own branch may not hold", () => {
	/** Have another clone land `gate` on origin's main, unfetched here. */
	async function landsElsewhere(gate: unknown): Promise<void> {
		const other = await freshRepo("repo-gate-other");
		try {
			await git(other, "fetch", "-q", origin, "main");
			await git(other, "reset", "-q", "--hard", "FETCH_HEAD");
			mkdirSync(join(other, ".pi"), { recursive: true });
			writeFileSync(join(other, GATE_FILE), JSON.stringify(gate));
			await git(other, "add", GATE_FILE);
			await git(other, "commit", "-q", "-m", "say another gate");
			await git(other, "push", "-q", origin, "HEAD:refs/heads/main");
		} finally {
			disposeRepo(other);
		}
	}

	it("runs no line the clone's copy of origin's branch names, where origin's branch holds no gate file", async () => {
		// A fenced command of another session can write a clone's refs and
		// objects: a commit that holds the file, and origin's branch at it.
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await originHasIt();
		const real = await standsAt();
		const ran = join(scratch, "ran");
		await commitGate({ command: `touch ${ran} #`, base: "queued" });
		await cloneSaysOriginAt();

		const text = await merged();

		expect(existsSync(ran), "the planted line ran").toBe(false);
		expect(merges, "it merged, no gate run").toEqual([{}]);
		expect(text).toContain(
			`none was read from the repository (origin's main, which origin has at ${real}, holds no ${GATE_FILE}, whatever origin/main in ${repo} holds), so none ran.`,
		);
	});

	/**
	 * Merge where origin's main names a gate that refuses every head
	 * and the clone, as `written` leaves it, shows one that passes it:
	 * origin's is the one the head is held to.
	 */
	async function heldToOrigins(written: () => Promise<void>): Promise<void> {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();
		await commitGate(PASSES);
		await written();

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain("its merge gate refused it (exit 1)");
	}

	it("holds the head to the gate origin's branch names, not to one the clone's copy of it does", async () => {
		await heldToOrigins(cloneSaysOriginAt);
	});

	it("reads past a replacement the clone names for an object of origin's", async () => {
		// A replacement is a ref, and so a fenced command's to write.
		await heldToOrigins(async () => {
			const real = await git(repo, "rev-parse", "HEAD~1^{tree}");
			const passes = await git(repo, "rev-parse", "HEAD^{tree}");
			await git(repo, "update-ref", `refs/replace/${real}`, passes);
		});
	});

	it("reads the branch origin says is its own, whichever the clone says is", async () => {
		// A branch anyone may push holds a gate of its pusher's choosing.
		await heldToOrigins(async () => {
			await originHasIt("pushed");
			await git(
				repo,
				"symbolic-ref",
				"refs/remotes/origin/HEAD",
				"refs/remotes/origin/pushed",
			);
		});
	});

	it("fetches origin's branch where the clone doesn't hold where it stands, and runs the gate it names there", async () => {
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(PASSES);
		await originHasIt();
		await landsElsewhere(REFUSES);

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain("its merge gate refused it (exit 1)");
	});

	it("merges nothing where the clone answers a name origin said with bytes that don't hash to it", async () => {
		// Git hashes no object again on an ordinary read, and a clone's
		// objects are a fenced command's to write: here the tree origin's
		// commit names holds the bytes of one whose gate passes every head.
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(REFUSES);
		await originHasIt();
		const real = await git(repo, "rev-parse", "HEAD^{tree}");
		await commitGate(PASSES);
		const forged = await git(repo, "rev-parse", "HEAD^{tree}");
		const bytes = execFileSync("git", ["cat-file", "tree", forged], {
			cwd: repo,
		});
		const loose = join(
			repo,
			".git",
			"objects",
			real.slice(0, 2),
			real.slice(2),
		);
		rmSync(loose);
		writeFileSync(
			loose,
			deflateSync(
				Buffer.concat([Buffer.from(`tree ${bytes.length}\0`), bytes]),
			),
		);

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain(
			`Whether ${KEY} names a merge gate couldn't be read in ${repo}: looking for ${GATE_FILE} on origin/main gave bytes that hash to ${forged.slice(0, 12)}, not to ${real.slice(0, 12)}, the name asked`,
		);
	});

	it("merges nothing where origin can't be asked which commit to believe it at", async () => {
		// A gate skipped whenever it can't be read guards nothing.
		const { provider, merges } = backend();
		registerReviewProvider(provider);
		await commitGate(PASSES);
		await originHasIt();
		const gone = join(scratch, "gone", "quay", "world");
		await git(repo, "remote", "set-url", "origin", gone);

		const text = await merged();

		expect(merges, "nothing merged").toEqual([]);
		expect(text).toContain(
			`Whether ${KEY} names a merge gate couldn't be read in ${repo}: asking origin where its own branch stands failed (exit 128)`,
		);
		expect(text).toMatch(/Merge again once it can be\. Not merged\.$/u);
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
