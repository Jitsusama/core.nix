/**
 * The census on this machine shows a session fenced only by what it
 * finds hidden from it, so it says nothing of any session where the
 * machine's own hidden places couldn't be read.
 */

import { describe, expect, it } from "vitest";
import type { CensusPlace } from "../../../../lib/internal/fence/fence-census.ts";
import { censusHere } from "../../../../lib/internal/fence/fence-census-here.ts";

describe("the census where the machine's hidden places couldn't be read", () => {
	it("judges no session, says why in the reader's words and ends as unfenced", () => {
		const said: string[] = [];
		const refused = "the config couldn't be read, so nothing fenced runs";

		const status = censusHere(
			{ proc: "/a-proc-nothing-reads", stage: false },
			(text) => said.push(text),
			() => ({ refused }),
		);

		expect(status).toBe(1);
		expect(said).toEqual([`No census: ${refused}\n`]);
	});
});

describe("the census and sudo's road out of the fence", () => {
	it.each([true, false])(
		"is told whether the road stands on this machine: %s",
		(stands) => {
			let handed: CensusPlace | undefined;

			censusHere(
				{ proc: "/a-proc-nothing-reads", stage: false },
				() => {},
				() => ({ places: [], from: "a stand-in" }),
				(place) => {
					handed = place;
					// A census that read nothing, so nothing of it is kept.
					return {
						rows: [],
						ownerless: 0,
						elsewhere: 0,
						read: false,
						sightings: {},
						now: 0,
					};
				},
				() => stands,
			);

			expect(handed?.sudoAllowed).toBe(stands);
		},
	);
});
