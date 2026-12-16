/**
 * mesh_sprout's answer: where the new cell started and how to join it,
 * tied to the cell that asked, or why nothing started.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { sproutFrom } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import {
	callsName,
	type Ran,
	type RunProgram,
} from "../../../lib/mesh/sprout.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { TYPED_IN } from "../../support/fake-pi.ts";
import { fixture, startSession } from "./support/mesh.ts";

afterEach(() => {
	vi.unstubAllEnvs();
});

/** A runner that answers `ran` and keeps the arguments it was given. */
function answering(ran: Ran): { run: RunProgram; args: (readonly string[])[] } {
	const args: (readonly string[])[] = [];
	return {
		args,
		run: async (_program, given) => {
			args.push(given);
			return ran;
		},
	};
}

/** A runner that answers each of `rans` in turn, keeping what it was given. */
function inTurn(rans: readonly Ran[]): {
	run: RunProgram;
	args: (readonly string[])[];
} {
	const args: (readonly string[])[] = [];
	return {
		args,
		run: async (_program, given) => {
			args.push(given);
			return rans[args.length - 1] ?? { code: 1, stdout: "", stderr: "" };
		},
	};
}

const STARTED = JSON.stringify({
	Ok: {
		Started: {
			machine: "skiff",
			held: "01JHELD",
			folder: "/home/joel/src/core.nix",
			attach: ["mycelium", "attach", "01JHELD"],
		},
	},
});

/** What a worker's sprout answers: the lane's hold and its machine, no more. */
const SPROUTED = JSON.stringify({
	Ok: { Sprouted: { held: "221afaaf", machine: "skiff" } },
});

/** A session as the tool reads it: its id, and the entries of its log. */
const logged = (id: string, entries: readonly unknown[] = []) => ({
	sessionManager: { getSessionId: () => id, getEntries: () => entries },
});

/** The seat of a session the person is behind. */
const BEHIND_SEAT = { worker: false, behind: true as const };

/**
 * The seat of a session that runs strict, said with the person behind
 * it as well: no seat is read so, and a start holds to strict all the
 * same.
 */
const STRICT_SEAT = {
	worker: false,
	behind: true as const,
	strict: true as const,
};

/** What a strict session's answer ends with, where its start began or may have. */
const STRICT_LINE =
	/ This session runs strict, so the start it asked said nothing of who is behind this session: the session that start begins posts in the person's name only where their list allows, and what it would post past that it is told to tell this session\.$/u;

/** A worker's seat, which names each start it asks as `name`. */
const seat = (name = "sprout-17-4bca") => ({ worker: true, name: () => name });

/** A session at its own node, which names each start it asks the same. */
const AT_ITS_NODE = { worker: false, name: () => "sprout-17-4bca" };

/** A name a start is given where whoever calls gives none. */
const NAME = expect.stringMatching(/^sprout-\d+-[0-9a-f]{8}$/u);

/** The argument such a name goes to mycelium as. */
const ONCE = expect.stringMatching(/^--once=sprout-\d+-[0-9a-f]{8}$/u);

/** How a mycelium whose node's own socket takes no name refuses one. */
const TAKES_NO_NAME =
	"mycelium sprout: --once names a sprout a worker's session asks, which the node's own socket takes no name for\n";

/**
 * Calls the tool itself with a `mycelium` on its path that answers
 * `stdout`, and gives back what it said and the arguments mycelium got.
 * The stand-in's folder is the whole path, so where it can't be run no
 * machine's own mycelium is asked to sprout in its place.
 */
async function called(
	stdout: string,
	params: Record<string, string>,
	more: object = {},
): Promise<{ text: string; args: string[] }> {
	const bin = join(fixture.root, "sprout-bin");
	mkdirSync(bin);
	const asked = join(bin, "asked");
	writeFileSync(
		join(bin, "mycelium"),
		`#!/bin/sh\nprintf '%s\\n' "$@" > '${asked}'\nprintf '%s\\n' '${stdout}'\n`,
		{ mode: 0o755 },
	);
	vi.stubEnv("PATH", bin);
	const started = await startSession();
	const answer = await started.tools
		.get("mesh_sprout")
		?.execute("call-1", params, undefined, undefined, {
			cwd: bin,
			...logged("sprout-seat"),
			...more,
		});
	return {
		text: answer?.content.map((part) => part.text).join("") ?? "",
		args: readFileSync(asked, "utf8").trim().split("\n"),
	};
}

