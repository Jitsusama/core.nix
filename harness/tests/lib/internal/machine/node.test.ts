/** The machines the node's listing names. */

import { expect, it } from "vitest";
import {
	machineNames,
	machinesIn,
} from "../../../../lib/internal/machine/node.ts";

const listing = (machines: unknown) =>
	JSON.stringify({ Ok: { Machines: machines } });

it("names each machine a listing holds", () => {
	const said = listing([
		{ name: "kestrel", made_by: "osprey" },
		{ name: "osprey" },
		{ name: "../etc" },
		"skiff",
	]);

	expect(machineNames(said), "what is no name is left out").toEqual([
		"kestrel",
		"osprey",
	]);
	expect(machinesIn(said)[0]?.made_by).toBe("osprey");
});

it("names none where the node's answer is no listing", () => {
	expect(machineNames("mycelium: no node")).toEqual([]);
	expect(machineNames(JSON.stringify({ Err: "no" }))).toEqual([]);
	expect(machineNames(listing("kestrel"))).toEqual([]);
});
