/**
 * A finished reply is read again only in a session the switch names,
 * in a run a line of the person's started or joined, when it is long
 * enough and the run would otherwise end; the draft stays off the
 * screen, and is shown after all where no second reply comes.
 * `tests/screen/a-reply-is-read-again.test.ts` holds the same on a
 * real screen.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import conventionContext from "../../../extensions/convention-context/index.ts";
import {
	KEPT_ENTRY,
	REPLACED_ENTRY,
	rereadSwitch,
	WRITING,
} from "../../../extensions/convention-context/reread.ts";
import {
	REREAD_MIN_WORDS,
	REREAD_TYPE,
	rereadNote,
} from "../../../lib/prose/reread.ts";

const ORIGINAL = process.env.XDG_STATE_HOME;
let state: string;

beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "reread-"));
	process.env.XDG_STATE_HOME = state;
});

afterEach(() => {
	if (ORIGINAL === undefined) delete process.env.XDG_STATE_HOME;
	else process.env.XDG_STATE_HOME = ORIGINAL;
	rmSync(state, { recursive: true, force: true });
});

/** Write the switch as `text`. */
function switchSays(text: string): void {
	mkdirSync(dirname(rereadSwitch()), { recursive: true });
	writeFileSync(rereadSwitch(), text);
}

type Handler = (event: unknown, ctx: unknown) => unknown;
type Transformer = (markdown: string, shown: object) => string;

/** A log entry, as far as the extension reads one. */
interface Entry {
	readonly id: string;
	readonly parentId: string | null;
	readonly type: string;
	readonly customType?: string;
	readonly data?: unknown;
	readonly message?: { readonly role: string };
}

/** What the extension asks of a run that would end. */
interface Asked {
	readonly entries?: {
		type: string;
		customType: string;
		data?: unknown;
		content?: string;
		display?: boolean;
	}[];
	readonly continue?: boolean;
}

/** One session with the extension loaded, driven as pi would drive it. */
class Session {
	readonly #handlers = new Map<string, Handler[]>();
	readonly #log: Entry[] = [];
	#transformer: Transformer = (markdown) => markdown;
	/** Whether a line of the person's waits for the run to take it. */
	pending = false;
	mode = "tui";
	readonly id = "s1";

	constructor() {
		const pi = {
			on: (event: string, handler: Handler) => {
				this.#handlers.set(event, [
					...(this.#handlers.get(event) ?? []),
					handler,
				]);
			},
			events: { on: () => {} },
			exec: async () => ({ stdout: "", stderr: "", code: 1 }),
			registerMarkdownTransformer: (transformer: Transformer) => {
				this.#transformer = transformer;
			},
			registerEntryRenderer: () => {},
			appendEntry: (customType: string, data: unknown) => {
				this.#append({ type: "custom", customType, data });
			},
		} as unknown as ExtensionAPI;
		conventionContext(pi);
		// A pi is held to ask only once it has been seen to settle a run.
		this.settle();
	}

	#append(entry: Omit<Entry, "id" | "parentId">): string {
		const id = `e${this.#log.length}`;
		this.#log.push({ ...entry, id, parentId: this.#log.at(-1)?.id ?? null });
		return id;
	}

	#ctx() {
		return {
			mode: this.mode,
			hasUI: true,
			ui: { notify: () => {} },
			hasPendingMessages: () => this.pending,
			sessionManager: {
				getSessionId: () => this.id,
				getBranch: () => this.#log,
				getLeafEntry: () => this.#log.at(-1),
				getEntry: (id: string) => this.#log.find((entry) => entry.id === id),
			},
		};
	}

	#fire(event: string, payload: unknown): unknown {
		return (this.#handlers.get(event) ?? [])
			.map((handler) => handler(payload, this.#ctx()))
			.find((said) => said !== undefined);
	}

	/** A line arrives, typed by the person unless `source` says otherwise. */
	line(source = "interactive"): void {
		this.#fire("input", { source, text: "go" });
		this.#fire("before_agent_start", { messageType: "user", prompt: "go" });
	}

	/** The model answers `text`, calling a tool where `tool` is set. */
	answers(text: string, tool = false): string {
		const content = [
			{ type: "text", text },
			...(tool ? [{ type: "toolCall", name: "read" }] : []),
		];
		const message = {
			role: "assistant",
			stopReason: tool ? "toolUse" : "stop",
			content,
		};
		this.#fire("message_end", { message });
		return this.#append({ type: "message", message });
	}

	/**
	 * The run comes to its end: what the extension asks of it, if
	 * anything, its entries kept in the log as pi keeps them.
	 */
	ends(already: { continue?: boolean } = {}): Asked {
		const said = (this.#fire("agent_before_settle", {
			outcome: "completed",
			entries: [],
			continue: already.continue ?? false,
		}) ?? {}) as Asked;
		for (const entry of said.entries ?? []) this.#append(entry);
		return said;
	}

	settle(): void {
		this.#fire("agent_settled", { aborted: false });
	}

	/** A fresh look at the log, as a session opening it takes. */
	opens(): void {
		this.#fire("session_start", { reason: "resume" });
	}

	/** What the screen draws for `markdown`, streaming or done, or read from entry `id`. */
	draws(markdown: string, how: { streaming?: boolean; id?: string } = {}) {
		return this.#transformer(markdown, {
			messageType: "assistant",
			isStreaming: how.streaming ?? false,
			availableWidth: 80,
			...(how.id === undefined ? {} : { messageId: how.id }),
		});
	}

	/** The entries of `customType` in the log. */
	kept(customType: string): Entry[] {
		return this.#log.filter((entry) => entry.customType === customType);
	}
}

