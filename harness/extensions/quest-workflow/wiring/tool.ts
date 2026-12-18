/**
 * The hypha tool as pi sees it: its description and guidelines, how a
 * call runs through the stage machine and answers, and how its call
 * and result are drawn. It changes when the tool says or shows
 * something new, not when an action does.
 *
 * The tool was named quest until 16 December 2026. A session resumed
 * from before, a skill or a habit may still call it so, and a call to
 * a tool pi doesn't know is refused, so the old name stays registered
 * beside the new one, taking the same calls, with its declaration left
 * out of every request: it answers and is never listed. A session
 * keeps what its head left out (`lib/internal/cache/head-hidden.ts`),
 * so the day the old name goes, or another is hidden beside it, moves
 * no tool in a running session's request.
 */

import type {
	ExtensionAPI,
	ToolDefinition,
} from "@earendil-works/pi-coding-agent";
import { keyHint } from "@earendil-works/pi-coding-agent";
import type { Static } from "@sinclair/typebox";
import {
	endsWhat,
	HYPHA_TOOL,
	keptAction,
	keptKind,
	keptPriority,
	keptStatus,
	OLD_TOOL,
} from "../../../lib/core/quest/said.ts";
import { boundedByDetails } from "../../../lib/core/result/details.ts";
import { openSessionStore } from "../../../lib/core/result/location.ts";
import { hiddenAtHead } from "../../../lib/internal/cache/head-hidden.ts";
import { keepDoingSaid } from "../../../lib/internal/quest/sessions/doing.ts";
import { releasedThere } from "../../../lib/internal/quest/workspace/tree-there.ts";
import { sayDid, stageTitle } from "../../../lib/internal/session/events.ts";
import { asText, drawInto, renderToolCall } from "../../../lib/ui/tool-call.ts";
import { firstText } from "../../../lib/ui/tool-result.ts";
import { spawnedBy, watchFirstTurn } from "../first-turn-watch.ts";
import {
	collapseListingPreview,
	collapseText,
	isListingDetails,
	renderListingExpanded,
} from "../render-rows.ts";
import type { QuestState } from "../state.ts";
import { handle, type QuestToolParams } from "../transitions.ts";
import { cutReadAdvice } from "../verbs/document.ts";
import { currentSessionId } from "../verbs/shared.ts";
import { KEPT_PARAMETERS, QUEST_PARAMETERS } from "./parameters.ts";
import { withRenamedAction, withTagsNamed } from "./renames.ts";
import { updateScoreboard } from "./scoreboard.ts";

/**
 * One call of the tool, answered. A release asked of another machine
 * reads and writes nothing here and may wait minutes on a node, so it
 * takes no turn of the tool's and holds none; every other call is
 * handled on this machine, in its turn.
 */
export function answered(
	...[state, pi, ctx, params, signal]: Parameters<typeof handle>
): ReturnType<typeof handle> {
	return (
		releasedThere(params, signal) ?? handle(state, pi, ctx, params, signal)
	);
}

/** The actions that take a hypha's kind, where others take a document's. */
const TAKES_HYPHA_KIND: ReadonlySet<string> = new Set([
	"create",
	"reclassify",
	"list",
	"find",
]);

/** The act that puts a hypha straight into each priority that has one. */
const JUMP_TO: Readonly<Record<string, string>> = {
	driving: "drive",
	bench: "park",
	someday: "defer",
};

/** A hypha call as the model says it: the workflow's, and what it renamed. */
type SaidCall = QuestToolParams & { leading?: string };

/**
 * A call in the words the workflow keeps: its action, a hypha's kind
 * and priority, the hypha a ramus branches from, and what an ending
 * ends. `autolyse` and `regress` are a hypha's and `sporulate` and
 * `abort` a document's, so none ends what a session happens to have
 * focused or loaded in the other's place. `feed` and `starve` given a
 * priority that has a straight act go to it.
 */
export function keptCall(said: SaidCall): QuestToolParams {
	const { leading, ...rest } = said;
	const priority = keptPriority(said.priority);
	const shifts = said.action === "feed" || said.action === "starve";
	const action =
		(shifts && priority ? JUMP_TO[priority] : undefined) ??
		keptAction(said.action);
	const scope = endsWhat(said.action);
	const kind = TAKES_HYPHA_KIND.has(action) ? keptKind(said.kind) : undefined;
	return {
		...rest,
		action,
		...(leading !== undefined ? { parent: leading } : {}),
		...(scope ? { scope } : {}),
		...(kind ? { kind } : {}),
		...(priority ? { priority } : {}),
		...(said.status ? { status: keptStatus(said.status) } : {}),
	};
}

