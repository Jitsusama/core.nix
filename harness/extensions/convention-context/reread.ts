/**
 * Having a switched session read its finished reply again, as its
 * person will, before that person sees it (lib/prose/reread.ts says
 * what is asked and why it is a turn of its own): the wiring, the
 * switch, and what the screen shows meanwhile.
 *
 * Off unless `~/.local/state/pi/agentic-harness.pi/convention-context/read-again-3`
 * names the session on a line, by its id or as `all`, followed by the
 * reader's name, as the reply note's switch does:
 *
 *   all Ada
 *
 * Only a run a line of the person's started or joined is read again,
 * since a run a peer or a finished job woke writes to nobody waiting,
 * and only a reply of some length that closes on no line a harness
 * reads. Never in a hosted conversation, whose agent does not go on
 * to the second reply: the ask stood there unanswered and the run
 * settled as one that said nothing.
 *
 * When such a run comes to its end, the session is asked once, in a
 * message kept out of sight, to read its draft as its reader will and
 * write it again; the second reply is the one the person reads.
 * Until that reply is written the session calls no tool: the ask
 * changes words and nothing else. A script or job the session started
 * earlier goes on calling its own.
 *
 * The draft is kept off the screen, since a reply that is read and
 * then changes is worse than one that takes longer. While a reply
 * streams in such a run a line stands in its place, and a draft that
 * was read again draws nothing, in the session that wrote it and in
 * any that opens the log later, unless the screen's entries are
 * expanded. The log and the model keep both. A draft held back whose
 * second reply never came (the run was stopped, or went on for another
 * reason) is shown after all, as an entry of its own.
 */

import type { AssistantMessage } from "@earendil-works/pi-ai";
import {
	type ExtensionAPI,
	type ExtensionContext,
	getMarkdownTheme,
	type InputEvent,
} from "@earendil-works/pi-coding-agent";
import { Container, Markdown, Spacer } from "@earendil-works/pi-tui";
import { hosted, type SessionRef } from "../../lib/core/session/index.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { firstPromptSlot } from "../../lib/internal/session/first-prompt-slot.ts";
import { noteSwitch } from "../../lib/prose/reply-note.ts";
import {
	earnsReread,
	REREAD_TYPE,
	REREAD_WRITES_ONLY,
	replacesDraft,
	rereadNote,
} from "../../lib/prose/reread.ts";
import {
	READ_MODES,
	type SessionIds,
	switchFile,
	switchText,
} from "./switched.ts";

/**
 * What the switch is called: its third name. A session goes on running
 * the harness it started on, so a line in a file an older harness reads
 * switches the pass on there as it then was. One that reads `reread`
 * could go back to work in the turn the ask gave. One that reads
 * `read-again` asks a hosted conversation, which writes no second
 * reply, and refuses the calls of a script under way. The name changes
 * with each mend no session should run the pass without.
 */
const SWITCH = "read-again-3";

/** The switch naming the sessions whose replies are read again, and their reader. */
export function rereadSwitch(): string {
	return switchFile(SWITCH);
}

/**
 * The entry naming a draft its second reply took the place of, written
 * once that reply has come: a pi that dies while it waits leaves none,
 * and the draft shows when the log is opened again. It keeps the
 * draft's words, which the screen shows when its entries are expanded.
 */
export const REPLACED_ENTRY = "reread-replaced";

/** The entry showing a draft whose second reply never came. */
export const KEPT_ENTRY = "reread-kept";

/** What stands on screen where a reply streams that may be read again. */
export const WRITING = "_Writing…_";

/** What heads a draft shown beside the reply that took its place. */
const DRAFT_HEADING = "_The first draft, read again before the reply below:_";

/** How far back from the log's end the draft is looked for. */
const LOOK_BACK = 12;

/** Most drafts' words remembered, so a redraw keeps them off the screen. */
const TEXTS_KEPT = 200;

/**
 * How long after a typed line a run's start is taken as that line's.
 * The two are milliseconds apart unless another extension holds the
 * line for an answer, and a line that starts no run, as a command's,
 * must not mark a run a peer wakes later as the person's.
 */
const TYPED_STARTS_MS = 10_000;

