/**
 * The loadout narrows what pi's own `tool_search` answers, so this runs
 * pi's search as the pinned pi ships it, over three tools that share
 * words, and hands its answer to the loadout: a pi that names what it
 * loaded some other way, or ranks the named tool elsewhere, fails here
 * and not in a session.
 */

import {
	createToolSearchExtension,
	type ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import loadoutWorkflow from "../../../extensions/loadout-workflow/index.ts";

type Handler = (event: unknown, ctx: unknown) => unknown;

interface Registered {
	readonly name: string;
	readonly description: string;
	readonly exposure?: string;
	readonly parameters?: unknown;
	readonly execute?: (
		id: string,
		params: { query: string; limit?: number },
	) => Promise<{ content: unknown[]; details: unknown }>;
}

const onDemand = (name: string, description: string): Registered => ({
	name,
	description,
	exposure: "deferred",
	parameters: { type: "object", properties: {} },
});

/** A session's tools, with pi's search and the loadout both wired to them. */
function session() {
	const handlers = new Map<string, Handler>();
	const tools: Registered[] = [
		{ name: "bash", description: "Run a command.", exposure: "direct" },
		onDemand("jobs", "List this session's background commands, or stop one."),
		onDemand(
			"subagent",
			"Run a background fleet of commands; list it; stop it.",
		),
		onDemand("spend", "List what background commands cost; stop nothing."),
	];
	let declared = ["bash"];
	const pi = {
		sendMessage: () => undefined,
		on: (name: string, handler: Handler) => handlers.set(name, handler),
		registerTool: (tool: Registered) => tools.push(tool),
		getAllTools: () => tools,
		getActiveTools: () => [...declared],
		setActiveTools: (names: string[]) => {
			declared = [...new Set(names)];
		},
	} as unknown as ExtensionAPI;
	createToolSearchExtension()(pi);
	loadoutWorkflow(pi);
	const search = async (query: string, limit: number) => {
		const tool = tools.find((each) => each.name === "tool_search");
		const answer = await tool?.execute?.("call-1", { query, limit });
		const narrowed = await handlers.get("tool_result")?.(
			{
				toolName: "tool_search",
				input: { query, limit },
				isError: false,
				...answer,
			},
			{},
		);
		return { answer, narrowed };
	};
	return { search, declared: () => declared };
}

describe("narrowing what pi's own search loaded", () => {
	it("reads what pi says it loaded, best first, and declares the named tool alone", async () => {
		const { search, declared } = session();

		const { answer, narrowed } = await search(
			"jobs list background commands stop",
			3,
		);

		expect(answer?.details, "as pi names what it loaded").toEqual({
			loaded: ["jobs", "subagent", "spend"],
		});
		expect(declared()).toEqual(["bash", "jobs"]);
		expect(narrowed).toMatchObject({ details: { loaded: ["jobs"] } });
	});
});
