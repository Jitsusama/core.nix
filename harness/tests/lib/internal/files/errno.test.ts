/**
 * The faults of the moment are six, and the disk guard keeps a copy of
 * them outside this package (core.nix's
 * `modules/disk-guard/src/parks.rs`, `passing`), pinned there by its
 * case `a_fault_of_the_moment_is_one_of_the_harness_s_six_and_no_other`.
 * This pins them here, against every fault the system names, so a
 * seventh can't be added without a writer reading that the guard's
 * copy and its case move in the same change.
 */
import { constants } from "node:os";
import { expect, it } from "vitest";
import { isPassingFault } from "../../../../lib/internal/files/errno.ts";

it("takes six of the system's faults as faults of the moment, the six the disk guard's copy holds", () => {
	const passing = Object.keys(constants.errno)
		.filter((code) => isPassingFault({ code }))
		.sort();

	expect(
		passing,
		"the faults of the moment moved: change `passing` in core.nix's modules/disk-guard/src/parks.rs and its case in the same change, then this list",
	).toEqual(["EAGAIN", "EBUSY", "EINTR", "EMFILE", "ENFILE", "ENOMEM"]);
});

it("takes for none a failure that carries no fault's name", () => {
	expect(isPassingFault(new Error("EMFILE"))).toBe(false);
	expect(isPassingFault({ code: 24 })).toBe(false);
	expect(isPassingFault(undefined)).toBe(false);
});
