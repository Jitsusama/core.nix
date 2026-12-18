/**
 * mesh_sprout's name for a start: every start goes under one, the
 * call's own or the one an earlier answer gave, so the same start asked
 * again is joined and none begun twice.
 */

import { describe, expect, it } from "vitest";
import { sproutFrom } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import {
	AT_ITS_NODE,
	answering,
	inTurn,
	SPROUTED,
	STARTED,
	said,
	seat,
	TAKES_NO_NAME,
} from "./support/sprout.ts";

describe("mesh_sprout, naming a start", () => {
	it("asks again under the name given, so a start that began is joined, not begun twice", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });
		const answer = await sproutFrom(
			{ words: "build the reef", machine: "skiff", name: " sprout-9-aaaa " },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat("never-asked"),
		);
		expect(args[0]).toContain("--once=sprout-9-aaaa");
		expect(args[0]?.join(" ")).not.toMatch(/never-asked/u);
		expect(answer.details, "given back as it was asked under").toMatchObject({
			name: "sprout-9-aaaa",
		});
	});

	// KP0L6A, 16 December: a worker's start that names no machine may be
	// placed on one beside it and answer past its asker's patience, so
	// every start goes under a name, wherever it is asked.
	it.each([
		["a worker's session names no machine", SPROUTED, seat()],
		["no worker's session asks", STARTED, AT_ITS_NODE],
	])("asks under the call's name where %s", async (_where, stdout, from) => {
		const { run, args } = answering({ code: 0, stdout, stderr: "" });

		await sproutFrom({ words: "tea" }, "/", "42P0R4", run, undefined, from);

		expect(args[0]).toContain("--once=sprout-17-4bca");
	});

	// A mycelium from before its node's own socket took a name refuses
	// one before it asks any node, so the same start asked under none
	// begins no second, and no fewer than before a call named one.
	it("asks once more under no name where this machine's mycelium takes none", async () => {
		const { run, args } = inTurn([
			{ code: 1, stdout: "", stderr: TAKES_NO_NAME },
			{ code: 0, stdout: STARTED, stderr: "" },
		]);

		const answer = await sproutFrom(
			{ words: "tea", machine: "skiff" },
			"/",
			"42P0R4",
			run,
			undefined,
			AT_ITS_NODE,
		);

		expect(args).toHaveLength(2);
		expect(args[0]).toContain("--once=sprout-17-4bca");
		expect(args[1]?.filter((arg) => arg.startsWith("--once"))).toEqual([]);
		expect(said(answer)).toMatch(/^Sprouted on skiff in /u);
	});

	// A name the call brings is one an earlier answer gave, so a start
	// under it began or may have: asked under none it would begin a second.
	it("starts nothing where the name a call brings is taken no more", async () => {
		const { run, args } = inTurn([
			{ code: 1, stdout: "", stderr: TAKES_NO_NAME },
			{ code: 0, stdout: STARTED, stderr: "" },
		]);

		const answer = await sproutFrom(
			{ words: "tea", machine: "skiff", name: "sprout-9-aaaa" },
			"/",
			"42P0R4",
			run,
			undefined,
			AT_ITS_NODE,
		);

		expect(args).toHaveLength(1);
		expect(said(answer)).toMatch(
			/^⊘ Nothing was sprouted: mycelium sprout: --once names a sprout a worker's session asks/u,
		);
		expect(answer.details).toEqual({});
	});

	// A worker's start below its own hold is answered before its lane's
	// program stands, named or not, so it is still said only to be asked.
	it("says a worker's start below its own hold was asked, under a name or none", async () => {
		const { run } = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const answer = await sproutFrom(
			{ words: "tea" },
			"/",
			"42P0R4",
			run,
			undefined,
			seat(),
		);

		expect(said(answer)).toMatch(/^Asked on skiff, held there as 221afaaf: /u);
		expect(answer.details).toEqual({
			sprouted: { held: "221afaaf", machine: "skiff" },
		});
	});

	// A name is a model's words, said on to mycelium and back into the
	// conversation, so only the shape an answer gives one in is taken.
	it.each(["sprout 9; and then", "-o", "a".repeat(65)])(
		"starts nothing under a name out of shape, as %j is",
		async (name) => {
			const { run, args } = answering({
				code: 0,
				stdout: SPROUTED,
				stderr: "",
			});
			const answer = await sproutFrom(
				{ words: "tea", machine: "skiff", name },
				"/",
				"42P0R4",
				run,
				undefined,
				seat(),
			);
			expect(args, "mycelium never asked").toEqual([]);
			expect(said(answer)).toBe(
				"⊘ Nothing was sprouted: a name is the one an earlier answer gave, of letters, digits, dots and dashes alone, so give it as it was written",
			);
		},
	);

	// What failed in mycelium's own words may still have reached the
	// node, and a fresh name on the next ask would begin a second lane.
	it("says the name a worker's start that failed was asked under, so a retry brings it", async () => {
		const { run } = answering({
			code: 1,
			stdout: "",
			stderr: "mycelium: the link dropped as it closed\n",
		});
		const answer = await sproutFrom(
			{ words: "build the reef", machine: "skiff" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);
		expect(answer.details).toEqual({ name: "sprout-17-4bca" });
		expect(said(answer)).toBe(
			'⊘ Nothing was sprouted: mycelium: the link dropped as it closed. If you ask again, call mesh_sprout with the same words, folder, machine and tolerates, and name: "sprout-17-4bca", so a lane this ask did begin is joined and none begun twice.',
		);
	});

	it.each([0, 1])(
		"says the name when the node sent a worker's ask on and heard nothing, at exit %s",
		async (code) => {
			const { run } = answering({
				code,
				stdout: JSON.stringify({
					Err: "the link to skiff dropped before it answered",
				}),
				stderr: "",
			});
			const answer = await sproutFrom(
				{ words: "build the reef", machine: "skiff" },
				"/work",
				"42P0R4",
				run,
				undefined,
				seat(),
			);
			expect(answer.details).toEqual({ mayLand: true, name: "sprout-17-4bca" });
			expect(said(answer)).toMatch(
				/^The sprout may have started; the link to skiff dropped before it answered, so ask again under its name, /u,
			);
		},
	);

	it("says the name once, and to look on the mesh, where a named start's answer can't be read", async () => {
		const { run } = answering({
			code: 0,
			stdout: "began, perhaps\n",
			stderr: "",
		});
		const answer = await sproutFrom(
			{ words: "build the reef", machine: "skiff" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);
		expect(answer.details).toEqual({ mayLand: true, name: "sprout-17-4bca" });
		expect(said(answer).match(/sprout-17-4bca/gu)).toHaveLength(1);
		expect(said(answer)).toMatch(
			/, so look for it on the mesh before asking again, since an ask under the same name would be answered the same\. /u,
		);
	});

	it("says the name to give again when a worker's start may have begun", async () => {
		const { run } = answering({
			code: null,
			stdout: "",
			stderr: "",
			timedOut: true,
		});
		const answer = await sproutFrom(
			{ words: "build the reef", machine: "skiff" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);
		expect(answer.details).toEqual({ mayLand: true, name: "sprout-17-4bca" });
		expect(said(answer)).toMatch(
			/^The sprout may have started; .*, so ask again under its name, sprout-17-4bca, which joins the lane if it began and begins no second\. To ask again, call mesh_sprout with the same words, folder, machine and tolerates, and name: "sprout-17-4bca"\.$/u,
		);
		expect(said(answer)).not.toMatch(/launcher/u);
	});
});
