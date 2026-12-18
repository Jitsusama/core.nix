/**
 * A refusal says how old each mirror it read is, and that a round run
 * on another machine counts once its mirror carries it.
 *
 * On 17 December a move to ready was refused on one machine while
 * another held a council at the change's head, written five minutes
 * before: the mirror here hadn't taken it yet. The refusal named the
 * mirror as asked and nothing of its age, so it read as no council
 * anywhere, and the way through looked like a second round.
 */

import { execFile } from "node:child_process";
import {
	mkdirSync,
	readdirSync,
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
	councilFirst,
	witnessCouncilsWith,
} from "../../../../extensions/review-integration/reviewed-first.ts";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import {
	type ChangeRef,
	createRunStore,
} from "../../../../lib/core/review/index.ts";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";

const REPO = "github:Jitsusama/mycelium";
const OTHER = "github:Jitsusama/other";
const MINUTE_MS = 60_000;

const exec: Exec = async (command, args) =>
	new Promise((done) =>
		execFile(command, [...args], (error, stdout, stderr) =>
			done({
				code: error ? Number(error.code ?? 1) : 0,
				stdout: String(stdout),
				stderr: String(stderr),
			}),
		),
	);

/** A finished council in `ledger`, for `repo`, held on the range `id`. */
async function councilIn(ledger: string, repo: string, id: string) {
	const range: ChangeRef = {
		provider: "local-range",
		repo: { key: repo },
		id,
		label: id,
	};
	await createRunStore(ledger).record(range, {
		id: `council-${id}`,
		round: "council",
		startedAt: new Date().toISOString(),
		participants: [{ id: "hawk", role: "reviewer" }],
		outcomes: [{ participantId: "hawk", findingIds: [] }],
		witness: "0".repeat(40),
	});
}

/** Date every ledger file in `ledger` as written `ms` ago. */
function writtenAgo(ledger: string, ms: number) {
	const at = new Date(Date.now() - ms);
	for (const name of readdirSync(ledger))
		utimesSync(join(ledger, name), at, at);
}

describe("saying how old a mirrored ledger is", () => {
	let repo: string;
	const mirror = (node: string) => join(mirroredRunsDir(), node);
	const topic = () => ({
		repo: REPO,
		checkout: repo,
		base: "main",
		head: "topic",
	});

	beforeEach(async () => {
		rmSync(runDir(), { recursive: true, force: true });
		rmSync(mirroredRunsDir(), { recursive: true, force: true });
		witnessCouncilsWith(undefined);
		repo = await freshRepo("reviewed-first-mirror-age");
		await git(repo, "switch", "-qc", "topic");
		writeFileSync(join(repo, "one"), "one\n");
		await git(repo, "add", "one");
		await git(repo, "commit", "-qm", "one");
	});

	afterEach(() => {
		disposeRepo(repo);
		rmSync(mirroredRunsDir(), { recursive: true, force: true });
		witnessCouncilsWith(async () => true);
	});

	it("says how old the newest file of a mirror it read is", async () => {
		await councilIn(mirror("kestrel"), OTHER, "origin/main..older");
		writtenAgo(mirror("kestrel"), 3 * 60 * MINUTE_MS);
		await councilIn(mirror("kestrel"), OTHER, "origin/main..newer");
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
		await councilIn(mirror("kestrel"), OTHER, "origin/main..topic");
		writtenAgo(mirror("kestrel"), 5 * 60 * MINUTE_MS + MINUTE_MS);
		await councilIn(mirror("aardvark"), OTHER, "origin/main..topic");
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
		await councilIn(mirror("kestrel"), OTHER, "origin/main..topic");
		writtenAgo(mirror("kestrel"), -10 * MINUTE_MS);

		expect(
			await councilFirst(exec, topic(), "proposed"),
			"a file from a clock ahead of this one has no age to say",
		).toContain(
			"those mirrored from kestrel (newest file dated ahead of this machine's clock).",
		);
	});

	it("says a round run on another machine counts once its mirror carries it", async () => {
		await councilIn(mirror("kestrel"), OTHER, "origin/main..topic");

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
		await councilIn(mirror("kestrel"), OTHER, "origin/main..topic");
		const hosted: ChangeRef = {
			provider: "github",
			repo: { key: REPO },
			id: "7",
			label: "example/tools#7",
		};

		const said = await councilFirst(
			exec,
			{ ...topic(), head: "elsewhere", change: hosted, listed: async () => [] },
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
		await councilIn(mirror("kestrel"), OTHER, "origin/main..topic");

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
