/**
 * `ask` in a session started with no person: refused, whatever it
 * recommends, with nothing taken as decided.
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	comeBack,
	goAway,
	resetAway,
} from "../../../lib/internal/away/state.ts";
import {
	forgetNoPerson,
	learnNoPerson,
	NO_PERSON,
} from "../../../lib/internal/session/no-person.ts";
import { askedOf } from "./asked.ts";

const QUESTION = {
	id: "scope",
	prompt: "Which scope?",
	recommended: "large",
	options: [
		{ value: "small", label: "Small" },
		{ value: "large", label: "Large" },
	],
};

/** What `ask` answers for the one question, at a window or with none. */
const asked = (hasUI: boolean): Promise<string> =>
	askedOf([QUESTION], { hasUI });

beforeEach(async () => {
	resetAway();
	forgetNoPerson();
	await learnNoPerson(
		{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
		async () => true,
	);
});

afterEach(() => {
	forgetNoPerson();
	resetAway();
});

describe("ask in a session started with no person", () => {
	it("is refused at a window, saying nobody is there and what to do", async () => {
		expect(await asked(true)).toContain(NO_PERSON);
	});

	it("is refused with no window the same way", async () => {
		expect(await asked(false)).toContain(NO_PERSON);
	});

	it("takes no recommendation as a decision while an absence stands", async () => {
		goAway();

		const text = await asked(true);

		expect(text).toContain(NO_PERSON);
		expect(text).not.toContain("took your recommendation");
		expect(comeBack()?.decided ?? []).toEqual([]);
	});
});
