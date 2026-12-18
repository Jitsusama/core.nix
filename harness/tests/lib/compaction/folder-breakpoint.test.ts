/**
 * The standing text cut before a session's folder: what two sessions
 * in two folders share of it before and after, where the marker goes,
 * and every request left as it is.
 */

import { describe, expect, it } from "vitest";
import {
	BORN_CUT_ENTRY,
	bornCut,
	withBornCut,
	withFolderBreakpoint,
} from "../../../lib/compaction/folder-breakpoint.ts";

const HOUR = { type: "ephemeral", ttl: "1h" };

/** The sections every session on a machine is sent before its folder. */
const BEFORE = [
	"You are a coding assistant.",
	`<rules>\n${"- a rule every session reads\n".repeat(40)}</rules>`,
	`<skills>\n${"a skill every session is offered\n".repeat(60)}</skills>`,
].join("\n\n");

/** The package's own sections, which follow the folder. */
const AFTER = `<loadable_tools>\n${"a tool on demand\n".repeat(30)}</loadable_tools>`;

/** The standing text as pi words it for a session in `folder`. */
const standing = (folder: string) =>
	`${BEFORE}\n\n<cwd>\n${folder}\n</cwd>\n\n${AFTER}`;

type Block = { type: string; text: string; cache_control?: unknown };

/** A session's first request from `folder`, as pi sends it: three markers. */
function firstRequest(folder: string) {
	return {
		model: "m",
		tools: [{ name: "bash" }, { name: "read", cache_control: HOUR }],
		system: [{ type: "text", text: standing(folder), cache_control: HOUR }],
		messages: [
			{
				role: "user",
				content: [{ type: "text", text: "begin", cache_control: HOUR }],
			},
		],
	};
}

const systemOf = (request: unknown): Block[] =>
	(request as { system: Block[] }).system;

/**
 * How many characters of standing text a second session reads from
 * what a first wrote: the blocks they lead with alike, up to the last
 * of those that is marked.
 */
function sharedStanding(first: unknown, second: unknown): number {
	const [a, b] = [systemOf(first), systemOf(second)];
	let alike = 0;
	while (alike < a.length && a[alike]?.text === b[alike]?.text) alike += 1;
	const led = a.slice(0, alike);
	while (led.length > 0 && !led.at(-1)?.cache_control) led.pop();
	return led.reduce((sum, one) => sum + one.text.length, 0);
}

describe("the standing text of two sessions in two folders", () => {
	const kestrel = firstRequest("/work/kestrel-one");
	const osprey = firstRequest("/work/osprey-two");

	it("shares nothing as pi sends it, and everything before the folder once cut", () => {
		const [cutKestrel, cutOsprey] = [kestrel, osprey].map(withFolderBreakpoint);

		expect(sharedStanding(kestrel, osprey), "as pi sends it").toBe(0);
		expect(sharedStanding(cutKestrel, cutOsprey)).toBe(BEFORE.length);
		expect(
			BEFORE.length / standing("/work/kestrel-one").length,
			"most of it",
		).toBeGreaterThan(0.7);
	});

	it("moves no word: the two blocks say what the one said", () => {
		const cut = systemOf(withFolderBreakpoint(kestrel));

		expect(cut.map((one) => one.text).join("")).toBe(
			standing("/work/kestrel-one"),
		);
		expect(cut[1]?.text).toMatch(/^\n\n<cwd>\n\/work\/kestrel-one\n/);
	});

	it("marks both parts as pi marked the one, within four markers", () => {
		const cut = systemOf(withFolderBreakpoint(kestrel));

		expect(cut.map((one) => one.cache_control)).toEqual([HOUR, HOUR]);
		expect(
			JSON.stringify(withFolderBreakpoint(kestrel)).split('"ttl"'),
		).toHaveLength(5);
	});

	it("leaves a request with four markers as it is", () => {
		const full = {
			...kestrel,
			messages: [
				{
					role: "user",
					content: [{ type: "text", text: "a", cache_control: HOUR }],
				},
				...kestrel.messages,
			],
		};

		expect(withFolderBreakpoint(full)).toBeUndefined();
	});

	it("cuts the last block alone where another leads the standing text", () => {
		const led = {
			...kestrel,
			tools: [{ name: "bash" }],
			system: [{ type: "text", text: "Who this is." }, ...kestrel.system],
		};

		const cut = systemOf(withFolderBreakpoint(led));

		expect(cut.map((one) => one.text.length)).toEqual([
			"Who this is.".length,
			BEFORE.length,
			standing("/work/kestrel-one").length - BEFORE.length,
		]);
	});

	it("cuts at the folder's own element, not at one a person's words quote", () => {
		const said =
			"<project_context>\nA note that says\n\n<cwd>\n/elsewhere\n</cwd>\n\nin passing.\n</project_context>";
		const quoting = {
			...kestrel,
			system: [
				{
					type: "text",
					text: `${said}\n\n${standing("/work/kestrel-one")}`,
					cache_control: HOUR,
				},
			],
		};

		const cut = systemOf(withFolderBreakpoint(quoting));

		expect(cut[0]?.text).toBe(`${said}\n\n${BEFORE}`);
	});
});

/** A session's second request from `folder`, as pi sends it: four markers. */
function secondRequest(folder: string) {
	const first = firstRequest(folder);
	return {
		...first,
		messages: [
			...first.messages,
			{
				role: "assistant",
				content: [
					{ type: "thinking", thinking: "how to begin", signature: "s" },
					{ type: "text", text: "begun" },
				],
			},
			{
				role: "user",
				content: [{ type: "text", text: "go on", cache_control: HOUR }],
			},
		],
	};
}

