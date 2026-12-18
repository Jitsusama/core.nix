/**
 * The package's skills are named through the link a room's node lays
 * its harness under, so a start on the next build names them as the
 * last one did.
 */

import {
	mkdirSync,
	mkdtempSync,
	renameSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	formatSkillsForPrompt,
	loadSkillsFromDir,
	type Skill,
} from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import { laidNames } from "../../../extensions/loadout-workflow/laid-names.ts";

const made: string[] = [];
afterEach(() => {
	for (const folder of made.splice(0)) {
		rmSync(folder, { recursive: true, force: true });
	}
});

/** A machine's store and the folder its node keeps the link in. */
function machine() {
	const root = mkdtempSync(join(tmpdir(), "laid-names-"));
	made.push(root);
	mkdirSync(join(root, "profiles"));
	const link = join(root, "profiles", "node-harness");
	return {
		root,
		link,
		/** A build of the harness in the store, holding `skills`. */
		build: (name: string, skills: readonly string[]) =>
			harnessAt(join(root, "store", name), skills),
		/** The node lays `build`: a link made anew and moved into place. */
		lay(build: string) {
			const next = `${link}.next`;
			symlinkSync(build, next);
			renameSync(next, link);
		},
	};
}

/** A harness folder at `folder` holding `skills`, each with its file. */
function harnessAt(folder: string, skills: readonly string[]) {
	mkdirSync(join(folder, "skills"), { recursive: true });
	for (const skill of skills) {
		mkdirSync(join(folder, "skills", skill));
		writeFileSync(
			join(folder, "skills", skill, "SKILL.md"),
			`---\nname: ${skill}\ndescription: What ${skill} is for.\n---\n`,
		);
	}
	return folder;
}

/** The skills of the harness at `folder`, as pi loads and names them. */
function loaded(folder: string): Skill[] {
	const { skills } = loadSkillsFromDir({
		dir: join(folder, "skills"),
		source: "path",
	});
	return skills.sort((one, other) => one.name.localeCompare(other.name));
}

const paths = (skills: readonly Skill[]) =>
	skills.map((skill) => skill.filePath);

describe("a skill of the harness a room's node laid", () => {
	it("is named through the node's link, not by its build", () => {
		const { link, build, lay } = machine();
		const first = build("aaaa-harness-1", ["planning-guide"]);
		lay(first);

		const named = laidNames(first, link)(loaded(first));

		expect(paths(named)).toEqual([
			join(link, "skills", "planning-guide", "SKILL.md"),
		]);
	});

	it("reads the same in the prompt of a start on the next build", () => {
		const { link, build, lay } = machine();
		const skills = ["planning-guide", "work-guide"];
		const first = build("aaaa-harness-1", skills);
		const next = build("bbbb-harness-2", skills);

		// What pi diffs to decide whether the section is said again.
		lay(first);
		const before = formatSkillsForPrompt(laidNames(first, link)(loaded(first)));
		lay(next);
		const after = formatSkillsForPrompt(laidNames(next, link)(loaded(next)));

		expect(before).toContain("<name>work-guide</name>");
		expect(before).not.toContain("harness-1");
		expect(after).toBe(before);
	});

	it("keeps the folder pi loaded it from, which the fence reads", () => {
		const { link, build, lay } = machine();
		const first = build("aaaa-harness-1", ["planning-guide"]);
		lay(first);

		const [named] = laidNames(first, link)(loaded(first));

		expect(named?.baseDir).toBe(join(first, "skills", "planning-guide"));
	});

	it("keeps its name while the node lays a build that lacks it", () => {
		const { link, build, lay } = machine();
		const first = build("aaaa-harness-1", ["planning-guide"]);
		lay(first);
		const names = laidNames(first, link);
		const started = names(loaded(first));

		lay(build("bbbb-harness-2", []));
		const later = names(loaded(first));

		expect(paths(started)).toEqual([
			join(link, "skills", "planning-guide", "SKILL.md"),
		]);
		expect(paths(later)).toEqual(paths(started));
	});
});

describe("a skill left named as pi loaded it", () => {
	it("is one from outside the harness", () => {
		const { root, link, build, lay } = machine();
		const first = build("aaaa-harness-1", ["planning-guide"]);
		lay(first);
		const own = loaded(harnessAt(join(root, "store", "cccc-other"), ["own"]));

		expect(laidNames(first, link)(own)).toEqual(own);
	});

	it("is every skill where no node laid a link", () => {
		const { link, build } = machine();
		const first = build("aaaa-harness-1", ["planning-guide"]);

		expect(laidNames(first, link)(loaded(first))).toEqual(loaded(first));
	});

	it("is every skill of a session that runs a tree, not a build", () => {
		const { root, link, build, lay } = machine();
		lay(build("aaaa-harness-1", ["planning-guide"]));
		const tree = harnessAt(join(root, "trees", "mine", "harness"), [
			"planning-guide",
		]);

		expect(laidNames(tree, link)(loaded(tree))).toEqual(loaded(tree));
	});

	it("is one the laid build lacks, which the link wouldn't lead to", () => {
		const { link, build, lay } = machine();
		const running = build("aaaa-harness-1", ["old-guide", "planning-guide"]);
		lay(build("bbbb-harness-2", ["planning-guide"]));

		const named = laidNames(running, link)(loaded(running));

		expect(paths(named)).toEqual([
			join(running, "skills", "old-guide", "SKILL.md"),
			join(link, "skills", "planning-guide", "SKILL.md"),
		]);
	});
});
