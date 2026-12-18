/**
 * `work record` in a tree bound for a remote its machine says is
 * public is refused, before anything is staged, for what the machine's
 * list names in the message or in the changes it would take: the same
 * reading a commit typed into a shell meets, on the road that runs no
 * command.
 */

import { rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { forgetTreeBroker } from "../../../extensions/work-integration/broker.ts";
import workIntegration from "../../../extensions/work-integration/index.ts";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../lib/core/work/index.ts";
import { homeTelling } from "../../lib/internal/workplace/made-up-list.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";
import {
	activateWith,
	HEADLESS,
	toolNamed,
} from "../support/review-extension.ts";

let repo: string;
let home: string;

beforeEach(async () => {
	forgetTreeBroker();
	repo = await freshRepo("record-public");
	await git(
		repo,
		"remote",
		"add",
		"origin",
		"git@quay.example:tideline/skiff.git",
	);
	home = homeTelling();
	vi.stubEnv("HOME", home);
	vi.stubEnv("XDG_STATE_HOME", join(repo, ".git", "state"));
});

afterEach(() => {
	forgetTreeBroker();
	vi.unstubAllEnvs();
	disposeRepo(repo);
	rmSync(home, { recursive: true, force: true });
});

/** The work tool, holding the repo as a quest's tree. */
function workTool() {
	const stub = activateWith(workIntegration);
	stub.pi.events.on(WORK_TREE_CLAIMS, (data) => {
		(data as TreeClaims).paths.push(repo);
	});
	const work = toolNamed(stub, "work");
	const ctx = { ...HEADLESS, sessionManager: { getEntries: () => [] } };
	return async (args: Record<string, unknown>) => {
		const answer = (await work.execute(
			"call",
			{ action: "record", tree: repo, ...args },
			undefined,
			undefined,
			ctx,
		)) as { content: { text: string }[]; details?: { ok?: boolean } };
		return { text: answer.content[0]?.text ?? "", ok: answer.details?.ok };
	};
}

describe("recording in a tree bound for a public remote", () => {
	it("stages nothing and commits nothing where a change holds what the list names", async () => {
		writeFileSync(
			join(repo, "notes.md"),
			"first\nsee tideline.inner.example\n",
		);
		writeFileSync(join(repo, "wharf.yml"), "steps: []\n");
		const before = await git(repo, "rev-parse", "HEAD");

		const { text, ok } = await workTool()({ subject: "docs: add the notes" });

		expect(ok).not.toBe(true);
		expect(text).toContain("- notes.md line 2, by the rule inner-host");
		expect(text).toContain("- the path wharf.yml, by the rule build-file");
		expect(text).toContain("every change in the tree was read");
		expect(await git(repo, "rev-parse", "HEAD")).toBe(before);
		expect(await git(repo, "diff", "--cached", "--name-only")).toBe("");
	});

	it("is refused for a line of its message", async () => {
		writeFileSync(join(repo, "notes.md"), "first\n");

		const { text, ok } = await workTool()({
			subject: "docs: add the notes",
			body: "They were kept at wiki.tideline.inner.example before.",
		});

		expect(ok).not.toBe(true);
		expect(text).toContain("- line 3 of the message, by the rule inner-host");
	});

	it("records the paths named where only a path left out holds what the list names", async () => {
		writeFileSync(join(repo, "notes.md"), "first\n");
		writeFileSync(join(repo, "wharf.yml"), "steps: []\n");

		const { text } = await workTool()({
			subject: "docs: add the notes",
			paths: ["notes.md"],
		});

		expect(text).toContain("Recorded 1 path");
	});

	it("records the join of a main origin holds, though main's own line is one the list names", async () => {
		await git(repo, "checkout", "-qb", "quay-work");
		writeFileSync(join(repo, "quay.md"), "the branch's own\n");
		await git(repo, "add", "-A");
		await git(repo, "commit", "-qm", "docs: add the quay");
		await git(repo, "checkout", "-q", "main");
		writeFileSync(join(repo, "notes.md"), "see tideline.inner.example\n");
		await git(repo, "add", "-A");
		await git(repo, "commit", "-qm", "docs: add the notes");
		await git(repo, "update-ref", "refs/remotes/origin/main", "main");
		await git(repo, "checkout", "-q", "quay-work");
		await git(repo, "merge", "--no-commit", "--no-ff", "main");

		const { text } = await workTool()({ subject: "chore: take main in" });

		expect(text).toContain("Recorded 1 path");
		expect(await git(repo, "rev-list", "--parents", "-1", "HEAD")).toMatch(
			/^\S+ \S+ \S+$/u,
		);
	});

	it("records as it did on a machine that tells no list", async () => {
		vi.stubEnv("HOME", join(home, "nobody"));
		writeFileSync(join(repo, "wharf.yml"), "host: tideline.inner.example\n");

		const { text } = await workTool()({ subject: "docs: add the wharf" });

		expect(text).toContain("Recorded 1 path");
	});

	it("records, saying the commit went unread, where the machine's list can't be read", async () => {
		rmSync(home, { recursive: true, force: true });
		home = homeTelling({ publicCommits: { refuse: [] } });
		vi.stubEnv("HOME", home);
		writeFileSync(join(repo, "notes.md"), "first\n");

		const { text } = await workTool()({ subject: "docs: add the notes" });

		expect(text).toContain("Recorded 1 path");
		expect(text).toContain("couldn't be read, so this commit was not read");
	});
});
