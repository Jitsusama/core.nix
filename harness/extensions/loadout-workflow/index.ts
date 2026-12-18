/**
 * Loadout workflow: tools a session seldom needs are loaded when it
 * needs them rather than declared on every turn.
 *
 * Every declared tool is read again on every turn. From 8 October the
 * home session's first request declared 76 tools in 141,239
 * characters, and about 20 of them, with their rules, had not been
 * called once in two weeks. A tool registered with `deferred` exposure
 * is not declared: pi's own `tool_search` finds and declares it, and
 * since #641 a tool added mid-session keeps the cache.
 *
 * This extension does three things for those tools:
 * - turns `tool_search` on, so there is a way to load them;
 * - puts a short index of them in a prompt section of its own, so the
 *   model knows they exist without reading their declarations. It is
 *   worked out once per runtime and kept, so the section only changes
 *   when the set of deferred tools does, and it is not part of the
 *   resident block, whose freeze outlives a reload and would hide the
 *   index from a session that reloaded onto this code;
 * - loads the ones a skill names when the model reads that skill, since
 *   reading the skill is the moment it is about to use them;
 * - loads the tool a search names and not what its words brought with
 *   it (narrowed.ts);
 * - puts down, at a compaction, the ones loaded and then left alone
 *   since the one before (idle.ts), so a session does not read them on
 *   every turn for the rest of its life.
 *
 * Before a session's first run after a reload or a restart, it waits
 * for the MCP servers the session had to connect again (servers.ts), so
 * that run's prompt and tools read as they did before.
 *
 * It also lists a skill only where the person says it applies
 * (skills.ts), so a session outside the work's large repository does
 * not read its skills on every turn, and names the package's own
 * through the link a room's node lays the harness under
 * (laid-names.ts), so a start on the next build is told none of them
 * again.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	getSection,
	loadPackageConfig,
} from "../../lib/internal/config/loader.ts";
import { idleTools } from "./idle.ts";
import { type Project, serversKnownHere } from "./known.ts";
import { type LaidNames, laidNames } from "./laid-names.ts";
import { loadable, loadableIndex, namedIn } from "./loadable.ts";
import { changes, narrowed, narrowedSaid } from "./narrowed.ts";
import {
	serversRegistered,
	serversThatCanReturn,
	serversTheSessionHad,
	untilServersReturn,
} from "./servers.ts";
import {
	type LoadoutSettings,
	parseLoadoutSettings,
	placedHere,
	withPackagePlaces,
} from "./skills.ts";

/** pi's built-in tool that finds and declares undeclared tools. */
const TOOL_SEARCH = "tool_search";

/** The message that says which tools a compaction put down. */
export const PUT_DOWN_MESSAGE = "loadout-put-down";

/**
 * What a session is told when tools it loaded are put down. pi says
 * only that they are "no longer available" and not to call them, and
 * on 25 November a session read that as being unable to reload or ask
 * rounds, and stalled while others waited on it (IKQ63G [0a296eda]).
 */
function putDownNote(names: readonly string[]): string {
	return `[Put down at this compaction, unused since the one before: ${names.join(", ")}. They are not gone, whatever is said of their being no longer available: tool_search loads any of them again.]`;
}

/** The tools a search's result says it loaded, or none it can read. */
function loadedBy(details: unknown): string[] | undefined {
	if (typeof details !== "object" || details === null) return undefined;
	const loaded: unknown = Reflect.get(details, "loaded");
	if (!Array.isArray(loaded)) return undefined;
	return loaded.filter((name): name is string => typeof name === "string");
}

/** The prompt section the index is rendered into. */
export const INDEX_SECTION = "loadable_tools";

/** Whether a read was of a skill's instructions. */
function isSkillRead(event: {
	toolName: string;
	input: Record<string, unknown>;
}) {
	return (
		event.toolName === "read" &&
		typeof event.input.path === "string" &&
		event.input.path.endsWith("SKILL.md")
	);
}

