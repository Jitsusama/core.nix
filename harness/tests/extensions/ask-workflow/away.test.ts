import { beforeEach, describe, expect, it } from "vitest";
import {
	comeBack,
	goAway,
	resetAway,
} from "../../../lib/internal/away/state.ts";
import { askedOf } from "./asked.ts";

beforeEach(() => {
	resetAway();
});

const QUESTION = {
	id: "scope",
	prompt: "Which scope?",
	options: [
		{ value: "small", label: "Small" },
		{ value: "large", label: "Large" },
	],
};

/** What `ask` answers for `question` at a window. */
const asked = (question: Record<string, unknown>): Promise<string> =>
	askedOf([question], { hasUI: true });

describe("ask while the user is away", () => {
	beforeEach(() => {
		goAway();
	});

	it("takes the recommendation without asking, and keeps the decision", async () => {
		const text = await asked({ ...QUESTION, recommended: "large" });

		expect(text).toContain("took your recommendation: 2. Large");
		expect(comeBack()?.decided).toMatchObject([
			{ question: "Which scope?", answer: "Large", by: "recommendation" },
		]);
	});

	it("hands a question with no recommendation back to the asker", async () => {
		const text = await asked(QUESTION);

		expect(text).toContain("decide from the evidence");
		expect(comeBack()?.decided).toMatchObject([{ by: "model" }]);
	});

	it("does not need a UI to answer", async () => {
		const text = await askedOf([{ ...QUESTION, recommended: "small" }], {
			hasUI: false,
		});

		expect(text).toContain("1. Small");
	});
});
