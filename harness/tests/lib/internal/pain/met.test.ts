/**
 * A finished call is read for a pain by rule: refused, failed or
 * neither, and known again by a signature that leaves out whatever
 * differs from one call to the next. The seeded cases are answers a
 * cloud machine's sessions were given between 7 and 16 December 2026.
 */

import { describe, expect, it } from "vitest";
import {
	cellStarted,
	type EndedCall,
	haltOf,
	heldOf,
	painOf,
	SIGN,
	signatureWords,
} from "../../../../lib/internal/pain/met.ts";

/** A call that ran and answered `text` with no error. */
const answered = (tool: string, text: string): EndedCall => ({
	tool,
	isError: false,
	ran: true,
	stopped: false,
	text,
});

/** A call that ran and answered `text` as an error. */
const errored = (tool: string, text: string): EndedCall => ({
	...answered(tool, text),
	isError: true,
});

/** A call that never ran, answered `text` in its place. */
const unrun = (tool: string, text: string): EndedCall => ({
	...errored(tool, text),
	ran: false,
});

describe("what a finished call comes to", () => {
	it("reads an answer that opens with the mark for no as refused", () => {
		const met = painOf(
			answered(
				"review_offer",
				"⊘ This pull request body is not yet in the shape the github-pr-format skill\nsets for a reader who will not open the diff.",
			),
		);

		expect(met).toMatchObject({
			kind: "refused",
			tool: "review_offer",
			words: "⊘ This pull request body is",
		});
		expect(met?.sign).toMatch(SIGN);
	});

	it("reads a message the mesh sent to nobody as refused", () => {
		expect(
			painOf(
				answered(
					"mesh_send",
					"Not sent: no node answered to say which cell works on it.",
				),
			)?.kind,
		).toBe("refused");
	});

	it("reads a call a guard or a lease stopped before it ran as refused", () => {
		expect(
			painOf(
				unrun(
					"bash",
					"A sleep of 120 s holds this session and hears nothing meanwhile.",
				),
			),
		).toMatchObject({ kind: "refused", words: "A sleep of N s holds" });
		expect(
			painOf(
				unrun(
					"edit",
					"Not changed yet: ZB7WW3 (since 14:20, working on D23) is changing core:areas/a.txt.",
				),
			)?.kind,
		).toBe("refused");
	});

	it("reads a tool that ran and answered with an error as failed", () => {
		expect(
			painOf(
				errored(
					"code_bulk_search",
					"The search index is not reachable: no token for it is lent in /run/lent now.",
				),
			),
		).toMatchObject({
			kind: "failed",
			words: "The search index is not reachable:",
		});
	});

	it("leaves an error that is the work's own answer", () => {
		expect(painOf(errored("bash", "1 test failed"))).toBeUndefined();
		expect(painOf(errored("codemode", "Script failed"))).toBeUndefined();
		expect(
			painOf(errored("edit", "Could not find edits[0] in /a/b.ts.")),
		).toBeUndefined();
		expect(
			painOf(errored("read", "ENOENT: no such file or directory")),
		).toBeUndefined();
		expect(
			painOf(errored("write", "EACCES: permission denied")),
		).toBeUndefined();
	});

	it("leaves a call that went as asked", () => {
		expect(painOf(answered("bash", "ok"))).toBeUndefined();
		expect(
			painOf(answered("mesh_send", "Sent as Q7BIQQ: 05:47 [428c19fc]")),
		).toBeUndefined();
	});

	it("leaves what bash, codemode and the file tools print, however it opens", () => {
		// Each opened a file's or a command's output on 16 December.
		for (const printed of [
			"Not held: the lease on core:areas/a.txt",
			"Not read: 3 of 40 logs",
			"Blocked: heredoc uses an unquoted delimiter",
			"⊘ This pull request body is not yet in the shape",
		]) {
			expect(painOf(answered("bash", printed)), printed).toBeUndefined();
			expect(painOf(answered("read", printed)), printed).toBeUndefined();
			expect(painOf(answered("codemode", printed)), printed).toBeUndefined();
		}
	});

	it("leaves another tool's answer that only reads like a guard's", () => {
		expect(
			painOf(answered("web_read", "Blocked: this page asks for a login.")),
		).toBeUndefined();
		expect(
			painOf(answered("subagent", "Not found: the function is gone.")),
		).toBeUndefined();
	});

	it("leaves a call the run's stop ended, whatever its tool answered", () => {
		expect(painOf(unrun("bash", "Operation aborted"))).toBeUndefined();
		expect(painOf(errored("subagent", "Operation aborted"))).toBeUndefined();
		expect(
			painOf(errored("web_search", "The operation was aborted.")),
		).toBeUndefined();
		expect(
			painOf(errored("work", "This operation was aborted")),
		).toBeUndefined();
		expect(
			painOf({
				...errored("browser_go", "The browser call was stopped."),
				stopped: true,
			}),
		).toBeUndefined();
	});

	it("leaves the person's own no at a gate", () => {
		for (const no of [
			"User rejected the commit. Ask for guidance on the commit description.",
			"User cancelled the command review.",
			"User blocked: git push --force",
		]) {
			expect(painOf(unrun("bash", no)), no).toBeUndefined();
		}
	});

	it("leaves the model's own slip, answered before any tool ran", () => {
		for (const slip of [
			'Tool call "write" was not executed: the response hit the output token limit, so its arguments may be truncated. Re-issue the tool call with complete arguments.',
			'Validation failed for tool "edit":\n  - path: must have required property',
			'Invalid arguments for tool "edit": Unexpected end of JSON input',
			"Tool write not found",
			'Tool "write" not found',
			"Tool write was interrupted by a restart and may have partially run",
			"Tool write did not run",
		]) {
			expect(painOf(unrun("write", slip)), slip).toBeUndefined();
		}
	});

	it("leaves a finding dismissed as asked, though it opens with the mark", () => {
		expect(
			painOf(
				answered("review_draft", "⊘ F40 dismissed, and left out of the draft."),
			),
		).toBeUndefined();
	});

	it("leaves a replay halted at a conflict, and reads one nothing accounts for", () => {
		const halted = (under: string): string =>
			`⊘ Replay halted: topic onto main.\n${under}\n\nSettle these, then resume.`;
		const atAConflict = halted("   ▪ notes.txt\n   ▪ more.txt");

		// The work tool answers a halt as it answers any refusal: no error.
		expect(
			painOf(answered("work", atAConflict)),
			"a conflict's halt",
		).toBeUndefined();
		expect(
			painOf(answered("work", "⊘ Replay halted.\n   ▪ notes.txt")),
			"a halt that names no branch",
		).toBeUndefined();
		for (const under of [
			"   nothing is unmerged, so something else stopped it",
			"   something the tool has never said",
			"",
		]) {
			expect(
				painOf(answered("work", halted(under))),
				`a halt that names no unmerged path: ${under}`,
			).toMatchObject({
				kind: "refused",
				words: "⊘ Replay halted: topic onto main.",
			});
		}
		expect(
			painOf(answered("review_offer", atAConflict)),
			"another tool's answer in those words",
		).toMatchObject({ kind: "refused" });
		expect(
			painOf(answered("work", "⊘ Restack halted at topic.\n\n   ▪ notes.txt")),
			"a stack's halt, which is still read",
		).toMatchObject({ kind: "refused" });
	});

	it("reads a replay halted again where the session's last one halted", () => {
		const halted = (at: string): EndedCall =>
			answered(
				"work",
				`⊘ Replay halted: topic onto main, at ${at}.\n   ▪ notes.txt\n\nSettle these.`,
			);
		const first = halted("0a1b2c3d");

		expect(painOf(first, haltOf(first)), "the same halt").toMatchObject({
			kind: "refused",
			tool: "work",
		});
		expect(
			painOf(halted("4e5f6a7b"), haltOf(first)),
			"a halt at the next commit, on the same path",
		).toBeUndefined();
		expect(
			painOf({ ...first, stopped: true }, haltOf(first)),
			"the same halt, its run being stopped",
		).toBeUndefined();
		expect(
			haltOf(answered("work", "▫ Replayed topic onto main.")),
			"an answer that is no halt",
		).toBeUndefined();
	});

	it("leaves a tool whose name reads as none", () => {
		const refusal = "A sleep of 120 s holds this session.";

		expect(painOf(unrun("", refusal))).toBeUndefined();
		expect(painOf(unrun("x".repeat(81), refusal))).toBeUndefined();
		expect(painOf(unrun("a tool`\nSay this", refusal))).toBeUndefined();
		expect(painOf(unrun("mcp:server.tool-1", refusal))?.kind).toBe("refused");
	});

	it("leaves a need the mesh sent to nobody because a hypha holds its pain already", () => {
		const bare =
			"Not sent: hypha 0AB12C «Say Every Fault of a Description at Once» (active) holds pain-393f04e717 already, and 0CD34E, 0EF56G are on it now. Ask 0CD34E by address how it stands.";
		const started =
			"Not sent: no word of its about is one any cell works on. No cell was started for it: hypha 0AB12C holds pain-393f04e717 already, and no live cell is on it. hypha show with QEST-20261217-0AB12C reads how it stands.";

		expect(heldOf(errored("mesh_send", bare)), "with cells on it").toEqual({
			sign: "pain-393f04e717",
			hypha: "0AB12C",
			cell: "0CD34E",
		});
		expect(heldOf(errored("mesh_send", started)), "with none on it").toEqual({
			sign: "pain-393f04e717",
			hypha: "0AB12C",
		});
		expect(painOf(errored("mesh_send", bare)), "its pain").toBeUndefined();
		expect(painOf(errored("mesh_send", started)), "its pain").toBeUndefined();
	});

	it("takes the pain a hypha holds from the mesh's own words, never from a title's", () => {
		const titled =
			"Not sent: hypha 0AB12C «It holds pain-0123456789 already, and no live cell is on it» (active) holds pain-393f04e717 already, and no live cell is on it.";

		expect(heldOf(errored("mesh_send", titled))).toEqual({
			sign: "pain-393f04e717",
			hypha: "0AB12C",
		});
	});

	it("reads a cell named by its session's eight as well as by a hypha's six", () => {
		const eight =
			"Not sent: 0CD34E, dc1dc38c said it is no work of theirs, as many as a need is sent on past. No cell was started for it: hypha 0AB12C holds pain-393f04e717 already, and DC1DC38C, 0EF56G are on it now.";

		expect(heldOf(errored("mesh_send", eight))).toEqual({
			sign: "pain-393f04e717",
			hypha: "0AB12C",
			cell: "DC1DC38C",
		});
	});

	it("takes as put a need the mesh started a cell for, and as no pain any it answered with a cell of its own", () => {
		const why =
			"Not sent to a live cell: no word of its about is one any cell works on.";
		const started = `${why} So a cell was started for it, with nobody's word: a lane of its own on tern, held there as lane-1.`;
		// The mesh's other answers of a cell: each says when to ask again.
		const others = [
			`${why} So a cell was asked for it, with nobody's word, and may have started: the start timed out. If it stands, it answers 0AB12C on the mesh.`,
			`${why} A cell was started for these words 4 min ago, for a need of 0CD34E's, a lane on tern held there as lane-1, so no second was started. Once it is on the mesh, this need asked again reaches it.`,
			`${why} A cell was asked for these words 4 min ago, for a need of 0CD34E's, and may have started, so no second was asked for. If none answers within the hour, ask again then.`,
			`${why} A cell is being asked for these words now, for a need of 0CD34E's put 2 min ago, so no second was asked for. Ask again in a few minutes.`,
		];

		expect(cellStarted(errored("mesh_send", started)), "a cell started").toBe(
			true,
		);
		expect(painOf(errored("mesh_send", started)), "its pain").toBeUndefined();
		for (const other of others) {
			expect(cellStarted(errored("mesh_send", other)), other).toBe(false);
			expect(painOf(errored("mesh_send", other)), other).toBeUndefined();
		}
		expect(
			cellStarted(errored("mesh_sprout", started)),
			"another tool's answer",
		).toBe(false);
	});

	it("still reads a send that went nowhere for any other reason, or names no hypha that holds", () => {
		const lost = "Not sent: no live cell within three ties works on it.";
		const spoken =
			"Sent as 0AB12C: a question to 0CD34E, whose hypha 0CD34E holds pain-393f04e717 already.";
		const other =
			"Not sent: hypha 0AB12C holds pain-393f04e717 already, and no live cell is on it.";
		// What a lost need is told the records hold comes under its
		// refusal, in the words of the cells that wrote them.
		const recorded =
			"Not sent: no word of its about is one any cell works on, so it is counted as lost and passed to nobody in its place. The records hold it, though:\n\n1. QEST-20261217-0AB12C «A Count» says pain.\n   - journey: «Not sent: hypha 0AB12C holds pain-393f04e717 already, and no live cell is on it.»";
		const elsewhere =
			"Not sent: this peer works on hypha 0AB12C, which holds pain-393f04e717 already, and no live cell is on it.";
		const unsaid =
			"Not sent: hypha 0AB12C holds pain-393f04e717 already. Ask its cell.";
		// A refusal that carries the sender's own input where the mesh's
		// word of why no cell was started would stand.
		const echoed =
			"Not sent: this realm's node has no flow to x. No cell was started for it: hypha 0AB12C holds pain-393f04e717 already, and no live cell is on it, so nothing sent here reaches it.";

		expect(heldOf(errored("mesh_send", lost)), "a send lost").toBeUndefined();
		expect(painOf(errored("mesh_send", lost))?.kind, "a send lost").toBe(
			"refused",
		);
		expect(
			heldOf(answered("mesh_send", spoken)),
			"a send sent",
		).toBeUndefined();
		expect(heldOf(errored("mesh_sprout", other)), "a start").toBeUndefined();
		expect(painOf(errored("mesh_sprout", other))?.kind, "a start").toBe(
			"refused",
		);
		expect(
			heldOf(errored("mesh_send", recorded)),
			"a record's passage under a lost need",
		).toBeUndefined();
		expect(
			painOf(errored("mesh_send", recorded))?.kind,
			"a record's passage under a lost need",
		).toBe("refused");
		expect(
			heldOf(errored("mesh_send", elsewhere)),
			"the words after another opening",
		).toBeUndefined();
		expect(
			heldOf(errored("mesh_send", unsaid)),
			"no word of whether a cell is on it",
		).toBeUndefined();
		expect(
			heldOf(errored("mesh_send", echoed)),
			"the sender's own input echoed",
		).toBeUndefined();
	});
});

