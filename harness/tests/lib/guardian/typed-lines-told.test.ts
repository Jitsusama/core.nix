/**
 * A line the person typed is told, as it is kept, to whoever asked to
 * be told: with whether it was typed into a run under way, since such
 * a line answers nothing the run has yet said.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import {
	forgetTypedLines,
	keepTypedLine,
	type TypedLine,
	tellTypedLines,
} from "../../../lib/guardian/typed-lines.ts";

const session = {
	sessionManager: { getSessionId: () => "typed-lines-told" },
} as unknown as ExtensionContext;

beforeEach(() => forgetTypedLines(session));

describe("a line the person typed", () => {
	it("is told to each hearer as it is kept, with whether a run was under way", () => {
		const heard: TypedLine[] = [];
		tellTypedLines(session, "one", (_session, line) => heard.push(line));

		keepTypedLine(session, "yes", 5);
		keepTypedLine(session, "and this too", 7, true);

		expect(heard).toEqual([
			{ text: "yes", at: 5, into: false },
			{ text: "and this too", at: 7, into: true },
		]);
	});

	it("is told once to a hearer named again, as after a reload", () => {
		const first: string[] = [];
		const second: string[] = [];
		tellTypedLines(session, "one", (_session, line) => first.push(line.text));
		tellTypedLines(session, "one", (_session, line) => second.push(line.text));

		keepTypedLine(session, "yes", 5);

		expect(first).toEqual([]);
		expect(second).toEqual(["yes"]);
	});

	it("is kept though a hearer throws", () => {
		tellTypedLines(session, "one", () => {
			throw new Error("a hearer's own fault");
		});

		expect(() => keepTypedLine(session, "yes", 5)).not.toThrow();
	});
});