/** A reply held back from the screen until it has been read again. */
interface Draft {
	/** Its text blocks kept off the screen, each as the screen is handed it. */
	blocks: readonly string[];
	/** The whole of it, to show if no second reply comes. */
	readonly text: string;
	/** The log entry that holds it, once the log does. */
	id?: string;
	/** Whether the ask made of it was seen in the log. */
	reached?: boolean;
}

/** Have each reply a switched session writes its person read again first. */
export function registerReread(pi: ExtensionAPI, ids: SessionIds): void {
	/** The reader the switch named when the run started. */
	let reader: string | undefined;
	/** When a line the person typed last came with no run under way. */
	let typedAt: number | undefined;
	/** Whether a line the person typed started or joined the run. */
	let theirs = false;
	/** Whether the run has been asked to read its reply again. */
	let asked = false;
	/** Whether a second reply has taken the draft's place. */
	let replaced = false;
	/** Whether this pi has been seen to settle a run, so it will ask. */
	let settles = false;
	let draft: Draft | undefined;
	/** Drafts off the screen: by the entry that holds them, and by their words. */
	const offById = new Set<string>();
	const offByText = new Set<string>();
	const warned = new Set<string>();

	const holding = (): boolean =>
		settles && theirs && !asked && reader !== undefined;

	/** Keep a draft off the screen through every later redraw. */
	const keepOff = (held: Draft): void => {
		if (held.id !== undefined) offById.add(held.id);
		for (const block of held.blocks) {
			if (offByText.size >= TEXTS_KEPT) offByText.clear();
			offByText.add(block);
		}
	};

	/** Show a draft no second reply took the place of, once, as an entry. */
	const showAfterAll = (held: Draft): void => {
		keepOff(held);
		pi.appendEntry(KEPT_ENTRY, {
			...(held.id === undefined ? {} : { draft: held.id }),
			text: held.text,
		});
	};

	/**
	 * Let go of what a run held: a draft nothing took the place of is
	 * shown, and the next run starts with nothing asked.
	 */
	const letGo = (ctx: ExtensionContext): void => {
		if (draft !== undefined) {
			draft.id ??= lastReplyId(ctx);
			if (replaced) keepOff(draft);
			else showAfterAll(draft);
		}
		theirs = false;
		asked = false;
		replaced = false;
		draft = undefined;
	};

	pi.registerMarkdownTransformer?.((markdown, shown) => {
		if (shown.messageType !== "assistant") return markdown;
		// A message drawn from the log says which entry it is, on a pi that
		// says so (1.5 does); one drawn as it is written is known by its words.
		const id = entryOf(shown);
		if (id !== undefined) return offById.has(id) ? "" : markdown;
		if (shown.isStreaming) return holding() ? WRITING : markdown;
		const block = markdown.trim();
		const held = draft?.blocks.includes(block) || offByText.has(block);
		return held ? "" : markdown;
	});

	pi.registerEntryRenderer?.(KEPT_ENTRY, (entry) => drawn(entry.data));
	pi.registerEntryRenderer?.(REPLACED_ENTRY, (entry, options) =>
		options.expanded ? drawn(entry.data, DRAFT_HEADING) : undefined,
	);

	pi.on("session_start", (_event, ctx) => {
		// Another log is in hand: what a run of the last one held is dropped
		// unsaid, and a draft of its shows when that log is opened again.
		draft = undefined;
		theirs = false;
		asked = false;
		replaced = false;
		typedAt = undefined;
		offById.clear();
		for (const entry of ctx.sessionManager.getBranch()) {
			if (entry.type !== "custom") continue;
			if (
				entry.customType !== REPLACED_ENTRY &&
				entry.customType !== KEPT_ENTRY
			)
				continue;
			const held = isRecord(entry.data) ? entry.data.draft : undefined;
			if (typeof held === "string") offById.add(held);
		}
	});

	pi.on("input", (event, ctx) => {
		if (typedBy(event, ctx)) {
			// Queued under a run, it joins that run; idle, it starts the next.
			if (event.streamingBehavior) theirs = true;
			else typedAt = Date.now();
		}
		return { action: "continue" as const };
	});

	pi.on("before_agent_start", (event, ctx) => {
		// pi settles each run it starts; one it didn't is let go of here.
		letGo(ctx);
		theirs =
			event.messageType === "user" &&
			typedAt !== undefined &&
			Date.now() - typedAt < TYPED_STARTS_MS;
		typedAt = undefined;
		reader = undefined;
		if (!READ_MODES.has(ctx.mode)) return;
		// A host's agent ends the run where pi's would go on: on 18 December
		// two asks in a hosted conversation got no second reply, and the
		// run settled on no words, which kept an answered ask on a list.
		if (hosted() !== undefined) return;
		const named = noteSwitch(switchText(SWITCH), ids(ctx));
		reader = named.reader;
		const unread = named.unread;
		if (unread === undefined || warned.has(unread) || !ctx.hasUI) return;
		warned.add(unread);
		ctx.ui.notify(
			`The reread switch has a line for this session that names no reader, so it was passed over: ${unread}`,
			"warning",
		);
	});

	pi.on("message_end", (event, ctx) => {
		if (event.message.role !== "assistant") return undefined;
		const blocks = replyBlocks(event.message);
		// Words said anew are a reply of their own, whatever draft said them.
		for (const block of blocks ?? []) offByText.delete(block);
		// Another handler's entries took the ask's place: nothing was asked.
		if (asked && draft !== undefined && !draft.reached) {
			draft.reached = askReached(ctx, draft);
			asked = draft.reached;
		}
		if (asked) {
			if (draft === undefined || blocks === undefined || replaced)
				return undefined;
			if (writingAgain(ctx)) {
				replaced = takesPlace(pi, draft, blocks);
				return undefined;
			}
			// A line of the person's or a peer's message came since the ask:
			// this reply answers that, and the draft is no less a reply for it.
			draft.id ??= lastReplyId(ctx);
			showAfterAll(draft);
			draft = undefined;
			return undefined;
		}
		// The run went on past a draft with no ask made of it.
		if (draft !== undefined) {
			draft.id ??= lastReplyId(ctx);
			showAfterAll(draft);
		}
		draft = undefined;
		if (!holding() || blocks === undefined) return undefined;
		const text = blocks.join("\n\n");
		// A line of the person's is waiting: the run goes on with it instead.
		if (!earnsReread(text) || ctx.hasPendingMessages()) return undefined;
		draft = { blocks, text };
		return undefined;
	});

	pi.on("agent_before_settle", (event, ctx) => {
		if (draft === undefined || asked) return undefined;
		draft.id = lastReplyId(ctx);
		const to = reader;
		// The run goes on anyway, or didn't end well: the draft stands.
		if (
			to === undefined ||
			event.outcome !== "completed" ||
			event.continue ||
			ctx.hasPendingMessages()
		) {
			showAfterAll(draft);
			draft = undefined;
			return undefined;
		}
		asked = true;
		// A screen opened while the second reply is written draws no draft.
		if (draft.id !== undefined) offById.add(draft.id);
		return {
			entries: [
				...event.entries,
				{
					type: "custom_message" as const,
					customType: REREAD_TYPE,
					content: rereadNote(to),
					display: false,
				},
			],
			continue: true,
		};
	});

	pi.on("tool_call", (event, ctx) => {
		// A call another tool made is a script's or a job's, begun before
		// the ask and no part of the turn it gave: on 18 December a
		// background script's calls were refused here and its job died.
		if (event.parentToolCallId !== undefined) return undefined;
		// Asked to write its reply again, a session writes: one went back
		// to work instead, and started a session, before any reply.
		if (!asked || draft === undefined || !writingAgain(ctx)) return undefined;
		return { block: true, reason: REREAD_WRITES_ONLY };
	});

	pi.on("agent_settled", (_event, ctx) => {
		settles = true;
		letGo(ctx);
	});
}

