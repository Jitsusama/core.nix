/**
 * A hypha written to disk as its README lists its sessions and its
 * trees, for the cases that read who still works on which hypha.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** A session as a hypha's README lists it. */
export interface Listed {
	id: string;
	started: string;
	status?: "active" | "detached";
	/** The folder it began in, where the README lists one. */
	cwd?: string;
}

/**
 * Write hypha `id` under `root`, begun 1 November, listing `sessions`
 * and `trees`.
 */
export function writeHypha(
	root: string,
	id: string,
	sessions: readonly Listed[],
	trees: readonly string[],
	status = "active",
): void {
	mkdirSync(join(root, id), { recursive: true });
	const said = sessions
		.map(
			(one) =>
				`  - id: ${one.id}\n` +
				(one.cwd === undefined ? "" : `    cwd: ${one.cwd}\n`) +
				`    started: ${one.started}\n` +
				`    status: ${one.status ?? "detached"}\n`,
		)
		.join("");
	const listed = trees
		.map(
			(path) =>
				`  - path: ${path}\n    providerId: git-worktree\n` +
				`    repoRoot: ${path}\n    origin: adopted\n`,
		)
		.join("");
	writeFileSync(
		join(root, id, "README.md"),
		`---\nid: ${id}\nkind: quest\nstatus: ${status}\npriority: active\n` +
			"rank: 1\nstarted: 2026-11-01\nupdated: 2026-11-01\n" +
			(said === "" ? "sessions: []\n" : `sessions:\n${said}`) +
			(listed === "" ? "" : `trees:\n${listed}`) +
			"---\n\n# A hypha\n\n## Summary\n\nA hypha with trees.\n",
	);
}
