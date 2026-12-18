/**
 * A session says its own word of the lines the person typed in it,
 * beside the README of each hypha that lists it, as the word changes:
 * what a close on a machine that lacks its log reads in the log's
 * place.
 */

import { existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import type { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { sayOwnLineWord } from "../../../../extensions/quest-workflow/sessions/own-line-word.ts";
import { automatedText } from "../../../../lib/internal/automated.ts";
import { linesSaidPath } from "../../../../lib/internal/quest/sessions/lines-said.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

aHomeEachCase("own-line-word-");

/** The folder each case keeps its hyphae under, made and removed for it. */
const scratch = scratchFolder("own-line-word-hyphae-");

let root: string;

beforeEach(() => {
	root = scratch();
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	vi.unstubAllEnvs();
});

/**
 * A session with a hypha it made, which lists it: what the session
 * says of its word, the folder of a hypha it makes and lists itself
 * in, and what its log is given next.
 */
async function aSessionOnAHypha() {
	const { state, ctx, act } = theirSession(root, [], true);
	const id = ctx.sessionManager.getSessionId();
	/** Make a hypha titled `title`, listing the session. */
	const makes = async (title: string) => {
		const made = succeeded(await act({ action: "create", title }));
		const readme = (made.details as { path: string }).path;
		const kept = readFileSync(readme, "utf8");
		const listed = kept.replace(
			/^sessions:(?: \[\])?\n/mu,
			`sessions:\n  - id: ${id}\n    status: active\n`,
		);
		expect(listed, "the README has a sessions list").not.toBe(kept);
		writeFileSync(readme, listed);
		// A verb that writes, so the list is read anew.
		succeeded(await act({ action: "journal", note: "listed" }));
		return dirname(readme);
	};
	const dir = await makes("Calm Water");
	const logged = (role: "user" | "assistant", text: string) => {
		const message =
			role === "user"
				? { role, content: text }
				: { role, stopReason: "stop", content: [{ type: "text", text }] };
		(ctx.sessionManager as SessionManager).appendMessage({
			...message,
			timestamp: Date.now(),
		} as Parameters<SessionManager["appendMessage"]>[0]);
	};
	/** The word the hypha at `at` holds for the session, where it holds one. */
	const word = (at = dir): string | undefined => {
		if (!existsSync(linesSaidPath(at))) return undefined;
		const kept = JSON.parse(readFileSync(linesSaidPath(at), "utf8"));
		return kept.lines.find((line: { id: string }) => line.id === id)?.word;
	};
	return { state, ctx, act, dir, makes, logged, word };
}

it("says never at the end of a run of a session they typed nothing to", async () => {
	const { state, ctx, logged, word } = await aSessionOnAHypha();
	logged("user", automatedText("a peer answered", "the gate is green"));
	logged("assistant", "Noted.");

	sayOwnLineWord(state, ctx);

	expect(word()).toBe("never");
});

it("says unanswered at a line of theirs, before its run", async () => {
	const { state, ctx, word } = await aSessionOnAHypha();
	sayOwnLineWord(state, ctx);

	sayOwnLineWord(state, ctx, "unanswered");

	expect(word()).toBe("unanswered");
});

it("says answered once that line's run ended on a finished reply", async () => {
	const { state, ctx, logged, word } = await aSessionOnAHypha();
	sayOwnLineWord(state, ctx, "unanswered");
	logged("user", "mend the far gate");
	logged("assistant", "The gate is mended.");

	sayOwnLineWord(state, ctx);

	expect(word()).toBe("answered");
});

it("keeps unanswered where the run ended on no finished reply", async () => {
	const { state, ctx, logged, word } = await aSessionOnAHypha();
	sayOwnLineWord(state, ctx, "unanswered");
	logged("user", "mend the far gate");

	sayOwnLineWord(state, ctx);

	expect(word()).toBe("unanswered");
});

it("writes nothing at a run's end while its word stands", async () => {
	const { state, ctx, dir, word } = await aSessionOnAHypha();
	sayOwnLineWord(state, ctx);
	rmSync(linesSaidPath(dir));

	sayOwnLineWord(state, ctx);

	expect(word(), "a word that stands is not written again").toBeUndefined();
});

it("says its word in a hypha it comes to extend, and turns it in the one it left", async () => {
	const { state, ctx, act, dir, makes, word } = await aSessionOnAHypha();
	sayOwnLineWord(state, ctx);
	const next = await makes("Still Water");
	succeeded(await act({ action: "load", id: basename(next) }));
	expect(state.questDir, "it extends the second").toBe(next);

	sayOwnLineWord(state, ctx);
	expect(word(next), "the hypha it extends now").toBe("never");

	sayOwnLineWord(state, ctx, "unanswered");
	expect([word(dir), word(next)]).toEqual(["unanswered", "unanswered"]);
});
