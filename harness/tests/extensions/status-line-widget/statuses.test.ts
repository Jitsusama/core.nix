/**
 * Which of the extensions' statuses the line says, on pi's own screen
 * and beyond it.
 */

import { describe, expect, it } from "vitest";
import { statusesOf } from "../../../extensions/status-line-widget/statuses.ts";

const set = new Map([
	["mesh", "● mesh"],
	["fence", "fenced, strict"],
	["gone", ""],
	["fence-workflow", "F"],
	["budget", "82%"],
]);

describe("the statuses the line says", () => {
	it("are every one that says something on pi's own line, in the order set", () => {
		expect(statusesOf(set, "drawn")).toEqual([
			"● mesh",
			"fenced, strict",
			"F",
			"82%",
		]);
	});

	it("leave out beyond pi's own line a status that says the fence", () => {
		expect(statusesOf(set, "said")).toEqual(["● mesh", "82%"]);
	});
});
