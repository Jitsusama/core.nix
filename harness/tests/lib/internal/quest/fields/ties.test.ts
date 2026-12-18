import { describe, expect, it } from "vitest";
import {
	heldAs,
	saidOwnTie,
	saidTie,
	saidTieBack,
	tieCause,
	tiesFrom,
	withoutTie,
	withTie,
} from "../../../../../lib/internal/quest/fields/ties.ts";

const SINCE = "2026-12-16T15:00:00.000Z";

describe("a hypha's ties as its README keeps them", () => {
	it("reads each tie's cause, hypha and time", () => {
		const ties = tiesFrom([
			{ cause: "nourishes", to: "QEST-20261115-FZ9MFJ", since: SINCE },
			{ cause: "fuses", to: "QEST-20261128-F0BKO3", since: SINCE },
		]);

		expect(ties).toEqual([
			{ cause: "nourishes", to: "QEST-20261115-FZ9MFJ", since: SINCE },
			{ cause: "fuses", to: "QEST-20261128-F0BKO3", since: SINCE },
		]);
	});

	it("passes over an entry with no cause it reads or no hypha named", () => {
		const ties = tiesFrom([
			{ cause: "commands", to: "QEST-20261115-FZ9MFJ", since: SINCE },
			{ cause: "draws", to: "  ", since: SINCE },
			"draws:QEST-20261115-FZ9MFJ",
			{ cause: "draws", to: "QEST-20261115-FZ9MFJ" },
		]);

		expect(ties).toEqual([
			{ cause: "draws", to: "QEST-20261115-FZ9MFJ", since: "" },
		]);
	});

	it("reads what is no list as no ties", () => {
		expect(tiesFrom("nourishes QEST-20261115-FZ9MFJ")).toEqual([]);
		expect(tiesFrom(undefined)).toEqual([]);
	});

	it("names a cause whatever its case, and none for another word", () => {
		expect(tieCause(" Nourishes ")).toBe("nourishes");
		expect(tieCause("serves")).toBeUndefined();
		// A word every object answers to is no cause either.
		expect(tieCause("constructor")).toBeUndefined();
	});
});

describe("a tie added and taken off", () => {
	const tie = {
		cause: "draws",
		to: "QEST-20261115-FZ9MFJ",
		since: SINCE,
	} as const;

	it("adds a tie at the end, keeping what was written", () => {
		const hand = { cause: "commands", to: "elsewhere" };

		expect(withTie([hand], tie)).toEqual([hand, tie]);
		expect(withTie(undefined, tie)).toEqual([tie]);
	});

	it("adds nothing where the same cause to the same hypha is held", () => {
		expect(withTie([{ ...tie, since: "" }], tie)).toBeUndefined();
	});

	it("keeps two causes to one hypha as two ties", () => {
		const fused = { ...tie, cause: "fuses" } as const;

		expect(withTie([tie], fused)).toEqual([tie, fused]);
	});

	it("takes off the one tie named, keeping an entry it can't read", () => {
		const hand = { cause: "commands", to: "elsewhere" };
		const fused = { ...tie, cause: "fuses" } as const;

		expect(withoutTie([hand, tie, fused], tie)).toEqual([hand, fused]);
	});

	it("takes nothing off where no such tie is held", () => {
		expect(withoutTie([], tie)).toBeUndefined();
		expect(withoutTie(undefined, tie)).toBeUndefined();
	});
});

describe("the record a hypha is named by", () => {
	const held = new Map([["QEST-20261128-F0BKO3", true]]);

	it("finds a record by its long id, or by its tag alone", () => {
		expect(heldAs("QEST-20261128-F0BKO3", held)).toBe("QEST-20261128-F0BKO3");
		expect(heldAs("F0BKO3", held)).toBe("QEST-20261128-F0BKO3");
	});

	it("finds none for a hypha no record here names", () => {
		expect(heldAs("QEST-20261205-85PKB2", held)).toBeUndefined();
		expect(heldAs("85PKB2", held)).toBeUndefined();
		expect(heldAs("the web", held)).toBeUndefined();
	});
});

describe("a tie said from each end", () => {
	it("says it from the hypha that keeps it", () => {
		expect(saidTie({ cause: "fuses" }, "F0BKO3")).toBe("fused with F0BKO3");
		expect(saidTie({ cause: "nourishes" }, "F0BKO3")).toBe("nourishes F0BKO3");
		expect(saidTie({ cause: "draws" }, "F0BKO3")).toBe("draws from F0BKO3");
	});

	it("says a tie kept to a hypha no record here names as unread", () => {
		const held = new Map([["QEST-20261128-F0BKO3", true]]);
		const near = { cause: "fuses", to: "QEST-20261128-F0BKO3" } as const;
		const far = { cause: "nourishes", to: "QEST-20261205-85PKB2" } as const;

		expect(saidOwnTie(near, held)).toBe("fused with F0BKO3");
		expect(saidOwnTie(far, held)).toBe(
			"nourishes 85PKB2 (kept and unread here: this machine holds no record of it)",
		);
	});

	it("says it from the hypha it names", () => {
		expect(saidTieBack({ cause: "nourishes" }, "O4Z7Q7")).toBe(
			"O4Z7Q7 nourishes it",
		);
		expect(saidTieBack({ cause: "draws" }, "O4Z7Q7")).toBe(
			"O4Z7Q7 draws from it",
		);
	});
});
