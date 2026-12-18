import { readFileSync } from "node:fs";
import { initTheme } from "@earendil-works/pi-coding-agent";
import { beforeAll, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { KEPT_PARAMETERS } from "../../../../extensions/quest-workflow/wiring/parameters.ts";
import { registerQuestTool } from "../../../../extensions/quest-workflow/wiring/tool.ts";
import { HIDDEN_ENTRY } from "../../../../lib/internal/cache/head-hidden.ts";
import { fakePi } from "../../../support/fake-pi.ts";

/**
 * The hypha tool as pi is handed it: its name, the name it had, its
 * guidelines, and how its call and result are drawn, pinned so moving
 * where the tool is registered keeps each.
 */

interface Drawn {
	render(width: number): string[];
}

interface Drawing {
	renderCall(args: unknown, theme: unknown, context: unknown): Drawn;
	renderResult(
		result: unknown,
		options: { expanded?: boolean },
		theme: unknown,
		context: unknown,
	): Drawn;
}

/** Wraps each coloured span in its token's name, so a test sees which colour drew it. */
const theme = {
	fg: (token: string, text: string) => `<${token}>${text}</${token}>`,
	bold: (text: string) => text,
};

function tools() {
	const pi = fakePi();
	registerQuestTool(pi, createQuestState({ questsRoot: "/nowhere" }));
	return pi.recorded.tools;
}

function registered() {
	const [tool] = tools();
	if (tool === undefined) throw new Error("no tool registered");
	return tool;
}

/** Every word of the tool's the model reads on every turn. */
function declared(): string {
	const tool = registered();
	return [
		tool.description,
		tool.promptSnippet,
		...(tool.promptGuidelines ?? []),
		JSON.stringify(tool.parameters),
	].join("\n");
}

function drawing(): Drawing {
	const tool: object = registered();
	if (!("renderCall" in tool) || !("renderResult" in tool)) {
		throw new Error("the quest tool draws neither its call nor its result");
	}
	return tool as Drawing;
}

function text(drawn: Drawn): string {
	return drawn
		.render(400)
		.map((line) => line.trimEnd())
		.join("\n")
		.trimEnd();
}

function answer(body: string, details: object) {
	return { content: [{ type: "text", text: body }], details };
}

describe("the hypha tool", () => {
	// A collapsed answer ends in pi's expand hint, which reads the theme.
	beforeAll(() => {
		initTheme();
	});

	it("is named hypha and tells the agent how to grow one", () => {
		const tool = registered();

		expect(tool.name).toBe("hypha");
		expect(tool.promptGuidelines?.join("\n")).toContain("`germinate`");
	});

	// A session told only where temporary files go kept a result there
	// and lost it when it was moved: the rule and its skill say the one
	// thing a move does with that folder, in the same words.
	it("says a move leaves $TMPDIR behind, as its skill says it", () => {
		const said =
			"A move to another machine takes the scratch folder and leaves $TMPDIR behind, so put what a later step reads in the scratch folder.";
		const skill = readFileSync(
			new URL("../../../../skills/hypha-convention/SKILL.md", import.meta.url),
			"utf8",
		);

		expect(registered().promptGuidelines?.join("\n")).toContain(said);
		expect(skill.replace(/\s+/g, " ").replaceAll("`", "")).toContain(said);
	});

	// The rule said to move what is worth keeping into attachments/, and
	// a session with a run's log to keep did just that and was refused:
	// the rule a session reads first now says a log is raw data and how
	// what it shows is kept.
	it("says a log is raw data and how what it shows is kept", () => {
		const rules = registered().promptGuidelines?.join("\n") ?? "";

		expect(rules).toContain(
			"raw data (a log, a trace, a .jsonl or an archive, however small)",
		);
		expect(rules).toContain(
			"of raw data, quote what is worth keeping in a Journey entry or a note there, never a copy of it.",
		);
		expect(rules).not.toContain(
			"move what is worth keeping into attachments/ first",
		);
	});

	it("declares no word the mycelium's replaced", () => {
		// The long id is how every record made before is still named.
		const said = declared().replaceAll("QEST-", "");

		for (const old of [
			/quest/i,
			/\bspawn/i,
			/\bparent/i,
			/\bdriving\b/,
			/\bbench\b/,
			/"create"/,
			/"conclude"/,
			/"retire"/,
			/"load"/,
			/"think"/,
			/"draft"/,
			/"build"/,
		]) {
			expect(said, `the declaration says ${old}`).not.toMatch(old);
		}
	});

	it("still answers to quest, the name it had, and never lists it", () => {
		const [hypha, old] = tools();

		expect(tools(), "the tool and the name it had").toHaveLength(2);
		expect(old?.name).toBe("quest");
		expect(old?.execute, "the old name runs the same calls").toBe(
			hypha?.execute,
		);
		expect(
			old?.parameters,
			"the old name takes what the tool takes, and a rank's acts",
		).toBe(KEPT_PARAMETERS);
		expect(
			hypha?.prepareLoadout?.({} as never),
			"the tool leaves the old name's declaration out of every request",
		).toEqual({ hiddenDeclarations: ["quest"] });
	});

	it("leaves out what a session's head left out, whatever it would now", async () => {
		const pi = fakePi();
		registerQuestTool(pi, createQuestState({ questsRoot: "/nowhere" }));
		const kept = {
			type: "custom",
			customType: HIDDEN_ENTRY,
			data: { owner: "hypha", names: [] },
		};

		for (const handler of pi.recorded.handlers.get("session_start") ?? [])
			await handler(
				{ type: "session_start", reason: "startup" },
				{ sessionManager: { getEntries: () => [kept] } },
			);

		expect(
			pi.recorded.tools[0]?.prepareLoadout?.({} as never),
			"a session whose head declared the old name keeps it declared",
		).toEqual({ hiddenDeclarations: [] });
	});

	it("draws its call as the action and the title it was given", () => {
		const drawn = drawing().renderCall(
			{ action: "germinate", title: "Split the index", id: "QEST-X" },
			theme,
			undefined,
		);

		expect(text(drawn)).toMatch(/hypha.* germinate.*Split the index/);
	});

	it("draws a refusal as its guidance, in the error colour", () => {
		const drawn = drawing().renderResult(
			answer("What the agent is told.", {
				ok: false,
				guidance: "No quest loaded.",
			}),
			{ expanded: false },
			theme,
			undefined,
		);

		expect(text(drawn)).toBe("<error>No quest loaded.</error>");
	});

	it("draws a long answer as its first line and a count of the rest until expanded", () => {
		const result = answer("First line\nSecond line\nThird line", {
			ok: true,
		});
		const tool = drawing();

		const collapsed = text(
			tool.renderResult(result, { expanded: false }, theme, undefined),
		);
		const expanded = text(
			tool.renderResult(result, { expanded: true }, theme, undefined),
		);

		expect(collapsed).toMatch(/^<success>First line \(\+2 more lines, .+\)/);
		expect(collapsed).not.toContain("Second line");
		expect(expanded).toBe(
			"<success>First line\nSecond line\nThird line</success>",
		);
	});

	it("draws a listing from its rows rather than its text", () => {
		const listing = { rows: [], total: 0, offset: 0, limit: 25, remaining: 0 };
		const result = answer("No quests.\nTry another filter.", {
			ok: true,
			listing,
		});
		const tool = drawing();

		expect(
			text(tool.renderResult(result, { expanded: false }, theme, undefined)),
		).toBe("<success>No quests.</success>");
		expect(
			text(tool.renderResult(result, { expanded: true }, theme, undefined)),
		).toBe("<success>(no matches)</success>");
	});
});