/**
 * Where each skill and tool applies, from the package config's
 * `loadout` section, the skills' over the package's own places; only
 * the package's when the config is missing or its section does not
 * parse.
 */
async function loadoutPlaces(): Promise<LoadoutSettings> {
	const loaded = await loadPackageConfig();
	if (!loaded.ok) return { skills: withPackagePlaces({}), tools: {} };
	const said = getSection(
		loaded.config,
		LOADOUT_SLUG,
		parseLoadoutSettings,
	).value;
	return { skills: withPackagePlaces(said.skills), tools: said.tools };
}

/** The package config section this extension reads. */
const LOADOUT_SLUG = "loadout";

/**
 * Whether pi trusts the project `ctx` works in; `undefined` where it
 * can't say, as a context from before pi asked, or a stale one, can't.
 */
function trusts(
	ctx: { isProjectTrusted?: () => boolean } | undefined,
): boolean | undefined {
	try {
		return ctx?.isProjectTrusted?.();
	} catch {
		return undefined;
	}
}

/** What a test gives in place of the machine's own. */
interface LoadoutOptions {
	/** Names each skill as the prompt says it (laid-names.ts). */
	readonly names?: LaidNames;
}

export default function loadoutWorkflow(
	pi: ExtensionAPI,
	{ names = laidNames() }: LoadoutOptions = {},
) {
	const waiting = () =>
		loadable(pi.getAllTools(), new Set(pi.getActiveTools()));
	// Every deferred tool, loaded or not, so the section stays the same
	// after a tool is loaded.
	let index: string | undefined;
	// Where each skill and tool applies, read once at start from the
	// package config.
	let places: LoadoutSettings = { skills: {}, tools: {} };
	// Whether this runtime's first run has waited for the session's servers.
	let waited = false;
	const idle = idleTools();

	pi.on("before_agent_start", async (event, ctx) => {
		if (!waited) {
			waited = true;
			await serversBack(ctx?.sessionManager?.getBranch?.() ?? [], {
				cwd: ctx?.cwd ?? event.systemPromptOptions?.cwd,
				trusted: trusts(ctx),
			});
		}
		// pi offers every tool's snippet and rules here, declared or not.
		// A tool placed elsewhere is left out of the index, though
		// tool_search still finds it.
		index ??= loadableIndex(
			placedHere(
				loadable(pi.getAllTools(), new Set()),
				places.tools,
				event.systemPromptOptions.cwd,
			),
			{
				snippets: event.systemPromptOptions.toolSnippets ?? {},
				guidelines: event.systemPromptOptions.toolGuidelines ?? {},
			},
		);
		if (index) event.systemPromptOptions.sections[INDEX_SECTION] = index;
		const skills = event.systemPromptOptions.skills;
		if (skills) {
			event.systemPromptOptions.skills = names(
				placedHere(skills, places.skills, event.systemPromptOptions.cwd),
			);
		}
		return undefined;
	});

	/**
	 * Wait for the MCP servers the branch had before this runtime, those
	 * of them this pi has been given: one it hasn't can't come back, as
	 * a server of the machine a carried session left can't. This
	 * handler runs before pi's own MCP extension writes its section,
	 * since pi loads its built-in extensions after the packages.
	 */
	async function serversBack(
		branch: readonly unknown[],
		project: Project,
	): Promise<void> {
		const had = serversTheSessionHad(branch);
		if (had.length === 0) return;
		const wanted = serversThatCanReturn(had, serversKnownHere(pi, project));
		if (wanted.length === 0) return;
		await untilServersReturn(wanted, () => serversRegistered(pi.getAllTools()));
	}

	// A compaction rebuilds the prompt's head, so what goes from it here
	// costs no cache of its own; put down mid-run, a tool's declaration
	// would stay in the cached head with a notice beside it.
	// The note is appended to the conversation, never held for the next
	// run: pi's own words reach the run a compaction came in the middle
	// of at once, and on 4 December a note waiting for the next run left a
	// session obeying the ban until its run ended, reporting that it could
	// start no review round (36FE9CE7). Asked to start no turn, pi appends
	// it at once where no run is under way, and once the turn under way
	// has its results where one is, so the run's next request reads it and
	// a run that is ending takes no turn for the note alone.
	pi.on("session_compact", async () => {
		const going = idle.since(loadable(pi.getAllTools(), new Set()));
		if (going.length === 0) return;
		const gone = new Set(going);
		pi.setActiveTools(pi.getActiveTools().filter((name) => !gone.has(name)));
		pi.sendMessage(
			{
				customType: PUT_DOWN_MESSAGE,
				content: putDownNote(going),
				display: false,
			},
			{ triggerTurn: false },
		);
	});

	pi.on("session_start", async () => {
		places = await loadoutPlaces();
		const active = pi.getActiveTools();
		idle.saw(active);
		const registered = pi
			.getAllTools()
			.some((tool) => tool.name === TOOL_SEARCH);
		if (registered && !active.includes(TOOL_SEARCH)) {
			pi.setActiveTools([...active, TOOL_SEARCH]);
		}
	});

	// The tools the searches of the turn under way have named and the
	// skills read in it use, which no search of that turn takes out again.
	const namedThisTurn = new Set<string>();
	pi.on("turn_start", async () => {
		namedThisTurn.clear();
	});

	/**
	 * Declare the tools a search named and no other it loaded, and
	 * answer what the session reads of it; nothing where the search
	 * named none or loaded just what it named. pi works out what was
	 * added to a session's tools at its next model call, so a tool taken
	 * out here was never declared.
	 */
	function narrowTo(event: {
		input: Record<string, unknown>;
		details: unknown;
	}) {
		const found = loadedBy(event.details);
		const query = event.input.query;
		if (found === undefined || typeof query !== "string") return undefined;
		const active = pi.getActiveTools();
		const search = narrowed(
			query,
			found,
			loadable(pi.getAllTools(), new Set()),
			new Set(active),
			namedThisTurn,
		);
		if (search === undefined) return undefined;
		for (const tool of search.loaded) namedThisTurn.add(tool.name);
		for (const name of search.held) namedThisTurn.add(name);
		if (!changes(search, found)) return undefined;
		const left = new Set(search.left);
		const loaded = search.loaded.map((tool) => tool.name);
		pi.setActiveTools([
			...active.filter((name) => !left.has(name)),
			...loaded.filter((name) => !active.includes(name)),
		]);
		return {
			content: [{ type: "text" as const, text: narrowedSaid(search) }],
			details: { ...(event.details as object), loaded },
		};
	}

	// pi's own tool_search declares what it finds without saying so, so
	// what is newly declared after any call counts as loaded. A search is
	// narrowed first, so what it leaves is never counted.
	pi.on("tool_result", async (event) => {
		idle.used(event.toolName);
		const search =
			event.toolName === TOOL_SEARCH && !event.isError
				? narrowTo(event)
				: undefined;
		idle.saw(pi.getActiveTools());
		if (search) return search;
		if (event.isError || !isSkillRead(event)) return undefined;
		const text = event.content
			.map((part) => (part.type === "text" ? part.text : ""))
			.join("\n");
		// A search of the same turn may have loaded a tool this skill uses
		// beside the one it named, with its result still to be read.
		const uses = namedIn(text, loadable(pi.getAllTools(), new Set()));
		for (const name of uses) namedThisTurn.add(name);
		const names = namedIn(text, waiting());
		if (names.length === 0) return undefined;
		pi.setActiveTools([...pi.getActiveTools(), ...names]);
		idle.saw(pi.getActiveTools());
		return {
			content: [
				...event.content,
				{
					type: "text",
					text: `\n[Loaded for this session, since this skill uses them: ${names.join(", ")}.]`,
				},
			],
		};
	});
}