/**
 * Whether the session is still on the turn the ask gave it: nothing
 * stands in the log since the ask but the session's own steps, and no
 * reply among them. A line of the person's or a peer's message that
 * came since makes the run theirs to answer, tools and all.
 */
function writingAgain(ctx: ExtensionContext): boolean {
	const sessions = ctx.sessionManager;
	let entry = sessions.getLeafEntry();
	while (entry !== undefined) {
		if (entry.type === "custom_message")
			return entry.customType === REREAD_TYPE;
		if (entry.type === "message") {
			const message = entry.message;
			if (message.role === "assistant") {
				if (replyBlocks(message) !== undefined) return false;
			} else if (message.role !== "toolResult") return false;
		} else if (entry.type !== "custom") return false;
		entry =
			entry.parentId === null ? undefined : sessions.getEntry(entry.parentId);
	}
	return false;
}

/**
 * Whether a second reply takes its draft's place, which it does unless
 * it is too slight to be one. One that does is named in the log, and
 * any block of it that says a block of the draft again word for word
 * is let back onto the screen, where the same words are otherwise the
 * draft's.
 */
function takesPlace(
	pi: ExtensionAPI,
	draft: Draft,
	blocks: readonly string[],
): boolean {
	if (!replacesDraft(draft.text, blocks.join("\n\n"))) return false;
	draft.blocks = draft.blocks.filter((block) => !blocks.includes(block));
	pi.appendEntry(REPLACED_ENTRY, {
		...(draft.id === undefined ? {} : { draft: draft.id }),
		text: draft.text,
	});
	return true;
}

