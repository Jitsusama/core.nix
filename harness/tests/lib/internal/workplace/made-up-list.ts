/**
 * A made-up list for commits bound for a public remote, as a machine's
 * config would tell one, and a home folder whose own config tells it.
 */

import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { settledPublicCommits } from "../../../../lib/internal/workplace/public-commits.ts";

/** The list: one owner's repositories and one repository are public. */
export const MADE_UP_LIST = {
	remotes: ["quay.example/tideline/", "quay.example/reef/tern"],
	refuse: [
		{
			rule: "inner-host",
			text: "(^|[^a-z0-9-])([a-z0-9-]+\\.)*tideline\\.inner\\.example([^a-z0-9-]|$)",
			anyCase: true,
		},
		{ rule: "build-file", path: "(^|/)wharf\\.yml$" },
		{ rule: "archive", path: "\\.(zip|tgz)$", anyCase: true },
	],
};

/**
 * The list with a weighed rule beside its rules: a word naming a key,
 * then a value of ten characters or more, refused where the value is
 * as mixed as a key is and passed where it is letters alone.
 */
export const WEIGHED_LIST = {
	...MADE_UP_LIST,
	weighed: [
		{
			rule: "keyed-value",
			text: "(?:key|token)\\s*[:=]\\s*[\"']?([\\w.=-]{10,})",
			entropy: 3.5,
			unless: "^[a-z_.-]+$",
			anyCase: true,
		},
	],
};

/** What a config settles whose `workplace` section is `section`. */
export function settledSection(section: Record<string, unknown>) {
	return settledPublicCommits({
		ok: true,
		path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
		config: { version: 1, sections: { workplace: section } },
	});
}

/** What a config settles whose `workplace.publicCommits` is `list`. */
export function settledList(list: unknown) {
	return settledSection({ publicCommits: list });
}

/**
 * A fresh home folder whose own config holds `section` as its
 * workplace: the made-up list, unless a case says another.
 */
export function homeTelling(
	section: Record<string, unknown> = { publicCommits: MADE_UP_LIST },
): string {
	const home = mkdtempSync(join(tmpdir(), "public-commits-home-"));
	const folder = join(home, ".config", "pi", "agentic-harness.pi");
	mkdirSync(folder, { recursive: true });
	writeFileSync(
		join(folder, "config.json"),
		JSON.stringify({ sections: { workplace: section } }),
	);
	return home;
}
