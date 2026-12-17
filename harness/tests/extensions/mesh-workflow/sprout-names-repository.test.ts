/**
 * What mesh_sprout does with a folder that names a repository by its
 * host, `<host>:<owner>/<repo>`.
 *
 * A node of 17 December 2026 begins such a lane in a tree its machine
 * cuts of that repository, on the asker's machine or one beside it,
 * and refuses it where the machine declares no way to cut one. The
 * tool declares the spelling, hands the word on as it was said, and
 * says every refusal in the node's own words. A node from before it
 * takes the word for a folder and refuses that folder, so nothing
 * begins anywhere else.
 */

import { describe, expect, it } from "vitest";
import { sproutFrom } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import type { Ran } from "../../../lib/mesh/sprout.ts";
import { startSession } from "./support/mesh.ts";
import {
	AT_ITS_NODE,
	answering,
	SPROUTED,
	STARTED,
	said,
	seat,
} from "./support/sprout.ts";

const REPOSITORY = "github:owner/skiff";

/** A node's refusal `why`, as mycelium writes one it was answered. */
const refusing = (why: string): Ran => ({
	code: 0,
	stdout: `${JSON.stringify({ Err: why })}\n`,
	stderr: "",
});

/** What the tool says of naming a repository, in a refused folder's place. */
const NAME_ITS_REPOSITORY =
	" To begin it in another repository, name that repository as folder by its host, such as github:owner/repo.";

/** How a node from before it refuses the word, taken for a folder. */
const TAKEN_FOR_A_FOLDER =
	"/home/tern/github:owner/skiff isn't there: No such file or directory (os error 2), so 221afaaf sprouts nothing there: a lane begins in a folder within its asker's tree, named with --in, or in that tree itself, with `mycelium --realm tide sprout -- WORDS`";

describe("a folder that names a repository by its host", () => {
	it("is declared, with where its lane begins and where it is refused", async () => {
		const started = await startSession();
		const tool = started.tools.get("mesh_sprout") as unknown as {
			parameters: { properties: { folder: { description: string } } };
		};

		expect(tool.parameters.properties.folder.description).toContain(
			" Or another repository by its host, as <host>:<owner>/<repo>, such as github:owner/repo, with a machine or none. From a session on a cloud machine the lane begins in a tree that machine cuts of its own checkout of the repository, and is refused where it cuts none or holds no checkout of it; from any other session it begins in the checkout here, or with no repository where none here is of it.",
		);
	});

	it.each([
		["a cloud machine's session", seat(), {}, SPROUTED],
		[
			"one naming a machine beside its own",
			seat(),
			{ machine: "skiff" },
			SPROUTED,
		],
		["a session at its own node", AT_ITS_NODE, {}, STARTED],
	])(
		"goes to mycelium as it was said from %s",
		async (_who, from, more, stdout) => {
			const { run, args } = answering({ code: 0, stdout, stderr: "" });

			await sproutFrom(
				{ words: "tea", folder: REPOSITORY, ...more },
				"/home/tern",
				"42P0R4",
				run,
				undefined,
				from,
			);

			expect(args[0]).toContain(`--in=${REPOSITORY}`);
		},
	);

	it.each([
		[
			"skiff declares no way to cut a tree of a repository, so 221afaaf sprouts nothing in github.com:owner/skiff there: it could be tern, kestrel, named with --on",
			{},
		],
		[
			"skiff declares no way to cut a tree of a repository, so 221afaaf sprouts nothing in github.com:owner/skiff there: no machine a sprout here may name declares one",
			{ machine: "skiff" },
		],
		[
			"tern is being emptied, so 221afaaf sprouts nothing in a tree cut on it for github.com:owner/skiff: name a machine beside it with --on, or ask again once its session has moved",
			{},
		],
	])("is refused in its node's own words: %s", async (why, more) => {
		const { run } = answering(refusing(why));

		const answer = await sproutFrom(
			{ words: "tea", folder: REPOSITORY, ...more },
			"/home/tern",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(said(answer)).toContain(`⊘ Nothing was sprouted: ${why}. If you`);
		expect(said(answer)).not.toContain("Don't ask again with this folder");
	});

	it("begins nowhere where a node from before it takes the word for a folder", async () => {
		const { run, args } = answering(refusing(TAKEN_FOR_A_FOLDER));

		const answer = await sproutFrom(
			{ words: "tea", folder: REPOSITORY },
			"/home/tern",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(args).toHaveLength(1);
		expect(said(answer)).toContain(
			"⊘ Nothing was sprouted: /home/tern/github:owner/skiff isn't there: No such file or directory (os error 2), so 221afaaf sprouts nothing there. Don't ask again with this folder.",
		);
		// Its node took no repository's name, so it is told to name none.
		expect(said(answer)).not.toContain(NAME_ITS_REPOSITORY);
		expect(answer.details).toEqual({});
	});

	it("is named as what to ask where a node refuses a folder that names none", async () => {
		const wrong = "/data/src/skiff isn't within its hold's tree, /data/trees";
		const ends =
			"so 221afaaf sprouts nothing there: name with --in a folder within its asker's tree or a repository as <host>:<owner>/<repo>, or leave --in out for that tree itself";
		const { run } = answering(refusing(`${wrong}, ${ends}`));

		const answer = await sproutFrom(
			{ words: "tea", folder: "/data/src/skiff" },
			"/home/tern",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(said(answer)).toContain(
			`which a zone's path, a session's own tree and the machine's checkout are not.${NAME_ITS_REPOSITORY} To have a tree cut for a zone`,
		);
	});
});