/**
 * Whether the ask made of a draft is in the log after it. What a
 * handler returns at the run's end takes the place of what the
 * handlers before it returned, so one that keeps no entries but its
 * own drops the ask while the run goes on all the same.
 */
function askReached(ctx: ExtensionContext, draft: Draft): boolean {
	const sessions = ctx.sessionManager;
	let entry = sessions.getLeafEntry();
	for (let back = 0; entry !== undefined && back < LOOK_BACK; back++) {
		if (entry.id === draft.id) return false;
		if (entry.type === "custom_message" && entry.customType === REREAD_TYPE)
			return true;
		entry =
			entry.parentId === null ? undefined : sessions.getEntry(entry.parentId);
	}
	return false;
}

/** A draft's words as the screen draws them, under `heading` if given. */
function drawn(data: unknown, heading?: string): Container | undefined {
	const text = isRecord(data) ? data.text : undefined;
	if (typeof text !== "string") return undefined;
	const shown = new Container();
	shown.addChild(new Spacer(1));
	const words = heading === undefined ? text : `${heading}\n\n${text}`;
	shown.addChild(new Markdown(words, 1, 0, getMarkdownTheme()));
	return shown;
}

/**
 * Whether a line is the person's: typed in the session's terminal, or
 * sent to it by a client, but not the first words a host hands a
 * conversation it starts, which a program wrote.
 */
function typedBy(
	event: Pick<InputEvent, "source">,
	session: SessionRef,
): boolean {
	if (event.source === "extension") return false;
	if (event.source !== "rpc" || !hosted()) return true;
	const first = firstPromptSlot(session);
	return !(first.hasInitialWords === true && !first.ran);
}

/**
 * A finished reply's text blocks, each trimmed as the screen is handed
 * it; nothing for a message that called a tool, was cut short or holds
 * no words, which is no reply to read again.
 */
function replyBlocks(message: AssistantMessage): string[] | undefined {
	if (message.stopReason !== "stop") return undefined;
	const blocks: string[] = [];
	for (const part of message.content) {
		if (part.type === "toolCall") return undefined;
		if (part.type === "text" && part.text.trim() !== "")
			blocks.push(part.text.trim());
	}
	return blocks.length > 0 ? blocks : undefined;
}

/** The id of the newest reply in the log, looked for near its end. */
function lastReplyId(ctx: ExtensionContext): string | undefined {
	const sessions = ctx.sessionManager;
	let entry = sessions.getLeafEntry();
	for (let back = 0; entry !== undefined && back < LOOK_BACK; back++) {
		if (entry.type === "message" && entry.message.role === "assistant")
			return entry.id;
		entry =
			entry.parentId === null ? undefined : sessions.getEntry(entry.parentId);
	}
	return undefined;
}

/** The log entry a piece of markdown is drawn from, where pi says it. */
function entryOf(shown: object): string | undefined {
	const id: unknown = Reflect.get(shown, "messageId");
	return typeof id === "string" ? id : undefined;
}
