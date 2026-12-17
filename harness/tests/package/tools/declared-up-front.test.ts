/**
 * The judge of declared tools against their lines, on lists of its own.
 *
 * The lines themselves are held against a real load of every extension
 * in `../hosted-loads-add-no-process-listeners.test.ts`; this holds
 * that the judge names what such a load would have to fail on.
 */

import { describe, expect, it } from "vitest";
import { unexplained, WHY_DECLARED } from "./declared-up-front.ts";

describe("a tool declared as a session starts", () => {
	it("is named when no line says why", () => {
		const judged = unexplained(["bash", "telescope"], {
			bash: "Most call it.",
		});

		expect(judged).toEqual({ unsaid: ["telescope"], gone: [] });
	});

	it("is named when its line says nothing", () => {
		const judged = unexplained(["bash"], { bash: "  " });

		expect(judged.unsaid).toEqual(["bash"]);
	});

	it("leaves no line behind once it is declared no more", () => {
		const judged = unexplained(["bash"], {
			bash: "Most call it.",
			telescope: "Half call it.",
		});

		expect(judged).toEqual({ unsaid: [], gone: ["telescope"] });
	});

	it("passes where every declared tool has its line and no line is spare", () => {
		const judged = unexplained(["bash", "work"], {
			bash: "Most call it.",
			work: "Most call it.",
		});

		expect(judged).toEqual({ unsaid: [], gone: [] });
	});

	it("has a line that gives a count for each tool the package lists", () => {
		for (const [name, line] of Object.entries(WHY_DECLARED)) {
			expect(line, name).toMatch(/^\d+ of (the )?\d+/);
		}
	});
});
