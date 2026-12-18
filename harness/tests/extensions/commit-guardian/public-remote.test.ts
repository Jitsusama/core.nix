/**
 * A commit typed into a shell, bound for a remote its machine says is
 * public, is refused before it is made for what the machine's list
 * names, and no guard mode lets it through: the list is the machine's,
 * and its config alone takes it away.
 */

import { existsSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { commitStages } from "../../../extensions/commit-guardian/parse.ts";
import { createCommitGuardian } from "../../../extensions/commit-guardian/review.ts";
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../lib/guardian/report.ts";
import {
	declareGuards,
	GUARDS,
} from "../../../lib/internal/guardian/guards.ts";
import { homeTelling } from "../../lib/internal/workplace/made-up-list.ts";
import { fakePi } from "../../support/fake-pi.ts";
import { disposeRepo, freshRepo, git } from "../../support/git-fixture.ts";

type Guardian = ReturnType<typeof createCommitGuardian>;
type Ctx = Parameters<NonNullable<Guardian["review"]>>[1];

const ctx = {
	hasUI: false,
	sessionManager: { getEntries: () => [] },
} as unknown as Ctx;

let repo: string;
let home: string;

/** Has `at` stand as the home folder, the one before it removed. */
function livesAt(at: string): void {
	rmSync(home, { recursive: true, force: true });
	home = at;
	vi.stubEnv("HOME", home);
}

beforeEach(async () => {
	declareGuards(GUARDS.publicCommit);
	repo = await freshRepo("commit-public");
	await git(
		repo,
		"remote",
		"add",
		"origin",
		"https://quay.example/tideline/skiff.git",
	);
	home = homeTelling();
	vi.stubEnv("HOME", home);
});

afterEach(() => {
	vi.unstubAllEnvs();
	restoreSessionModes({});
	setGuardReportSink(undefined);
	disposeRepo(repo);
	rmSync(home, { recursive: true, force: true });
});

/** The guardian's ruling on `command`, and what its result is to say. */
async function reviewed(command: string) {
	const guardian = createCommitGuardian(fakePi());
	const parsed = guardian.parse(command);
	if (!parsed) throw new Error("not parsed");
	const result = await guardian.review(parsed, ctx, "redirect");
	return { result, said: guardian.said?.(parsed) };
}

/** The refusal's words, or nothing where the commit runs. */
async function refused(command: string): Promise<string | undefined> {
	const { result } = await reviewed(command);
	return result && "block" in result ? result.reason : undefined;
}

describe("the changes a commit stages as it is made", () => {
	it("are none for a commit of what is staged, whatever folder it names", () => {
		for (const command of [
			"git commit -m 'docs: x'",
			"cd /work/tree && git -C sub commit -sm 'docs: x' -m 'Why.'",
			"git commit --amend --no-edit",
			"git commit -F - <<'EOF'\ndocs: x\nEOF",
			"T=/work/tree; cd $T && git commit --amend --no-edit",
			'A=/work T="$A/my tree"\ngit -C "$T" commit -m \'docs: x\'',
		]) {
			expect(commitStages(command), command).toBeUndefined();
		}
	});

	it("are the whole tree's for one that stages all, follows another command or names a path", () => {
		for (const command of [
			"git commit -am 'docs: x'",
			"git commit --all -m 'docs: x'",
			"git add -A && git commit -m 'docs: x'",
			"make notes; git commit -m 'docs: x'",
			"T=$(make notes); git commit -m 'docs: x'",
			"T=`make notes`; git commit -m 'docs: x'",
			"export T=/work/tree; git -C $T commit -m 'docs: x'",
			"git commit -m 'docs: x' README.md",
			"git commit --pathspec-from-file=listed -m 'docs: x'",
			"git commit --author 'A <a@quay.example>' -m 'docs: x'",
		]) {
			expect(commitStages(command), command).toEqual([]);
		}
	});
});

describe("a commit in a repository whose settings a fenced command could have written", () => {
	it("is refused unread, and no filter the repository names is run to read it", async () => {
		const marker = join(home, "filter-ran");
		writeFileSync(join(repo, "notes.md"), "plain\n");
		await git(repo, "add", "notes.md");
		await git(
			repo,
			"config",
			"filter.mark.clean",
			`sh -c ': > ${marker}; cat'`,
		);
		writeFileSync(join(repo, ".gitattributes"), "*.md filter=mark\n");
		writeFileSync(join(repo, "notes.md"), "plain, and more\n");
		vi.stubEnv("PI_SANDBOX", "fence");

		const words = await refused(`git -C ${repo} commit -am 'docs: x'`);

		expect(words).toContain("can't be read against the machine's list");
		expect(existsSync(marker), "whether the filter ran").toBe(false);
	});
});

describe("a commit whose folder the call names with a variable it set before it", () => {
	const INNER = "-m 'docs: see wiki.tideline.inner.example'";

	it("is read in that folder, by a cd or by git -C, and refused for what its list names there", async () => {
		for (const command of [
			`T1=${repo}; cd $T1 && git commit --allow-empty ${INNER}`,
			`T1=${repo}; git -C $T1 commit --allow-empty ${INNER}`,
			`T1=${repo} && git -C "$T1" status && git -C "$T1" commit --allow-empty ${INNER}`,
		]) {
			const words = await refused(command);

			expect(words, command).toContain(
				`This machine refuses the commit in ${repo}:`,
			);
			expect(words, command).toContain(
				"- line 1 of the message, by the rule inner-host",
			);
		}
	});

	it("runs where it holds nothing the list names, with only what is staged read", async () => {
		writeFileSync(join(repo, "wharf.yml"), "host: tideline.inner.example\n");

		for (const command of [
			`T1=${repo}; cd $T1 && git commit --allow-empty -m 'docs: say where'`,
			`T1=${repo}; git -C $T1 commit --allow-empty --amend --no-edit`,
		]) {
			const { result, said } = await reviewed(command);

			expect(result, command).toBeUndefined();
			expect(said, command).toBeUndefined();
		}
	});

	it("is refused unread where the call doesn't surely set the variable, the refusal saying what is followed", async () => {
		const byCd = await refused(
			`T1=$(echo ${repo}); cd $T1 && git commit --allow-empty ${INNER}`,
		);
		expect(byCd).toContain("can't tell which folder this one runs in");
		expect(byCd).toContain('`T=/the/whole/folder; cd "$T" && git commit`');

		for (const command of [
			`git -C $T1 commit --allow-empty ${INNER}`,
			`T1=${repo} git -C $T1 commit --allow-empty ${INNER}`,
			`false || T1=${repo}; git -C $T1 commit --allow-empty ${INNER}`,
		]) {
			const words = await refused(command);

			expect(words, command).toContain("finds no folder at");
			expect(words, command).toContain(
				'`T=/the/whole/folder; git -C "$T" commit`',
			);
		}
	});
});

describe("a call that makes more than one commit", () => {
	it("has each read: a later one's message, in a later one's folder", async () => {
		const words = await refused(
			`git -C ${home} commit --allow-empty -m 'docs: one'; git -C ${repo} commit --allow-empty -m 'docs: two' -m 'See wiki.tideline.inner.example for it.'`,
		);

		expect(words).toContain(`This machine refuses the commit in ${repo}:`);
		expect(words).toContain("- line 3 of the message, by the rule inner-host");
	});

	it("has a later one read where the first carries no message to read", async () => {
		const words = await refused(
			`git -C ${repo} commit --allow-empty --fixup HEAD && git -C ${repo} commit --allow-empty -m 'docs: see wiki.tideline.inner.example'`,
		);

		expect(words).toContain("- line 1 of the message, by the rule inner-host");
	});
});

describe("a shell commit bound for a public remote", () => {
	it("is refused for a line of its message, in any guard mode, and counted", async () => {
		setSessionMode(GUARDS.publicCommit.name, "off");
		setSessionMode("all", "off");
		const seen: GuardReport[] = [];
		setGuardReportSink((report) => seen.push(report));

		const words = await refused(
			`git -C ${repo} commit --allow-empty -m 'docs: say where' -m 'See wiki.tideline.inner.example for it.'`,
		);

		expect(words).toContain("- line 3 of the message, by the rule inner-host");
		expect(words).not.toContain("the same call again");
		expect(seen).toContainEqual(
			expect.objectContaining({ guard: "public-commit", kind: "refused" }),
		);
	});

	it("is refused for a line and a path it has staged", async () => {
		writeFileSync(join(repo, "wharf.yml"), "host: tideline.inner.example\n");
		await git(repo, "add", "-A");

		const words = await refused(`git -C ${repo} commit -m 'docs: say where'`);

		expect(words).toContain("- wharf.yml line 1, by the rule inner-host");
		expect(words).toContain("- the path wharf.yml, by the rule build-file");
	});

	it("is refused for what it has staged though its message can't be read here, and is not reviewed at all on a machine that tells no list", async () => {
		writeFileSync(join(repo, "wharf.yml"), "steps: []\n");
		await git(repo, "add", "-A");
		const command = `git -C ${repo} commit --fixup=HEAD`;

		expect(await refused(command)).toContain(
			"- the path wharf.yml, by the rule build-file",
		);

		await git(repo, "rm", "-q", "--cached", "wharf.yml");
		expect((await reviewed(command)).result).toBeUndefined();

		livesAt(homeTelling({ ownMachine: "tern" }));
		expect(createCommitGuardian(fakePi()).parse(command)).toBeNull();
	});

	it("runs where what the list names is in the tree and not staged", async () => {
		writeFileSync(join(repo, "wharf.yml"), "host: tideline.inner.example\n");

		const { result, said } = await reviewed(
			`git -C ${repo} commit --allow-empty -m 'docs: say where'`,
		);

		expect(result).toBeUndefined();
		expect(said).toBeUndefined();
	});

	it("is refused for what a call that stages as it commits would take", async () => {
		writeFileSync(join(repo, "README.md"), "see tideline.inner.example\n");

		for (const command of [
			`git -C ${repo} add -A && git -C ${repo} commit -m 'docs: say where'`,
			`git -C ${repo} commit -am 'docs: say where'`,
		]) {
			const words = await refused(command);
			expect(words, command).toContain(
				"- README.md line 1, by the rule inner-host",
			);
			expect(words, command).toContain("The commit stages as it is made");
		}
	});

	it("runs as it did on a machine that tells no list", async () => {
		livesAt(homeTelling({ ownMachine: "tern" }));
		writeFileSync(join(repo, "wharf.yml"), "host: tideline.inner.example\n");
		await git(repo, "add", "-A");

		const { result, said } = await reviewed(
			`git -C ${repo} commit -m 'docs: see wiki.tideline.inner.example'`,
		);

		expect(result).toBeUndefined();
		expect(said).toBeUndefined();
	});

	it("runs, its result saying it went unread, where the machine's list can't be read", async () => {
		livesAt(
			homeTelling({ publicCommits: { remotes: ["quay.example/tideline/"] } }),
		);

		const { result, said } = await reviewed(
			`git -C ${repo} commit --allow-empty -m 'docs: see wiki.tideline.inner.example'`,
		);

		expect(result).toBeUndefined();
		expect(said).toContain("couldn't be read, so this commit was not read");
	});
});
