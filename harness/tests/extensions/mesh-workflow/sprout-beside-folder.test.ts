/**
 * What mesh_sprout says of the folder a start on a machine beside a
 * cloud machine's session needs, before the call and where its node
 * refuses one that named none.
 *
 * Nothing of the asking session's is on that machine, so its node
 * begins a lane there only in what the start names: a zone, a
 * repository by its host, or the word for no repository. On 17
 * December 2026 a machine counted five such starts refused in a day,
 * in four sessions, each naming a machine and no folder: the folder's
 * words said it may be left out, and each refusal ended on asking
 * again with the same words, folder and machine.
 */

import { describe, expect, it } from "vitest";
import { sproutFrom } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import type { Ran } from "../../../lib/mesh/sprout.ts";
import { startSession } from "./support/mesh.ts";
import { AT_ITS_NODE, answering, said, seat } from "./support/sprout.ts";

/** How a node of 16 December 2026 refuses a start beside that names no zone. */
const NAMES_A_ZONE =
	"a sprout on skiff names a zone, a path of plain parts within its checkout, which skiff cuts a tree of its own for, so 221afaaf sprouts nothing there";

/** How a node of 17 December 2026 refuses one, which may name a repository too. */
const OR_A_REPOSITORY =
	"a sprout on skiff names a zone, a path of plain parts within its checkout, or a repository, as <host>:<owner>/<repo>, which skiff cuts a tree of its own for, so 221afaaf sprouts nothing there";

/** A node's refusal `why`, as mycelium writes one it was answered. */
const refusing = (why: string): Ran => ({
	code: 0,
	stdout: `${JSON.stringify({ Err: why })}\n`,
	stderr: "",
});

/** What the answer says to name, in the place of asking the same again. */
const NAME_ONE =
	" Don't ask again with folder left out. With a cloud machine beside this one named, folder says what the lane begins in there, since nothing of this session's is on that machine, and it is one of three: a zone, as a path within that machine's checkout, which it cuts a tree for; a repository by its host, such as github:owner/repo, where that machine cuts trees of one; or the word none, for work with no repository, which begins there in a folder of its own. To keep it on this machine, name this machine in machine with folder left out; with machine left out too, the node chooses a cloud machine.";

describe("a start on a machine beside a cloud machine's session", () => {
	it("is declared to need a folder, and which three it may be", async () => {
		const started = await startSession();
		const tool = started.tools.get("mesh_sprout") as unknown as {
			parameters: {
				properties: Record<"folder" | "machine", { description: string }>;
			};
		};
		const { folder, machine } = tool.parameters.properties;

		expect(folder.description).toContain(
			" From one naming a cloud machine beside its own, never left out, since nothing of this session's is there and a start that leaves it out is refused: the zone alone, as a path within that machine's checkout, never an absolute folder, or the word none for work with no repository, which begins there in a folder of its own. Or another repository by its host,",
		);
		expect(machine.description).toContain(
			" From a session on a cloud machine, a cloud machine beside its own is named with a folder, which says what the work begins in there.",
		);
	});

	it.each([NAMES_A_ZONE, OR_A_REPOSITORY])(
		"is told what to name where it named no folder: %s",
		async (why) => {
			const { run, args } = answering(refusing(why));

			const answer = await sproutFrom(
				{ words: "tea", machine: "skiff" },
				"/home/tern",
				"42P0R4",
				run,
				undefined,
				seat(),
			);

			expect(args).toHaveLength(1);
			expect(said(answer)).toBe(`⊘ Nothing was sprouted: ${why}.${NAME_ONE}`);
			// The node judged it before anything began, so no name goes back.
			expect(answer.details).toEqual({});
		},
	);

	it("is told so where the folder it named is blank", async () => {
		const { run } = answering(refusing(OR_A_REPOSITORY));

		const answer = await sproutFrom(
			{ words: "tea", folder: " ", machine: "skiff" },
			"/home/tern",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(said(answer)).toContain(NAME_ONE);
	});

	it("keeps the name it was asked under, whose earlier ask may have begun a lane", async () => {
		const { run } = answering(refusing(OR_A_REPOSITORY));

		const answer = await sproutFrom(
			{ words: "tea", machine: "skiff", name: "sprout-9-aaaa" },
			"/home/tern",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(said(answer)).toBe(
			`⊘ Nothing was sprouted: ${OR_A_REPOSITORY}.${NAME_ONE} This ask came under name: "sprout-9-aaaa", an earlier answer's: ask under it again only with what that earlier ask named, so a lane it began is joined and none begun twice.`,
		);
		expect(answer.details).toEqual({ name: "sprout-9-aaaa" });
	});

	// A folder named that is no zone draws the same words from the node
	// and is left as it came: the count this answers held no such start.
	it("is answered as it came where it named a folder, or no cloud machine's session asked", async () => {
		const refused = refusing(OR_A_REPOSITORY);
		const named = await sproutFrom(
			{ words: "tea", folder: "/data/src/skiff", machine: "skiff" },
			"/home/tern",
			"42P0R4",
			answering(refused).run,
			undefined,
			seat(),
		);
		const own = await sproutFrom(
			{ words: "tea", machine: "skiff" },
			"/home/tern",
			"42P0R4",
			answering(refused).run,
			undefined,
			AT_ITS_NODE,
		);

		for (const answer of [named, own]) {
			expect(said(answer)).toContain(
				`⊘ Nothing was sprouted: ${OR_A_REPOSITORY}. If you ask again, `,
			);
			expect(said(answer)).not.toContain("Don't ask again");
		}
	});

	it("is answered as it came where its node refuses it for anything else", async () => {
		const why =
			'"skiff" is no room beside tern that a sprout here may name, since no machine of that name is known here, so 221afaaf sprouts nothing there: it could be kestrel';
		const { run } = answering(refusing(why));

		const answer = await sproutFrom(
			{ words: "tea", machine: "skiff" },
			"/home/tern",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(said(answer)).toContain(
			`⊘ Nothing was sprouted: ${why}. If you ask again, `,
		);
		expect(said(answer)).not.toContain("Don't ask again");
	});
});
