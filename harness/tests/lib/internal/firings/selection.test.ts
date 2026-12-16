/**
 * A compaction, as the count of the compaction classifier judges it:
 * whether the selection was asked what to quote, and whether it had a
 * classifier to choose with. The records judged here are the ones the
 * selection itself leaves, so a name that moves there fails here.
 */

import type {
	ExtensionContext,
	SessionEntry,
} from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	CLASSIFIER_ENV,
	classifierStatus,
	resolveClassifier,
} from "../../../../extensions/compaction-selection-provider/classifier.ts";
import { selectionContributor } from "../../../../extensions/compaction-selection-provider/contribution.ts";
import { sessionStore } from "../../../../extensions/compaction-selection-provider/store.ts";
import { newContributions } from "../../../../lib/compaction/index.ts";
import { selectionFiring } from "../../../../lib/internal/firings/selection.ts";
import { tagged, user } from "../../compaction/selection/fixtures.ts";

/** A message a compaction drops, and the one it keeps from. */
const rule = user("u1", "Always sign every commit.");
const kept = user("u2", "Now write the tests.");

/** A classifier with credentials, as pi's registry lists it. */
const JEV = { provider: "typesafe", id: "jev-latest", type: "classifier" };

/** What a compaction is like, for the selection that records it. */
interface Compaction {
	/** The classifiers with credentials. */
	readonly available?: readonly object[];
	/** The session's environment. */
	readonly env?: NodeJS.ProcessEnv;
	/** Whether what the compaction drops was tagged worth quoting. */
	readonly tagged?: boolean;
	/** Whether the selection never learnt whether it has a classifier. */
	readonly unresolved?: boolean;
}

/**
 * The details of a compaction's entry, as the selection really leaves
 * them: its own contributor run over a branch, the classifier found,
 * or not, through its own lookup.
 */
async function compacted(compaction: Compaction = {}) {
	const branch: SessionEntry[] = compaction.tagged
		? [rule, tagged(rule, ["rule"]), kept]
		: [rule, kept];
	const ctx = {
		hasUI: false,
		sessionManager: {
			getBranch: () => branch,
			getSessionId: () => "s1",
			getLeafId: () => "u2",
			getEntry: (id: string) => branch.find((entry) => entry.id === id),
		},
		modelRegistry: {
			getAvailableOfType: async () => compaction.available ?? [],
			classify: async () => {
				throw new Error("no test here asks a classifier anything");
			},
		},
	} as unknown as ExtensionContext;
	const status = classifierStatus((asked) =>
		resolveClassifier(asked, compaction.env ?? {}),
	);
	if (!compaction.unresolved) await status.resolve(ctx);
	const contributions = newContributions({ firstKeptEntryId: "u2" });
	const store = sessionStore(() => undefined);
	selectionContributor(() => ctx, { store, status }).listener(contributions);
	return { summariser: "harness", contributions: contributions.records };
}

afterEach(() => {
	vi.unstubAllEnvs();
});

describe("what a compaction comes to for the classifier's count", () => {
	it("fired where the selection had a classifier, whatever it quoted", async () => {
		expect(selectionFiring(await compacted({ available: [JEV] }), {})).toEqual({
			fired: 1,
		});
		expect(
			selectionFiring(await compacted({ available: [JEV], tagged: true }), {}),
		).toEqual({ fired: 1 });
	});

	it("did not fire where it had none and quoted nothing, and keeps the selection's reason", async () => {
		expect(selectionFiring(await compacted(), {})).toEqual({
			fired: 0,
			why: "no Jev classifier has credentials",
		});
	});

	it("did not fire, and gives no reason of its own, where the selection never learnt whether it had one", async () => {
		expect(selectionFiring(await compacted({ unresolved: true }), {})).toEqual({
			fired: 0,
		});
	});

	it("holds nothing where it had none and still quoted what one chose earlier", async () => {
		expect(
			selectionFiring(await compacted({ tagged: true }), {}),
		).toBeUndefined();
		expect(
			selectionFiring(await compacted({ tagged: true, unresolved: true }), {}),
		).toBeUndefined();
	});

	it("holds nothing where the classifier is switched off on purpose", async () => {
		const off = { [CLASSIFIER_ENV]: " off " };

		expect(selectionFiring(await compacted({ env: off }), off)).toBeUndefined();
		expect(
			selectionFiring(await compacted({ env: off }), {}),
			"the same compaction, read without the setting",
		).toEqual({ fired: 0, why: `${CLASSIFIER_ENV} is off` });
	});

	it("holds nothing where excerpts are switched off", async () => {
		vi.stubEnv("PI_COMPACTION_EXCERPT_TOKENS", "0");

		expect(selectionFiring(await compacted(), {})).toBeUndefined();
		expect(
			selectionFiring(await compacted({ available: [JEV] }), {}),
		).toBeUndefined();
	});

	it("holds nothing where the selection was not asked, so left no record", () => {
		expect(
			selectionFiring({ summariser: "harness", contributions: {} }, {}),
		).toBeUndefined();
		expect(selectionFiring({}, {})).toBeUndefined();
		expect(selectionFiring(undefined, {})).toBeUndefined();
		expect(
			selectionFiring({ contributions: { selection: "not a record" } }, {}),
		).toBeUndefined();
	});
});
