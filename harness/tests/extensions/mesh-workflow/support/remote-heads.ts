/**
 * A remote with two clones of it, for a test of what one session reads
 * of another's pushed work: `mine` stands for the session's own tree
 * and `theirs` pushes the branches other cells hold.
 *
 * The remote starts with `shared.txt`, twelve numbered lines, so two
 * branches can change one file where git joins them and where it
 * can't, and `moved.txt`, one line, for a change of main's.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { disposeRepo, freshRepo, git } from "../../../support/git-fixture.ts";

const LINES = Array.from({ length: 12 }, (_, at) => `line ${at + 1}`);

/** `shared.txt` with each of its lines `at`, counted from one, reading `text`. */
export function withLines(at: readonly number[], text: string): string {
	return `${LINES.map((line, index) => (at.includes(index + 1) ? text : line)).join("\n")}\n`;
}

/** `shared.txt` with its line `at`, counted from one, reading `text`. */
export function withLine(at: number, text: string): string {
	return withLines([at], text);
}

/** A remote and the two clones of it. */
export interface RemoteHeads {
	readonly mine: string;
	readonly theirs: string;
	/**
	 * Commit `files` in `repo` on `branch`, cut from the remote's main
	 * as it then stands, and push it over what the remote held of it;
	 * `main` itself moves the remote's.
	 */
	land(
		repo: string,
		branch: string,
		files: Record<string, string>,
	): Promise<void>;
	/** Remove all three. */
	dispose(): void;
}

/** A fresh remote with its two clones, each able to commit. */
export async function remoteHeads(): Promise<RemoteHeads> {
	const folder = mkdtempSync(join(tmpdir(), "heads-"));
	const origin = join(folder, "origin.git");
	const seed = await freshRepo("heads-seed");
	writeFileSync(join(seed, "shared.txt"), `${LINES.join("\n")}\n`);
	writeFileSync(join(seed, "moved.txt"), "as it was\n");
	await git(seed, "add", "-A");
	await git(seed, "commit", "-qm", "what both start from");
	await git(folder, "clone", "-q", "--bare", seed, origin);
	disposeRepo(seed);
	const mine = join(folder, "mine");
	const theirs = join(folder, "theirs");
	for (const clone of [mine, theirs]) {
		await git(folder, "clone", "-q", origin, clone);
		await git(clone, "config", "user.email", "test@example.com");
		await git(clone, "config", "user.name", "Test");
		await git(clone, "config", "commit.gpgsign", "false");
	}
	return {
		mine,
		theirs,
		async land(repo, branch, files) {
			await git(repo, "fetch", "-q", "origin");
			await git(repo, "checkout", "-q", "-B", branch, "origin/main");
			for (const [name, text] of Object.entries(files)) {
				writeFileSync(join(repo, name), text);
			}
			await git(repo, "add", "-A");
			await git(repo, "commit", "-qm", `change on ${branch}`);
			await git(repo, "push", "-q", "--force", "origin", branch);
		},
		dispose: () => rmSync(folder, { recursive: true, force: true }),
	};
}