/** The text an answer says. */
const said = (answer: Awaited<ReturnType<typeof sproutFrom>>): string =>
	answer.content.map((part) => part.text).join("");

describe("mesh_sprout", () => {
	// K205V7, 5 December: a sprout told in prose to load an existing
	// quest left its seat asking home for a bare share by hand, which gave
	// it the quest to read only. The node's sprout has no word for a
	// quest, so the tool says which call does take one.
	it("says it takes no quest, and which call starts a session on one that exists", async () => {
		const started = await startSession();

		const words = started.tools.get("mesh_sprout")?.description;

		expect(words).toMatch(
			/takes no quest to work on: for a session on a quest that already exists, use quest spawn with that quest's id and a machine or needs/,
		);
		expect(words).toMatch(/shares the quest with that machine before/);
		expect(words).toMatch(
			/makes its own top-level quest, which records that it split from this cell; or it joins a live quest already holding the work beside whoever works there, which doesn't\./,
		);
		expect(words, "no start asks the map a tie").not.toMatch(
			/\bt(?:ie|ies|ied)\b/u,
		);
	});

	// A room's quest spawn starts nothing and its refusal sends the
	// session here, so these words must not send it back (11 December).
	it("says a session on a room sprouts all the same, naming its quest in the words", async () => {
		const started = await startSession();

		const words = started.tools.get("mesh_sprout")?.description;

		expect(words).toMatch(
			/From a cloud room, where quest spawn starts nothing, sprout all the same and name the quest in the words\./,
		);
	});

	it("says where it started, that its quest splits from here, and how to join it", async () => {
		const { run, args } = answering({ code: 0, stdout: STARTED, stderr: "" });
		const answer = await sproutFrom(
			{ words: "make the launcher faster", machine: "skiff" },
			"/home/joel/src",
			"42P0R4",
			run,
		);
		expect(args[0]).toEqual([
			"sprout",
			"-o",
			"json",
			"--on=skiff",
			"--from=42P0R4",
			ONCE,
			"--",
			"make the launcher faster",
		]);
		expect(said(answer)).toMatch(
			/Sprouted on skiff in \/home\/joel\/src\/core\.nix/u,
		);
		expect(said(answer)).toMatch(
			/A quest it makes records that it split from this cell, 42P0R4; one it joins doesn't\. It runs in no window/u,
		);
		expect(said(answer)).toMatch(/mycelium attach 01JHELD/u);
	});

	// The person asks one session for a review and it starts another
	// to make it: nobody types in the second, so the start says the
	// first's word that they are behind it.
	it("says the person is behind its session where its log holds a line of theirs", async () => {
		const ctx = logged("behind-seat-1", TYPED_IN);

		const { args } = await called(STARTED, { words: "review it" }, ctx);

		expect(args).toContain("--behind");
	});

	it("says nothing of who is behind a session nobody is behind", async () => {
		const { args } = await called(STARTED, { words: "review it" });

		expect(args).not.toContain("--behind");
	});

	// A mycelium from before the word turns its flag away and the start
	// is asked again without it: the session it starts is then held to
	// the person's list, and only this answer can say why.
	it("says where the word that the person is behind it never left", async () => {
		const { run, args } = inTurn([
			{
				code: 2,
				stdout: "",
				stderr: "error: unexpected argument '--behind' found\n",
			},
			{ code: 0, stdout: STARTED, stderr: "" },
		]);

		const answer = await sproutFrom(
			{ words: "review it" },
			"/",
			"42P0R4",
			run,
			undefined,
			BEHIND_SEAT,
		);

		expect(args, "asked with the word, then without").toHaveLength(2);
		expect(said(answer)).toMatch(/^Sprouted on skiff/u);
		expect(said(answer)).toMatch(
			/went unsaid: the session this starts posts in their name only where their list allows/u,
		);
	});

	// A strict session's start says nothing of who is behind it, and
	// only its answer can tell the session that asked.
	it("says a strict session's start said nothing of who is behind it", async () => {
		const { run, args } = answering({ code: 0, stdout: STARTED, stderr: "" });

		const answer = await sproutFrom(
			{ words: "review it" },
			"/",
			"42P0R4",
			run,
			undefined,
			STRICT_SEAT,
		);

		expect(args[0]).not.toContain("--behind");
		expect(said(answer)).toMatch(/^Sprouted on skiff/u);
		expect(said(answer)).toMatch(STRICT_LINE);
	});

	it("says the same of a strict session's start that may have begun", async () => {
		const { run } = answering({
			code: null,
			stdout: "",
			stderr: "",
			timedOut: true,
		});

		const answer = await sproutFrom(
			{ words: "review it" },
			"/",
			"42P0R4",
			run,
			undefined,
			STRICT_SEAT,
		);

		expect(answer.details).toEqual({ mayLand: true, name: NAME });
		expect(said(answer)).toMatch(/^The sprout may have started; /u);
		expect(said(answer)).toMatch(STRICT_LINE);
	});

	it("says the same of the lane a strict worker's session began", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });

		const answer = await sproutFrom(
			{ words: "review it", machine: "skiff" },
			"/work",
			"42P0R4",
			run,
			undefined,
			{ ...seat(), strict: true as const },
		);

		expect(args[0]).not.toContain("--behind");
		expect(said(answer)).toMatch(/^Sprouted on skiff/u);
		expect(said(answer)).toMatch(STRICT_LINE);
	});

	it("says a strict session's refusal bare, since nothing began", async () => {
		const { run } = answering({
			code: 1,
			stdout: `${JSON.stringify({ Err: "no machine takes it" })}\n`,
			stderr: "",
		});

		const answer = await sproutFrom(
			{ words: "review it", machine: "skiff" },
			"/",
			"42P0R4",
			run,
			undefined,
			STRICT_SEAT,
		);

		expect(said(answer)).toMatch(
			/^⊘ Nothing was sprouted: no machine takes it\. If you ask again, /u,
		);
		expect(said(answer)).not.toMatch(STRICT_LINE);
	});

	it("tells every session that a strict one's start says nothing of who is behind it", async () => {
		const started = await startSession();

		expect(started.tools.get("mesh_sprout")?.description).toContain(
			"from before the word. A strict session's start says nothing of who is behind it, whoever is; the answer to a start that began, or may have, says that too.",
		);
	});

	it("ties nothing from a session off the mesh", async () => {
		const { run, args } = answering({ code: 0, stdout: STARTED, stderr: "" });
		const answer = await sproutFrom({ words: "tea" }, "/", undefined, run);
		expect(
			args[0]?.some((arg) => arg.startsWith("--from")),
			`no argument ties it to a session: ${JSON.stringify(args[0])}`,
		).toBe(false);
		expect(said(answer)).not.toMatch(/tie|this cell/u);
	});

	// A seat on a machine a worker's account runs asks through a client
	// that takes its words, a folder, a machine and a start's name alone:
	// asked with the cell it comes from, it refused every sprout whole.
	it("asks as a worker's session may, under a name, and says the lane it began", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });
		const answer = await sproutFrom(
			{ words: "build the reef", folder: "areas/reef", machine: "skiff" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);
		expect(args[0]).toEqual([
			"sprout",
			"-o",
			"json",
			"--in=areas/reef",
			"--on=skiff",
			"--once=sprout-17-4bca",
			"--",
			"build the reef",
		]);
		expect(said(answer)).toBe(
			"Sprouted on skiff, held there as 221afaaf: a lane of its own starts on the work, begun from this session's cell as its node has it. It runs in no window, and nothing here opens it: it is reached over the mesh once it joins, like any peer. Its address is not in this answer: where the node sends it, a finding that opens with the address comes to this session once the new session stands. Where the person asked for this start, tell them in this reply that its address follows, and say it to them in the reply that reads that finding.",
		);
		expect(answer.details).toEqual({
			sprouted: { machine: "skiff", held: "221afaaf" },
			name: "sprout-17-4bca",
		});
	});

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
			'⊘ Nothing was sprouted: mycelium: the link dropped as it closed. If you ask again, call mesh_sprout with the same words, folder and machine, and name: "sprout-17-4bca", so a lane this ask did begin is joined and none begun twice.',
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

	// An older node may answer a worker's seat as it answers a start: no
	// cell was named to tie to, and the seat has no launcher.
	it("claims no tie and names no launcher when a worker's seat is answered as a start is", async () => {
		const { run } = answering({ code: 0, stdout: STARTED, stderr: "" });
		const answer = await sproutFrom(
			{ words: "tea" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);
		expect(said(answer)).toBe(
			"Sprouted on skiff in /home/joel/src/core.nix: a session of its own makes its quest, or joins a live one already holding the work, and starts on it. Its address is not in this answer: where the node sends it, a finding that opens with the address comes to this session once the new session stands. Where the person asked for this start, tell them in this reply that its address follows, and say it to them in the reply that reads that finding. It runs in no window; join it from a terminal with: mycelium attach 01JHELD",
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
			/^The sprout may have started; .*, so ask again under its name, sprout-17-4bca, which joins the lane if it began and begins no second\. To ask again, call mesh_sprout with the same words, folder and machine, and name: "sprout-17-4bca"\.$/u,
		);
		expect(said(answer)).not.toMatch(/launcher/u);
	});

	it("names a start below a worker's own hold, and ties none itself", async () => {
		const { run, args } = answering({ code: 0, stdout: SPROUTED, stderr: "" });
		const answer = await sproutFrom(
			{ words: "tea" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);
		expect(args[0]).toEqual([
			"sprout",
			"-o",
			"json",
			"--once=sprout-17-4bca",
			"--",
			"tea",
		]);
		expect(answer.details).toEqual({
			sprouted: { machine: "skiff", held: "221afaaf" },
		});
	});

	// A node answers a start below a worker's own hold before the lane's
	// program has stood: one that exited in the second it was asked was
	// said to have started on the work, and only a finding a minute on
	// said otherwise.
	it("says a start below a worker's own hold was asked, not that it runs", async () => {
		const { run } = answering({ code: 0, stdout: SPROUTED, stderr: "" });
		const answer = await sproutFrom(
			{ words: "tea", folder: "areas/reef" },
			"/work",
			"42P0R4",
			run,
			undefined,
			seat(),
		);
		expect(said(answer)).toBe(
			"Asked on skiff, held there as 221afaaf: its node took the ask to begin a lane of its own from this session's cell, and answered before the lane's program stood, so this says it was asked, not that it runs. The node tells this session in a finding if it ends at once. It runs in no window, and nothing here opens it: it is reached over the mesh once it joins, like any peer. Its address is not in this answer: where the node sends it, a finding that opens with the address comes to this session once the new session stands. Where the person asked for this start, tell them in this reply that its address follows, and say it to them in the reply that reads that finding.",
		);
	});

	// The tool itself, since what decides how it asks is the session's
	// own environment: a node reached through the worker socket.
	it("asks as a worker's session where its node is reached through the worker socket", async () => {
		// A path nothing listens at, so the case asks no node of the
		// machine that runs it who is behind the session.
		vi.stubEnv(
			WORKER_SOCKET_VARIABLE,
			join(tmpdir(), "no-node", "worker.sock"),
		);

		const { text, args } = await called(SPROUTED, {
			words: "build the reef",
			folder: "areas/reef",
			machine: "skiff",
		});

		expect(args.slice(0, 5)).toEqual([
			"sprout",
			"-o",
			"json",
			"--in=areas/reef",
			"--on=skiff",
		]);
		expect(args[5]).toBe(`--once=${callsName("sprout-seat", "call-1")}`);
		expect(args.slice(6)).toEqual(["--", "build the reef"]);
		expect(text).toMatch(/^Sprouted on skiff, held there as 221afaaf: /u);
	});

	it("asks as a session at its own node where no worker socket is named", async () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, "");

		const { text, args } = await called(STARTED, {
			words: "build the reef",
			machine: "skiff",
		});

		expect(args.filter((arg) => arg.startsWith("--once"))).toEqual([
			`--once=${callsName("sprout-seat", "call-1")}`,
		]);
		expect(args.filter((arg) => arg.startsWith("--from="))).toHaveLength(1);
		expect(text).toMatch(/^Sprouted on skiff in /u);
	});

	it("says what its name is for where a conversation reads the tool", async () => {
		const started = await startSession();

		const tool = started.tools.get("mesh_sprout") as
			| {
					parameters?: {
						properties?: Record<string, { description?: string }>;
					};
			  }
			| undefined;

		expect(tool?.parameters?.properties?.name?.description).toMatch(
			/the name an earlier answer said to ask again under/u,
		);
	});

	// A node weighs how new a machine's kit is only for work that needs
	// a cloud machine, so a start naming no machine says the need.
	it("asks for a cloud machine where it names no machine, at the person's own node", async () => {
		const { run, args } = answering({ code: 0, stdout: STARTED, stderr: "" });
		const answer = await sproutFrom({ words: "tea" }, "/", "42P0R4", run);
		expect(args).toEqual([
			[
				"sprout",
				"-o",
				"json",
				"--from=42P0R4",
				ONCE,
				"--need=cloud",
				"--",
				"tea",
			],
		]);
		expect(said(answer)).not.toMatch(/cloud/u);
	});

	it("asks again as plain work where no cloud machine takes it, and says the node's line whole", async () => {
		const nowhere =
			"nowhere: osprey isn't a cloud machine; and no provider offers a machine";
		const answers: Ran[] = [
			{ code: 1, stdout: `${JSON.stringify({ Err: nowhere })}\n`, stderr: "" },
			{ code: 0, stdout: STARTED, stderr: "" },
		];
		const args: (readonly string[])[] = [];
		const run: RunProgram = async (_program, given) => {
			args.push(given);
			return answers[args.length - 1] ?? { code: 1, stdout: "", stderr: "" };
		};
		const answer = await sproutFrom(
			{ words: "tea" },
			"/",
			"42P0R4",
			run,
			undefined,
			// The node refused the first under its name, and may answer an
			// ask under that name the same, so the second goes under its own.
			{ worker: false, name: (ask) => `sprout-17-${ask ? "4bcb" : "4bca"}` },
		);
		expect(args).toEqual([
			[
				"sprout",
				"-o",
				"json",
				"--from=42P0R4",
				"--once=sprout-17-4bca",
				"--need=cloud",
				"--",
				"tea",
			],
			[
				"sprout",
				"-o",
				"json",
				"--from=42P0R4",
				"--once=sprout-17-4bcb",
				"--",
				"tea",
			],
		]);
		expect(said(answer)).toMatch(/^Sprouted on skiff in /u);
		expect(said(answer)).toContain(
			`No cloud machine took it (${nowhere}), so it starts as plain work on skiff.`,
		);
	});

	// Council 000025, B: any failure that might not have started was
	// asked again, so a mycelium that failed in words of its own, or
	// answered what this harness can't read, was run twice and its second
	// failure said as no cloud machine taking it.
	it.each<[string, Ran]>([
		[
			"in mycelium's own words",
			{ code: 1, stdout: "", stderr: "mycelium: no node answers here\n" },
		],
		[
			"with an answer this harness can't read",
			{ code: 1, stdout: '{"Ok":7}\n', stderr: "" },
		],
	])(
		"asks once where the ask for a cloud machine failed %s, which no node ruled",
		async (_how, ran) => {
			const { run, args } = answering(ran);
			const answer = await sproutFrom({ words: "tea" }, "/", "42P0R4", run);
			expect(args).toHaveLength(1);
			expect(said(answer)).toMatch(/^⊘ Nothing was sprouted: /u);
			expect(said(answer)).not.toMatch(/cloud machine/u);
		},
	);

	it("asks again as plain work where this mycelium takes no need on a sprout, and says that", async () => {
		const usage =
			"error: unexpected argument '--need' found\n\nUsage: mycelium sprout [OPTIONS] [WORDS]...\n\nFor more information, try '--help'.\n";
		const { run, args } = inTurn([
			{ code: 2, stdout: "", stderr: usage },
			{ code: 0, stdout: STARTED, stderr: "" },
		]);
		const answer = await sproutFrom({ words: "tea" }, "/", "42P0R4", run);
		expect(args.map((given) => given.includes("--need=cloud"))).toEqual([
			true,
			false,
		]);
		expect(said(answer)).toContain(
			"This machine's mycelium takes no need on a sprout, so it was asked as plain work and starts on skiff.",
		);
		expect(said(answer)).not.toMatch(/No cloud machine took it/u);
	});

	it("says both reasons where neither ask starts it", async () => {
		const nowhere = "nowhere: no provider offers a machine";
		const full = "nowhere: no seat is free on osprey";
		const refusing = (why: string): Ran => ({
			code: 1,
			stdout: `${JSON.stringify({ Err: why })}\n`,
			stderr: "",
		});
		const { run, args } = inTurn([refusing(nowhere), refusing(full)]);
		const answer = await sproutFrom({ words: "tea" }, "/", "42P0R4", run);
		expect(args).toHaveLength(2);
		expect(said(answer)).toContain(
			`⊘ Nothing was sprouted: ${full}. Asked first for a cloud machine, the node said: ${nowhere}. If you ask again, `,
		);
	});

	it("asks once where the ask for a cloud machine may have started", async () => {
		const { run, args } = answering({
			code: null,
			stdout: "",
			stderr: "",
			timedOut: true,
		});
		const answer = await sproutFrom({ words: "tea" }, "/", "42P0R4", run);
		expect(args).toHaveLength(1);
		expect(answer.details).toEqual({ mayLand: true, name: NAME });
	});

	it("names no need where a machine is named, or from a worker's seat", async () => {
		const named = answering({ code: 0, stdout: STARTED, stderr: "" });
		await sproutFrom(
			{ words: "tea", machine: "skiff" },
			"/",
			"42P0R4",
			named.run,
		);
		const worker = answering({ code: 0, stdout: SPROUTED, stderr: "" });
		await sproutFrom(
			{ words: "tea" },
			"/",
			"42P0R4",
			worker.run,
			undefined,
			seat(),
		);
		expect(
			[...named.args, ...worker.args]
				.flat()
				.filter((arg) => arg.startsWith("--need")),
		).toEqual([]);
	});

	it("says why nothing was sprouted, in mycelium's words", async () => {
		const { run } = answering({
			code: 1,
			stdout: "",
			stderr: "mycelium sprout: that machine has no such folder\n",
		});
		const answer = await sproutFrom(
			{ words: "tea", folder: "~/src/gone" },
			"/",
			"42P0R4",
			run,
		);
		expect(said(answer)).toContain(
			"⊘ Nothing was sprouted: mycelium sprout: that machine has no such folder. If you ask again, ",
		);
	});

	it("says a start that ran out of time may still land", async () => {
		const { run } = answering({
			code: null,
			stdout: "",
			stderr: "",
			timedOut: true,
		});
		const answer = await sproutFrom({ words: "tea" }, "/", "42P0R4", run);
		expect(answer.details).toEqual({ mayLand: true, name: NAME });
		expect(said(answer)).toMatch(
			/^The sprout may have started; .*, so ask again under its name, sprout-\d+-[0-9a-f]{8}, which joins the start if it began and begins no second\. To ask again, call mesh_sprout with the same words, folder and machine, and name: "sprout-\d+-[0-9a-f]{8}"\.$/u,
		);
		expect(said(answer)).not.toMatch(/Nothing was sprouted/u);
	});
});
