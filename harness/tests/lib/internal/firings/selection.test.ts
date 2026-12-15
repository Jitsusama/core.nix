/**
 * A compaction, as the count of the compaction classifier judges it:
 * whether the selection was asked what to quote, and whether it had a
 * classifier to choose with.
 */

import { describe, expect, it } from "vitest";
import {
	CLASSIFIER,
	selectionFiring,
} from "../../../../lib/internal/firings/selection.ts";

/** A compaction entry's details, the selection's record as given. */
const details = (selection?: unknown) => ({
	summariser: "harness",
	contributions: selection === undefined ? {} : { selection },
});

describe("what a compaction comes to for the classifier's count", () => {
	it("fired where the selection's record names its classifier", () => {
		expect(
			selectionFiring(
				details({ label: "anthropic/jev-1", candidates: 12, chosen: 4 }),
				{},
			),
		).toEqual({ fired: 1 });
	});

	it("fired where it named one and found nothing worth quoting", () => {
		expect(
			selectionFiring(
				details({
					label: "anthropic/jev-1",
					candidates: 0,
					chosen: 0,
					nothingQuoted: "nothing dropped was tagged worth quoting",
				}),
				{},
			),
		).toEqual({ fired: 1 });
	});

	it("did not fire where the record says why it had none", () => {
		expect(
			selectionFiring(
				details({
					unavailable: "no Jev classifier has credentials",
					candidates: 0,
					chosen: 0,
				}),
				{},
			),
		).toEqual({ fired: 0, why: "no Jev classifier has credentials" });
	});

	it("did not fire where no classifier was asked for", () => {
		expect(
			selectionFiring(details({ unresolved: true, candidates: 0 }), {}),
		).toEqual({
			fired: 0,
			why: "no classifier was asked for before the compaction",
		});
	});

	it("fired where what a classifier chose earlier was still quoted", () => {
		expect(
			selectionFiring(
				details({
					unavailable: "no Jev classifier has credentials",
					candidates: 5,
					chosen: 2,
				}),
				{},
			),
		).toEqual({ fired: 1 });
	});

	it("holds nothing where the classifier is switched off on purpose", () => {
		expect(
			selectionFiring(
				details({ unavailable: "PI_COMPACTION_CLASSIFIER is off" }),
				{ PI_COMPACTION_CLASSIFIER: " off " },
			),
		).toBeUndefined();
	});

	it("holds nothing where excerpts are switched off", () => {
		expect(
			selectionFiring(
				details({ label: "anthropic/jev-1", budget: 0, nothingQuoted: "off" }),
				{},
			),
		).toBeUndefined();
	});

	it("holds nothing where the selection was not asked, so left no record", () => {
		expect(selectionFiring(details(), {})).toBeUndefined();
		expect(selectionFiring({}, {})).toBeUndefined();
		expect(selectionFiring(undefined, {})).toBeUndefined();
		expect(selectionFiring(details("not a record"), {})).toBeUndefined();
	});

	it("names the classifier as the file does", () => {
		expect(CLASSIFIER).toBe("classifier");
	});
});