const markers = (request: unknown) =>
	JSON.stringify(request).split('"ttl"').length - 1;

describe("a request of a session whose first went cut", () => {
	const later = secondRequest("/work/kestrel-one");

	it("goes cut at the same place though it holds an answer, so the answer's thinking binds", () => {
		const cut = systemOf(withBornCut(later));
		const first = systemOf(
			withFolderBreakpoint(firstRequest("/work/kestrel-one")),
		);

		expect(cut.map((one) => one.text)).toEqual(first.map((one) => one.text));
	});

	it("marks the second part alone, so it carries the four markers it came with", () => {
		const cut = withBornCut(later);

		expect(markers(later), "as pi and the last end mark it").toBe(4);
		expect(systemOf(cut).map((one) => one.cache_control)).toEqual([
			undefined,
			HOUR,
		]);
		expect(Object.keys(systemOf(cut)[0] ?? {})).toEqual(["type", "text"]);
		expect(markers(cut)).toBe(4);
	});

	it("leaves the first part unmarked on a later request with room, which reads what its own first wrote", () => {
		const roomy = { ...later, tools: [{ name: "bash" }] };

		const cut = withBornCut(roomy);

		expect(markers(roomy)).toBe(3);
		expect(markers(cut)).toBe(3);
	});

	it("marks both parts of one that holds no answer where it has room, and the second alone where it has none", () => {
		const first = firstRequest("/work/kestrel-one");
		const full = {
			...first,
			messages: [
				{
					role: "user",
					content: [{ type: "text", text: "a", cache_control: HOUR }],
				},
				...first.messages,
			],
		};

		expect(withBornCut(first)).toEqual(withFolderBreakpoint(first));
		expect(systemOf(withBornCut(full)).map((one) => one.cache_control)).toEqual(
			[undefined, HOUR],
		);
		expect(markers(withBornCut(full))).toBe(4);
	});

	it("passes unchanged once cut, so a kept request sent again goes as it went", () => {
		const cut = withBornCut(later);

		expect(withBornCut(cut)).toBeUndefined();
		expect(withFolderBreakpoint(cut)).toBeUndefined();
	});
});

describe("the mark that a session's first request went cut", () => {
	type Held = { type: string; customType?: string };
	const mark: Held = { type: "custom", customType: BORN_CUT_ENTRY };
	const said: Held = { type: "message" };

	/** A session whose log holds `entries`, each led by the one before it. */
	function sessionOf(entries: Held[]) {
		const log = entries.map((entry, at) => ({
			...entry,
			id: `entry-${at}`,
			parentId: at === 0 ? null : `entry-${at - 1}`,
		}));
		return {
			log,
			getLeafId: () => log.at(-1)?.id,
			getEntry: (id: string) => log.find((entry) => entry.id === id),
		};
	}

	it("is read from the session's branch, wherever in it the mark lies", () => {
		const marked = [[said, mark, said], [mark], [mark, said]].map(sessionOf);

		expect(marked.filter(bornCut)).toHaveLength(3);
	});

	it("is not read from a branch without one, or from another extension's entry", () => {
		const unmarked = [
			[],
			[said, { type: "custom", customType: "other" }],
			[{ type: "message", customType: BORN_CUT_ENTRY }],
		].map(sessionOf);

		expect(unmarked.filter(bornCut)).toEqual([]);
	});

	it("is read anew as the branch grows, and not from a branch that leads away from the mark", () => {
		const session = sessionOf([said]);
		const grown = [bornCut(session)];
		session.log.push({ ...mark, id: "marked", parentId: "entry-0" });
		grown.push(bornCut(session));
		session.log.push({ ...said, id: "aside", parentId: "entry-0" });
		grown.push(bornCut(session));

		expect(grown).toEqual([false, true, false]);
	});
});

describe("a request left as it is", () => {
	const request = firstRequest("/work/kestrel-one");

	it("is one already cut, so a kept request sent again passes unchanged", () => {
		expect(withFolderBreakpoint(withFolderBreakpoint(request))).toBeUndefined();
	});

	it("is one that holds an answer, though it has room for the marker", () => {
		const [begin] = request.messages;
		const later = {
			...request,
			messages: [
				{ role: "user", content: [{ type: "text", text: "begin" }] },
				{
					role: "assistant",
					content: [
						{ type: "thinking", thinking: "how to begin", signature: "s" },
						{ type: "text", text: "begun" },
					],
				},
				begin,
			],
		};

		expect(JSON.stringify(later).split('"ttl"'), "three markers").toHaveLength(
			4,
		);
		expect(withFolderBreakpoint(later)).toBeUndefined();
	});

	it("is one whose standing text marks nothing, names no folder or is no text", () => {
		const [block] = request.system;
		const unmarked = {
			...request,
			system: [{ type: "text", text: block?.text }],
		};
		const folderless = {
			...request,
			system: [{ ...block, text: `${BEFORE}\n\n${AFTER}` }],
		};
		const unclosed = {
			...request,
			system: [{ ...block, text: `${BEFORE}\n\n<cwd>\n/work/kestrel-one` }],
		};

		expect(withFolderBreakpoint(unmarked), "caching is off").toBeUndefined();
		expect(withFolderBreakpoint(folderless)).toBeUndefined();
		expect(withFolderBreakpoint(unclosed)).toBeUndefined();
		expect(
			withFolderBreakpoint({ ...request, system: "words" }),
		).toBeUndefined();
		expect(withFolderBreakpoint({ messages: [] })).toBeUndefined();
		expect(withFolderBreakpoint("not a request")).toBeUndefined();
	});
});