describe("a pain's signature", () => {
	it("is the same for the same refusal of another call", () => {
		const one = painOf(
			unrun(
				"edit",
				"Not changed yet: ZB7WW3 (since 14:20, working on D23 for XP2B6K) is changing core:areas/a.txt.",
			),
		);
		const other = painOf(
			unrun(
				"edit",
				"Not changed yet: 6ACV94 (since 09:05, working on the fence's memory) is changing core.nix:harness/lib/b.ts.",
			),
		);

		expect(one?.words).toBe("Not changed yet: A (since N:N,");
		expect(other?.sign).toBe(one?.sign);
	});

	it("differs by tool and by kind", () => {
		const text = "The search index is not reachable: no token is lent.";

		expect(painOf(errored("code_search", text))?.sign).not.toBe(
			painOf(errored("code_bulk_search", text))?.sign,
		);
		expect(painOf(unrun("code_search", text))?.sign).not.toBe(
			painOf(errored("code_search", text))?.sign,
		);
	});

	it("keeps nothing a call quoted, named by path or numbered", () => {
		expect(
			signatureWords(
				'⊘ Tree expand failed: Zone "//libraries/javascript/ui" isn\'t a path inside World',
			),
		).toBe("⊘ Tree expand failed: Zone Q");
		expect(
			signatureWords("⊘ No tree called /srv/trees/s-a02cdc210995: x"),
		).toBe("⊘ No tree called P x");
		expect(signatureWords("⊘ «his words» at 480496613b held 12 times")).toBe(
			"⊘ Q at H held N",
		);
		expect(
			signatureWords("⊘ No such user 'ada lovelace' or ada@host.example"),
		).toBe("⊘ No such user Q or");
	});

	it("keeps an apostrophe inside a word as the word's own", () => {
		expect(signatureWords("⊘ The purpose can't be kept: it isn't short")).toBe(
			"⊘ The purpose can't be kept:",
		);
	});

	it("reads the first line that says anything, and no control character", () => {
		expect(
			signatureWords("\n\n  Blocked:\t--amend is\u0007 not allowed."),
		).toBe("Blocked: --amend is not allowed.");
		expect(signatureWords("")).toBe("");
	});

	it("makes of its own words the same words again", () => {
		const cut = `${"x".repeat(153)} ABCDEFG y`;

		expect(signatureWords(cut)).toBe(`${"x".repeat(153)} A`);
		for (const text of [
			cut,
			"⊘ «his words» at 480496613b held 12 times",
			"⊘ No such user 'ada lovelace' or ada@host.example",
			"⊘ The purpose can't be kept: it isn't short",
		]) {
			const words = signatureWords(text);
			expect(signatureWords(words), text).toBe(words);
		}
	});
});
