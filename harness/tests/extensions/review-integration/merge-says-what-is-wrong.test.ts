/**
 * A merge says what is known wrong with what it lands, or that nothing
 * is, and is refused without it.
 *
 * The mesh tells a repository's network of each merge by itself, and
 * the note named nothing a peer acts on, so each writer wrote a second
 * line by hand with the commit, what undoes it and what is known
 * wrong: 330 of them beside 361 notes on one machine in under seven
 * hours of 18 December 2026, to 1,114 addresses. The merge is asked
 * for it instead, as it is asked for its line for the person, and the
 * landing carries it for the note to say once.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { queuedHere } from "../../../extensions/review-integration/queued.ts";
import {
	LANDING_SAID_ONCE,
	MERGE_NEEDS_WRONG,
} from "../../../extensions/review-integration/tools/offer-merge.ts";
import {
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../lib/core/review/index.ts";
import { SESSION_LANDED } from "../../../lib/internal/session/landings.ts";
import { mergingBackend, panelChange } from "../support/merging-backend.ts";
import { activate, HEADLESS, toolNamed } from "../support/review-extension.ts";

/** A merge's line for its person, which every merge here gives. */
const A_LINE = { person: "The bar keeps its branch." } as const;

/** A backend whose merge ends as `ending` says, keeping each merge it was asked for. */
function backend(ending: "merged" | "enqueued") {
	return mergingBackend(
		panelChange("b8210c7420448a5390ca3b2d8bc65c5ceab2af0f"),
		ending,
	);
}

/** Merge 438 with `asked`: what the tool said, and the landings said on the bus. */
async function merged(
	asked: Record<string, unknown>,
): Promise<{ text: string; landings: unknown[] }> {
	const stub = activate();
	const answer = (await toolNamed(stub, "review_offer").execute(
		"1",
		{ action: "merge", change: "438", ...asked },
		undefined,
		undefined,
		HEADLESS,
	)) as { content: { text: string }[] };
	return {
		text: answer.content.map((part) => part.text).join(""),
		landings: stub.emitted
			.filter((said) => said.event === SESSION_LANDED)
			.map((said) => said.data),
	};
}

let root = "";

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "merge-wrong-"));
	vi.stubEnv("XDG_STATE_HOME", root);
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
	clearReviewProviders();
	clearTargetBindings();
});

describe("a merge asked with nothing said of what is known wrong", () => {
	it.each([
		["none given", {}],
		["a blank one", { wrong: "  \n" }],
	])("is refused with %s, and merges nothing", async (_name, asked) => {
		const { provider, merges } = backend("merged");
		registerReviewProvider(provider);

		const { text, landings } = await merged({ ...A_LINE, ...asked });

		expect(text).toContain(MERGE_NEEDS_WRONG);
		expect(merges, "nothing was asked of the host").toHaveLength(0);
		expect(landings).toEqual([]);
	});

	// The line for the person is asked first: a session that gives
	// neither is told of both in turn, each with the words that pass.
	it("is told of its line for the person first, where it gives neither", async () => {
		const { provider } = backend("merged");
		registerReviewProvider(provider);

		const { text } = await merged({});

		expect(text).not.toContain(MERGE_NEEDS_WRONG);
	});

	it("names the one word that passes where nothing is known wrong", () => {
		expect(MERGE_NEEDS_WRONG).toContain("the one word none");
	});
});

describe("a merge that says what is known wrong", () => {
	it("carries it with the landing, in one line", async () => {
		const { provider } = backend("merged");
		registerReviewProvider(provider);

		const { landings } = await merged({
			...A_LINE,
			wrong: "No machine ran it;\na killed daemon loses its count.",
		});

		expect(landings).toEqual([
			expect.objectContaining({
				wrong: "No machine ran it; a killed daemon loses its count",
			}),
		]);
	});

	it("carries the one word where it says nothing is", async () => {
		const { provider, merges } = backend("merged");
		registerReviewProvider(provider);

		const { landings } = await merged({ ...A_LINE, wrong: "None." });

		expect(merges).toHaveLength(1);
		expect(landings).toEqual([expect.objectContaining({ wrong: "none" })]);
	});

	// A session's terms told it to write a landing line, so the answer
	// says the landing is said already and what is left to tell.
	it("says the repository's network is told once, so no line is written by hand", async () => {
		const { provider } = backend("merged");
		registerReviewProvider(provider);

		const { text } = await merged({ ...A_LINE, wrong: "no machine ran it" });

		expect(text).toContain(LANDING_SAID_ONCE);
		expect(LANDING_SAID_ONCE).toContain("Write no landing line of your own");
	});

	it("keeps it with a change the queue has only accepted, to say when it lands", async () => {
		const { provider } = backend("enqueued");
		registerReviewProvider(provider);

		const { landings } = await merged({
			...A_LINE,
			wrong: "no machine ran it",
		});

		expect(landings).toEqual([]);
		expect(queuedHere()).toEqual([
			expect.objectContaining({ wrong: "no machine ran it" }),
		]);
	});
});

// Another merges a handed change, and its loop copies only the lines
// it knows from the description, so nothing here asks a handed line
// for what that road would drop.
describe("a merge handed to whoever merges the change", () => {
	it("is not held to saying what is known wrong", async () => {
		const { provider } = backend("merged");
		registerReviewProvider(provider);

		const { text } = await merged({ ...A_LINE, handed: true });

		expect(text).not.toContain(MERGE_NEEDS_WRONG);
	});
});
