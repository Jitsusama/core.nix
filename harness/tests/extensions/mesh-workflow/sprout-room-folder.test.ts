/**
 * What mesh_sprout says where a room's node refuses the folder a
 * session there named for a lane on its own machine.
 *
 * A room's node begins such a lane only in the folder its asker's hold
 * began in, where the room cuts its trees, or in one within it that
 * the node's account can read. A zone's path, the session's own tree
 * and the room's checkout are each refused, and the refusal ended on
 * asking again with the same folder. So the answer says the node's
 * words of what was wrong and then the ask that works: the folder
 * left out, or a room beside named with the zone.
 */

import { describe, expect, it } from "vitest";
import { sproutFrom } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import type { Ran } from "../../../lib/mesh/sprout.ts";
import { AT_ITS_NODE, answering, said, seat } from "./support/sprout.ts";

/** How a room's node ends each refusal of a folder. */
const ENDS =
	"so 221afaaf sprouts nothing there: a lane begins in a folder within its asker's tree, named with --in, or in that tree itself, with `mycelium --realm tide sprout -- WORDS`";

/** How a node of 17 December 2026 ends one, which may name a repository too. */
const ENDS_NEWER =
	"so 221afaaf sprouts nothing there: name with --in a folder within its asker's tree or a repository as <host>:<owner>/<repo>, or leave --in out for that tree itself";

/** What the node says was wrong with each folder a room's session named. */
const WRONG = [
	"/home/tern/zone/rows isn't there: No such file or directory (os error 2)",
	"/data/trees/w-17/src/zone/rows isn't there: Permission denied (os error 13)",
	"/data/src/skiff isn't within its hold's tree, /data/trees",
];

/** Each folder's refusal, as a node of either day ends it. */
const REFUSALS = [ENDS, ENDS_NEWER].flatMap((ends) =>
	WRONG.map((wrong) => [wrong, ends] as const),
);

/** A node's refusal `why`, as mycelium writes one it was answered. */
const refusing = (why: string): Ran => ({
	code: 0,
	stdout: `${JSON.stringify({ Err: why })}\n`,
	stderr: "",
});

/** What the answer says to ask in the folder's place. */
const INSTEAD =
	/ Don't ask again with this folder\. From a session on a cloud machine that names no machine, call mesh_sprout with folder left out: .* name a cloud machine beside this one in machine, with the zone as folder\.$/u;

describe("a folder a room's node refuses", () => {
	it.each(REFUSALS)(
		"says what was wrong and what to ask: %s, %s",
		async (wrong, ends) => {
			const { run } = answering(refusing(`${wrong}, ${ends}`));
			const answer = await sproutFrom(
				{ words: "tea", folder: "zone/rows" },
				"/home/tern",
				"42P0R4",
				run,
				undefined,
				seat(),
			);
			const text = said(answer);
			expect(text).toContain(
				`⊘ Nothing was sprouted: ${wrong}, so 221afaaf sprouts nothing there. Don't ask again`,
			);
			expect(text).toMatch(INSTEAD);
			// Neither mycelium's own command nor the same folder again.
			expect(text).not.toMatch(
				/--in|mycelium --realm|<host>|same words, folder/u,
			);
			expect(answer.details).toEqual({});
		},
	);

	it("says any other refusal of a room's node as it came", async () => {
		const why =
			"no session is listed in 221afaaf, so no cell is there to sprout";
		const { run } = answering(refusing(why));
		const answer = await sproutFrom(
			{ words: "tea", folder: "zone/rows" },
			"/home/tern",
			"42P0R4",
			run,
			undefined,
			seat(),
		);
		expect(said(answer)).toContain(
			`⊘ Nothing was sprouted: ${why}. If you ask again, `,
		);
		expect(said(answer)).not.toMatch(INSTEAD);
	});

	it("says it as it came where a machine was named, or no room asked", async () => {
		const refused = refusing(`${WRONG[0]}, ${ENDS}`);
		const beside = await sproutFrom(
			{ words: "tea", folder: "zone/rows", machine: "skiff" },
			"/home/tern",
			"42P0R4",
			answering(refused).run,
			undefined,
			seat(),
		);
		const own = await sproutFrom(
			{ words: "tea", folder: "zone/rows", machine: "kestrel" },
			"/home/tern",
			"42P0R4",
			answering(refused).run,
			undefined,
			AT_ITS_NODE,
		);
		for (const answer of [beside, own]) {
			expect(said(answer)).toContain(
				"a lane begins in a folder within its asker's tree, named with --in",
			);
			expect(said(answer)).toContain(
				"same words, folder, machine and tolerates",
			);
			expect(said(answer)).not.toMatch(INSTEAD);
		}
	});
});