/** A reply long enough to be read again. */
const LONG = Array.from({ length: REREAD_MIN_WORDS }, (_, n) => `w${n}`).join(
	" ",
);

describe("a long reply to a line the person typed, in a switched session", () => {
	it("is asked to be read again, out of sight, and the run goes on", () => {
		switchSays("s1 Ada\n");
		const session = new Session();
		session.line();
		const draft = session.answers(LONG);

		const said = session.ends();

		expect(said).toMatchObject({ continue: true });
		expect(said.entries).toEqual([
			{ type: "custom", customType: REPLACED_ENTRY, data: { draft } },
			{
				type: "custom_message",
				customType: REREAD_TYPE,
				content: rereadNote("Ada"),
				display: false,
			},
		]);
	});

	it("is asked once, however long the second reply", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line();
		session.answers(LONG);
		session.ends();
		session.answers(`${LONG} again`);

		expect(session.ends()).toEqual({});
	});

	it("stays off the screen while it streams and once it is done", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line();

		expect(session.draws("w0 w1", { streaming: true })).toBe(WRITING);
		session.answers(LONG);
		expect(session.draws(LONG)).toBe("");
		session.ends();
		expect(session.draws("the second", { streaming: true })).toBe("the second");
		session.answers("the second");
		session.settle();

		expect(session.draws(LONG)).toBe("");
		expect(session.draws("the second")).toBe("the second");
		expect(session.kept(KEPT_ENTRY)).toEqual([]);
	});

	it("stays off the screen of a session that opens the log later", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line();
		const draft = session.answers(LONG);
		session.ends();
		const second = session.answers("the second");
		session.settle();

		session.opens();

		expect(session.draws(LONG, { id: draft })).toBe("");
		expect(session.draws("the second", { id: second })).toBe("the second");
	});

	it("is shown after all when the run ends with no second reply", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line();
		session.answers(LONG);
		session.ends();

		session.settle();

		expect(session.kept(KEPT_ENTRY).map((entry) => entry.data)).toEqual([
			{ text: LONG },
		]);
	});

	it("is shown after all when the run goes on for another reason", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line();
		const draft = session.answers(LONG);

		expect(session.ends({ continue: true })).toEqual({});

		expect(session.kept(KEPT_ENTRY).map((entry) => entry.data)).toEqual([
			{ draft, text: LONG },
		]);
	});
});

describe("a reply left as it was", () => {
	it("is any in a session no switch names", () => {
		switchSays("s2 Ada\n");
		const session = new Session();
		session.line();
		session.answers(LONG);

		expect(session.ends()).toEqual({});
		expect(session.draws(LONG)).toBe(LONG);
		expect(session.draws("w0", { streaming: true })).toBe("w0");
	});

	it("is one to a run no line of the person's started", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line("extension");
		session.answers(LONG);

		expect(session.ends()).toEqual({});
		expect(session.draws(LONG)).toBe(LONG);
	});

	it("is a short one", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line();
		session.answers("yes, it is done");

		expect(session.ends()).toEqual({});
		expect(session.draws("yes, it is done")).toBe("yes, it is done");
	});

	it("is words said before a tool is called", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line();
		session.answers(LONG, true);

		expect(session.draws(LONG)).toBe(LONG);
	});

	it("is one written while another line of the person's waits", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line();
		session.pending = true;
		session.answers(LONG);

		expect(session.ends()).toEqual({});
		expect(session.draws(LONG)).toBe(LONG);
	});

	it("is one nobody can read: a print run's", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.mode = "print";
		session.line();
		session.answers(LONG);

		expect(session.ends()).toEqual({});
	});

	it("is one in a run after the person's, which a peer started", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.line();
		session.answers("yes");
		session.ends();
		session.settle();
		session.line("extension");
		session.answers(LONG);

		expect(session.ends()).toEqual({});
	});
});