/** Register the hypha tool, which acts on the given state. */
export function registerQuestTool(pi: ExtensionAPI, state: QuestState): void {
	const hypha = hyphaTool(pi, state);
	pi.registerTool(hypha);
	// The name it had, taken and never listed: the tool above leaves its
	// declaration out, and with it its guidelines, which are the same.
	// It takes the acts of a rank too, which the hypha tool offers no
	// longer, so a rank a record keeps can still be put right.
	pi.registerTool({
		...hypha,
		name: OLD_TOOL,
		parameters: KEPT_PARAMETERS,
		prepareArguments: (args) =>
			hypha.prepareArguments?.(args) as Static<typeof KEPT_PARAMETERS>,
		prepareLoadout: () => undefined,
	});
}

/** The hypha tool's definition over the given state. */
function hyphaTool(
	pi: ExtensionAPI,
	state: QuestState,
): ToolDefinition<typeof QUEST_PARAMETERS> {
	// The old name is left out for a session begun since it was, and for
	// one that ran this before: what a head left out, it keeps leaving out.
	const hidden = hiddenAtHead(pi, HYPHA_TOOL, [OLD_TOOL]);
	return {
		name: "hypha",
		label: "Hypha",
		description:
			"Grow hyphae, each a thread of the person's work, and their rami: germinate one, extend it, focus a document and take it through forage, colonise and fruit, then autolyse the hypha or let it regress.",
		promptSnippet:
			"Grow a hypha's work with the hypha tool: germinate one from a " +
			"title, extend one by its tag, focus a document and take it " +
			"through forage, colonise and fruit until it sporulates or aborts.",
		promptGuidelines: [
			"A hypha is one thread of the mycelium: a piece of the person's work, with its purpose, documents and journey. A ramus is a branch off one, part of its work; an anastomosis is a hypha fused to the one it came up beside. A hypha is named by its tag, six letters and digits such as F0BKO3; a long id ending in that tag (QEST-20261128-F0BKO3) names the same one. A hypha says what it is joined to with `tie`: it fuses with another, nourishes one or draws from one; `tie` alone reads the web around it.",
			"`germinate` starts a hypha; a session at no hypha's tip is put at its tip, and one already extending a hypha stays there. `extend` takes up an existing one: this session becomes its growing tip. `inoculate` starts a new session on one. A hypha has one live session, so both are refused where another extends it: a piece of its work gets a ramus germinated under it, which is then inoculated, or from a cloud machine is started by mesh_sprout given the piece's title, which germinates the ramus itself. The status line shows the hypha this session extends at all times.",
			"Edit a hypha's document with `journal` (add a Journey entry), `tick`/`untick` (a checkbox item) and `section` (replace one `##` section), not with edit or write: the workflow rewrites these files between reads, and hand edits miss. They act on the focused document, or the README when nothing is focused; `id` names any document or any hypha's README, loaded or not, and `journal` takes a document's id as its hypha's. Never extend a hypha just to write to it. A document's stage moves only by forage, colonise, fruit, sporulate and abort.",
			"Read a hypha's document with `show` rather than reading or grepping its file: its `id` gives the outline (sections with their sizes and first lines, open items, the next), `title` one section, `query` one item and its notes, by its number or first words, or the lines holding a phrase no item reads (`a|b` for either), each whole with its number, section and item. `query` with words and a hypha's id finds the lines holding them in its README and its Journey. Plans grow past 400 KB.",
			"`retract` puts a hypha down: this session holds its tip no longer, so another may extend it, and nothing else of the hypha changes. `autolyse` seals one that has landed, for good (status, priority, documents, trees), `regress` one that is abandoned, closing the drafts it proposed that nobody else spoke on, and each needs its `id`; never autolyse a hypha to put it down. When unsure which was meant, retract.",
			"`focus` and `unfocus` set or clear the focused document. While a plan is focused and being foraged for or colonised, edits to already-tracked code in the hypha's trees (any tree, while it tracks none) wait until it fruits; the plan itself, attachments, any scratch folder and brand-new files still flow.",
			"A hypha's folder holds only its README, its Journey (written by journal, a file for each day and machine in attachments/journey/), its ID documents and attachments/ (cited charts, notes and summaries within the limits). Clones, raw data (a log, a trace, a .jsonl or an archive, however small), labs, runs and builds go in its scratch folder. While this session extends it $TMPDIR is its temporary folder, the scratch's tmp/ or on a cloud room a folder of its own: use $TMPDIR or mktemp for temporary files, never a path named in /tmp. A move to another machine takes the scratch folder and leaves $TMPDIR behind, so put what a later step reads in the scratch folder. Autolyse and regress remove the whole scratch folder and that temporary folder, but one still worked in or kept for a carry's settle, so first move what a document cites into attachments/; of raw data, quote what is worth keeping in a Journey entry or a note there, never a copy of it. With dryRun and this session's own hypha's id alone, either only says what its close would refuse, remove and leave. When a result says a call left a record out of shape, move the files where it says.",
			"A document grows as a mycelium does: `forage` explores for what it is about, `colonise` settles on it, writing the document and minting its id, `fruit` lets you implement, and it ends sporulated, or aborted. `forage` accepts a kind on a fresh loop (default plan). With nothing in hand, `colonise` given a note and a title forages and colonises in one call. `sporulate` or `abort` puts the focused document down, and a finished document never regrows: forage or colonise beside it starts a fresh loop. `forage` with a kind, or `colonise` with a title, beside a document being colonised or fruited puts that one down where it stands and starts the new one; `forage` with no kind sends the focused document back to foraging.",
			"A refused act returns guidance and changes nothing. Nobody approves one and nothing prompts for one.",
		],
		parameters: QUEST_PARAMETERS,
		prepareLoadout: () => ({ hiddenDeclarations: hidden() }),
		// pi checks what this returns against the schema next, as it
		// does for its own edit tool's rewritten arguments.
		prepareArguments: (args) =>
			withTagsNamed(
				withRenamedAction(args, state.documentId != null),
				state.questsRoot,
			) as Static<typeof QUEST_PARAMETERS>,
		async execute(_toolCallId, said, signal, _onUpdate, ctx) {
			const params = keptCall(said as SaidCall);
			const result = await answered(state, pi, ctx, params, signal);
			if (!result.ok) {
				return {
					content: [{ type: "text", text: result.guidance }],
					details: { ok: false, guidance: result.guidance },
				};
			}
			updateScoreboard(state, ctx);
			keepDoingSaid(state, currentSessionId(ctx, undefined), ctx.ui);
			const stage = stageTitle(params.action, state.documentId ?? params.id);
			if (stage && !params.dryRun) {
				sayDid(pi.events, {
					kind: "stage",
					where: state.questId ?? "",
					title: stage,
				});
			}
			// A session a spawn started is looked for a minute on.
			const spawned = spawnedBy(params.action, result.details);
			if (spawned) watchFirstTurn(pi, ctx, spawned);
			return {
				content: [
					{
						type: "text",
						// A tree or a listing can run long even with paging,
						// and this is the one place every action answers from.
						text: boundedByDetails(openSessionStore(ctx), {
							text: result.message,
							details: result.details,
							narrowing:
								cutReadAdvice(params) ??
								"Page with 'limit' and 'offset', or narrow with " +
									"'find', 'status' or 'priority'.",
						}),
					},
				],
				details: {
					ok: true,
					...(result.details ?? {}),
					questId: state.questId,
					documentId: state.documentId,
					stage: state.documentStage,
				},
			};
		},

		renderCall(args, theme, context) {
			const a = args as QuestToolParams;
			return renderToolCall(
				{
					tool: HYPHA_TOOL,
					action: a.action,
					subject: a.title ?? a.id ?? a.note ?? a.url ?? a.reason,
				},
				theme,
				asText(context?.lastComponent),
			);
		},

		renderResult(result, options, theme, context) {
			const d = result.details as
				| {
						ok?: boolean;
						guidance?: string;
						listing?: unknown;
				  }
				| undefined;
			if (d && d.ok === false) {
				// The error colour, as review and work both use for a refusal. Warning
				// read as a soft advisory next to a green success, which is backwards:
				// the tool did not proceed.
				return drawInto(
					context?.lastComponent,
					theme.fg("error", d.guidance ?? "Refused"),
				);
			}
			const content = firstText(result);
			const listing = isListingDetails(d?.listing) ? d.listing : undefined;
			if (listing) {
				if (options.expanded) {
					return drawInto(
						context?.lastComponent,
						theme.fg("success", renderListingExpanded(listing)),
					);
				}
				return drawInto(
					context?.lastComponent,
					theme.fg("success", collapseListingPreview(listing, content)) +
						(listing.rows.length > 0
							? theme.fg(
									"muted",
									` (${keyHint("app.tools.expand", "to expand")})`,
								)
							: ""),
				);
			}
			// Non-listing results (show, who, links, ancestors) carry rich
			// multi-line output. Feed the human the same text as the agent,
			// collapsed to a first-line preview with an expand hint rather
			// than dropping everything past the first line.
			return drawInto(
				context?.lastComponent,
				theme.fg(
					"success",
					collapseText(
						content,
						options.expanded === true,
						keyHint("app.tools.expand", "to expand"),
					),
				),
			);
		},
	};
}
