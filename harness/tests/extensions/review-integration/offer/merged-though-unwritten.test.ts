/**
 * A merge that went through and then couldn't write what follows it.
 *
 * Once the backend has merged a change, or its queue has taken it, that
 * is done and can't be taken back. What the tool writes after, letting
 * go of the attachment or noting the change as queued, used to run
 * unguarded, so a state folder that couldn't be written ended the call
 * as failed: the reader saw an error, took the change for unmerged and
 * merged again, or left a landed change for one still open. The answer
 * now says what happened to the change first, then what couldn't be
 * written and what that leaves to do.
 */

import {
	chmodSync,
	mkdirSync,
	readdirSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	clearReviewProviders,
	clearTargetBindings,
	registerReviewProvider,
} from "../../../../lib/core/review/index.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { SESSION_LANDED } from "../../../../lib/internal/session/landings.ts";
import { mergingBackend, panelChange } from "../../support/merging-backend.ts";
import {
	activate,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

/** What every merge here asks with: no merge goes through without a line for its person. */
const MERGE = {
	action: "merge",
	person: "The bar keeps its branch.",
	wrong: "none",
} as const;

const KEY = "delta:quay/world";
/** That no gate ran, as a pattern: why none was read turns on the folder asked from. */
const UNGATED = `No merge gate is named for ${KEY} in this machine's config, and none was read from the repository \\(.+\\), so none ran\\.`;

/** What undoes the merge these cases make, as its answer and its details say it. */
const UNDO =
	"revert deadbeefcafe on main, with -m 1 where it is a merge commit";

/** What a merge says of who is told of its landing, as a pattern. */
const SAID_ONCE =
	"The mesh tells the repository's network of it once, with the commit, what undoes it and what you said is known wrong\\. Write no landing line of your own: tell by address only a cell whose work one of those wrongs changes, and only that\\.";

/** A backend whose merge ends as `ending` says, keeping each merge it was asked for. */
function backend(ending: "merged" | "enqueued") {
	return mergingBackend(
		panelChange(
			"b8210c7420448a5390ca3b2d8bc65c5ceab2af0f",
			"### 🌐 Situation\n\nIt did not.\n",
		),
		ending,
	);
}

/** Root is held back by no folder's mode, so a detach can't be made to fail by one. */
const asRoot = process.getuid?.() === 0;

const shut: string[] = [];

/** Makes every folder directly under `dir` one nothing can be taken out of. */
function shutUnder(dir: string): void {
	for (const name of readdirSync(dir)) {
		chmodSync(join(dir, name), 0o555);
		shut.push(join(dir, name));
	}
}

/**
 * Merge 438, attached first where `attached` says so; `between` runs
 * once it is attached and before the merge is asked. Answers what the
 * tool said and the landings said on the bus.
 */
async function merged({
	attached = false,
	between = () => {},
} = {}): Promise<{ text: string; details: unknown; landings: unknown[] }> {
	const stub = activate();
	if (attached) {
		await toolNamed(stub, "review").execute(
			"0",
			{ action: "attach", change: "438" },
			undefined,
			undefined,
			HEADLESS,
		);
	}
	between();
	const answer = (await toolNamed(stub, "review_offer").execute(
		"1",
		{ ...MERGE, change: "438" },
		undefined,
		undefined,
		HEADLESS,
	)) as { content: { text: string }[]; details: unknown };
	return {
		text: answer.content.map((part) => part.text).join(""),
		details: answer.details,
		landings: stub.emitted
			.filter((said) => said.event === SESSION_LANDED)
			.map((said) => said.data),
	};
}

afterEach(() => {
	for (const one of shut.splice(0)) chmodSync(one, 0o755);
	rmSync(stateDir("review"), { recursive: true, force: true });
	clearReviewProviders();
	clearTargetBindings();
});

describe("a change that merged where its attachment can't be let go", () => {
	it.skipIf(asRoot)("is said merged, landed and still attached", async () => {
		const { provider, merges } = backend("merged");
		registerReviewProvider(provider);

		const { text, details, landings } = await merged({
			attached: true,
			between: () => shutUnder(join(stateDir("review"), "attached")),
		});

		expect(merges, "it merged once").toHaveLength(1);
		expect(text).toMatch(
			new RegExp(
				`^✔ quay/world#438 merged at deadbeefcafe\\. ${UNGATED} What undoes it, to tell the person with what changed: ${UNDO}\\. Whether their machine runs it yet, to tell them beside anything they could type or press: not known here, since quay/world is on a host that is never asked what their machines hold of it\\. ${SAID_ONCE} It is still attached here, since letting go of it failed \\(.*EACCES.*\\): detach it, or later calls take it for the change in play\\.$`,
				"u",
			),
		);
		expect(details).toMatchObject({
			ok: true,
			merged: true,
			detached: false,
			stillAttached: true,
			commit: "deadbeefcafe",
		});
		expect(
			landings,
			"its landing is said once on the bus all the same",
		).toEqual([
			expect.objectContaining({
				ref: "world#438",
				commit: "deadbeefcafe",
			}),
		]);
	});

	it("says nothing of an attachment where it was never attached", async () => {
		const { provider } = backend("merged");
		registerReviewProvider(provider);

		const { details } = await merged();

		expect(details).toEqual({
			ok: true,
			merged: true,
			detached: false,
			commit: "deadbeefcafe",
			undo: UNDO,
			mergeGate: "none",
		});
	});
});

describe("a change a queue took where that can't be noted", () => {
	it("is said enqueued, then that nothing here will say when it lands", async () => {
		const { provider, merges } = backend("enqueued");
		registerReviewProvider(provider);
		mkdirSync(stateDir("review"), { recursive: true });
		writeFileSync(join(stateDir("review"), "queued"), "no folder\n");

		const { text, details, landings } = await merged();

		expect(merges, "the queue took it once").toHaveLength(1);
		expect(text).toMatch(
			new RegExp(
				`^▷ quay/world#438 enqueued\\. ${UNGATED} It lands when the queue reaches it, and not at all if its checks fail, so do not prune the branch on the strength of this\\. It couldn't be noted as queued here \\(.+\\), so nothing here says when it lands: read the change to see\\.$`,
				"u",
			),
		);
		expect(details).toEqual({
			ok: true,
			merged: false,
			enqueued: true,
			noted: false,
			mergeGate: "none",
		});
		expect(landings, "nothing has landed yet").toEqual([]);
	});

	it("says nothing of its note where that was written", async () => {
		const { provider } = backend("enqueued");
		registerReviewProvider(provider);

		const { details } = await merged();

		expect(details).toEqual({
			ok: true,
			merged: false,
			enqueued: true,
			mergeGate: "none",
		});
	});
});
