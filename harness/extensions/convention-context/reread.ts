/**
 * Having a switched session read its finished reply again, as its
 * person will, before that person sees it (lib/prose/reread.ts says
 * what is asked and why it is a turn of its own): the wiring, the
 * switch, and what the screen shows meanwhile.
 *
 * Off unless `~/.local/state/pi/agentic-harness.pi/convention-context/reread`
 * names the session on a line, by its id or as `all`, followed by the
 * reader's name, as the reply note's switch does:
 *
 *   all Ada
 *
 * Only a run a line of the person's started or joined is read again,
 * since a run a peer or a finished job woke writes to nobody waiting,
 * and only a reply of some length. When such a run comes to its end,
 * the session is asked once, in a message kept out of sight, to read
 * its draft as its reader will and write it again; the second reply is
 * the one the person reads.
 *
 * The draft is kept off the screen, since a reply that is read and
 * then changes is worse than one that takes longer. While a reply
 * streams in such a run a line stands in its place, and a draft that
 * was read again draws nothing, in the session that wrote it and in
 * any that opens the log later. The log and the model keep both. A
 * draft held back whose second reply never came (the run was stopped,
 * or went on for another reason) is shown after all, as an entry of
 * its own.
 */

import type { AssistantMessage } from "@earendil-works/pi-ai";
import {
	type ExtensionAPI,
	type ExtensionContext,
	getMarkdownTheme,
} from "@earendil-works/pi-coding-agent";
import { Container, Markdown, Spacer } from "@earendil-works/pi-tui";
import { isRecord } from "../../lib/internal/record.ts";
import { noteSwitch } from "../../lib/prose/reply-note.ts";
import {
	earnsReread,
	REREAD_TYPE,
	rereadNote,
} from "../../lib/prose/reread.ts";
import {
	READ_MODES,
	type SessionIds,
	switchFile,
	switchText,
} from "./switched.ts";

/** What the switch is called. */
const SWITCH = "reread";

/** The switch naming the sessions whose replies are read again, and their reader. */
export function rereadSwitch(): string {
	return switchFile(SWITCH);
}

/** The entry naming a draft its second reply took the place of. */
export const REPLACED_ENTRY = "reread-replaced";

/** The entry showing a draft whose second reply never came. */
export const KEPT_ENTRY = "reread-kept";

/** What stands on screen where a reply streams that may be read again. */
export const WRITING = "_Writing…_";

/** How far back from the log's end the draft is looked for. */
const LOOK_BACK = 12;

/** Most drafts' words remembered, so a redraw keeps them off the screen. */
const TEXTS_KEPT = 200;

/** A reply held back from the screen until it has been read again. */
interface Draft {
	/** Its text blocks, each as the screen is handed it. */
	readonly blocks: readonly string[];
	/** The whole of it, to show if no second reply comes. */
	readonly text: string;
}

/** Have each reply a switched session writes its person read again first. */
export function registerReread(pi: ExtensionAPI, ids: SessionIds): void {
	/** The reader the switch named when the run started. */
	let reader: string | undefined;
	/** Whether a line the person typed started or joined the run. */
	let typed = false;
	/** Whether the run has been asked to read its reply again. */
	let asked = false;
	/** Whether the second reply has come. */
	let replied = false;
	/** Whether this pi has been seen to settle a run, so it will ask. */
	let settles = false;
	let draft: Draft | undefined;
	/** Drafts off the screen: by the entry that holds them, and by their words. */
	const offById = new Set<string>();
	const offByText = new Set<string>();

	const holding = (): boolean =>
		settles && typed && !asked && reader !== undefined;

	/** Keep a draft off the screen through every later redraw. */
	const keepOff = (held: Draft, id: string | undefined): void => {
		if (id !== undefined) offById.add(id);
		for (const block of held.blocks) {
			if (offByText.size >= TEXTS_KEPT) offByText.clear();
			offByText.add(block);
		}
	};

	/** Show a draft no second reply took the place of, once, as an entry. */
	const showAfterAll = (held: Draft, id: string | undefined): void => {
		keepOff(held, id);
		pi.appendEntry(KEPT_ENTRY, {
			...(id === undefined ? {} : { draft: id }),
			text: held.text,
		});
	};

	pi.registerMarkdownTransformer?.((markdown, shown) => {
		if (shown.messageType !== "assistant") return markdown;
		const id = entryOf(shown);
		if (id !== undefined) return offById.has(id) ? "" : markdown;
		if (shown.isStreaming) return holding() ? WRITING : markdown;
		const block = markdown.trim();
		const held = draft?.blocks.includes(block) || offByText.has(block);
		return held ? "" : markdown;
	});

	pi.registerEntryRenderer?.(KEPT_ENTRY, (entry) => {
		const text = isRecord(entry.data) ? entry.data.text : undefined;
		if (typeof text !== "string") return undefined;
		const shown = new Container();
		shown.addChild(new Spacer(1));
		shown.addChild(new Markdown(text, 1, 0, getMarkdownTheme()));
		return shown;
	});

	pi.on("session_start", (_event, ctx) => {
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

	pi.on("input", (event) => {
		if (event.source === "interactive") typed = true;
		return { action: "continue" as const };
	});

	pi.on("before_agent_start", (_event, ctx) => {
		reader = READ_MODES.has(ctx.mode)
			? noteSwitch(switchText(SWITCH), ids(ctx)).reader
			: undefined;
	});

	pi.on("message_end", (event, ctx) => {
		if (event.message.role !== "assistant") return undefined;
		const blocks = replyBlocks(event.message);
		if (asked) {
			replied ||= blocks !== undefined;
			return undefined;
		}
		// The run went on past a draft with no ask made of it.
		if (draft !== undefined) showAfterAll(draft, lastReplyId(ctx));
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
		const id = lastReplyId(ctx);
		const to = reader;
		// The run goes on anyway, or didn't end well: the draft stands.
		if (
			to === undefined ||
			event.outcome !== "completed" ||
			event.continue ||
			ctx.hasPendingMessages()
		) {
			showAfterAll(draft, id);
			draft = undefined;
			return undefined;
		}
		asked = true;
		if (id !== undefined) offById.add(id);
		return {
			entries: [
				...event.entries,
				{
					type: "custom" as const,
					customType: REPLACED_ENTRY,
					data: { draft: id },
				},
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

	pi.on("agent_settled", (_event, ctx) => {
		settles = true;
		if (draft !== undefined) {
			if (asked && replied) keepOff(draft, undefined);
			// Asked, its entry is already named; unasked, it is the newest reply.
			else showAfterAll(draft, asked ? undefined : lastReplyId(ctx));
		}
		typed = false;
		asked = false;
		replied = false;
		draft = undefined;
	});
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
