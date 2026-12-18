/**
 * A finished reply is read again only in a session the switch names,
 * in a run a line of the person's started or joined, when it is long
 * enough and the run would otherwise end; the draft stays off the
 * screen, and is shown after all where no second reply takes its
 * place. Until the second reply is written no tool runs, and a reply
 * that closes on a line a harness reads is left as it was.
 * `tests/screen/a-reply-is-read-again.test.ts` holds the first of
 * these on a real screen.
 *
 * The session here is a stand-in: it fires what pi fires, in pi's
 * order, and hands the screen's hook an entry's id as pi 1.5 does when
 * it draws from a log.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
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
	REREAD_WRITES_ONLY,
	rereadNote,
} from "../../../lib/prose/reread.ts";
import { installTestHost } from "../../support/session-host.ts";

const ORIGINAL = process.env.XDG_STATE_HOME;
let state: string;

beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "reread-"));
	process.env.XDG_STATE_HOME = state;
	vi.useFakeTimers();
});

afterEach(() => {
	vi.useRealTimers();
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

/** How a run comes to its end. */
interface Ending {
	/** Another handler has already asked for the run to go on. */
	readonly continue?: boolean;
	readonly outcome?: "completed" | "aborted" | "error";
	/** A later handler's entries take the place of the extension's. */
	readonly dropped?: boolean;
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
	readonly warnings: string[] = [];

	/** `fresh` is a pi not yet seen to settle a run. */
	constructor(fresh = false) {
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
		if (!fresh) this.settle();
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
			ui: { notify: (text: string) => this.warnings.push(text) },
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

	/** The person types a line with no run under way, which starts none yet. */
	types(): void {
		this.#fire("input", { source: "interactive", text: "go" });
	}

	/** The person types a line while a run is under way, which joins it. */
	joins(): void {
		this.#fire("input", {
			source: "interactive",
			text: "and this",
			streamingBehavior: "steer",
		});
	}

	/** A run starts: on a user message, or on a message of the harness's. */
	starts(messageType: "user" | "custom" = "user"): void {
		this.#fire("before_agent_start", { messageType, prompt: "go" });
	}

	/** The person types a line and it starts a run. */
	line(): void {
		this.types();
		this.starts();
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
	ends(how: Ending = {}): Asked {
		const said = (this.#fire("agent_before_settle", {
			outcome: how.outcome ?? "completed",
			entries: [],
			continue: how.continue ?? false,
		}) ?? {}) as Asked;
		if (how.dropped) this.#append({ type: "custom_message" });
		else for (const entry of said.entries ?? []) this.#append(entry);
		return said;
	}

	/** The model calls a tool: what the extension says of letting it run. */
	calls(): unknown {
		this.answers("", true);
		return this.#fire("tool_call", {
			toolName: "read",
			toolCallId: "t1",
			input: {},
		});
	}

	/**
	 * A script the session started earlier calls a tool: pi names the
	 * call that made it, and keeps neither in the log.
	 */
	scriptCalls(): unknown {
		return this.#fire("tool_call", {
			toolName: "read",
			toolCallId: "t0/1",
			parentToolCallId: "t0",
			input: {},
		});
	}

	/** A tool's result, or what it was refused with, enters the log. */
	results(): void {
		this.#append({ type: "message", message: { role: "toolResult" } });
	}

	/** A line of the person's that joined the run is handed to the model. */
	hearsLine(): void {
		this.#append({ type: "message", message: { role: "user" } });
	}

	/** A peer's message is handed to the model. */
	hearsPeer(): void {
		this.#append({ type: "custom_message", customType: "mesh" });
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

	/** What the entries of `customType` in the log hold. */
	kept(customType: string): unknown[] {
		return this.#log
			.filter((entry) => entry.customType === customType)
			.map((entry) => entry.data);
	}
}

/** A reply long enough to be read again. */
const LONG = Array.from({ length: REREAD_MIN_WORDS }, (_, n) => `w${n}`).join(
	" ",
);

/** A second reply, of other words and enough of them. */
const SECOND = `${LONG} mended`;

/** A switched session whose person has typed a line that started a run. */
function underWay(): Session {
	switchSays("all Ada\n");
	const session = new Session();
	session.line();
	return session;
}

describe("a long reply to a line the person typed, in a switched session", () => {
	it("is asked to be read again, out of sight, and the run goes on", () => {
		switchSays("s1 Ada\n");
		const session = new Session();
		session.line();
		session.answers(LONG);

		expect(session.ends()).toEqual({
			entries: [
				{
					type: "custom_message",
					customType: REREAD_TYPE,
					content: rereadNote("Ada"),
					display: false,
				},
			],
			continue: true,
		});
	});

	it("is asked once, however long the second reply", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();
		session.answers(SECOND);

		expect(session.ends()).toEqual({});
	});

	it("stays off the screen while it streams and once it is done", () => {
		const session = underWay();

		expect(session.draws("w0 w1", { streaming: true })).toBe(WRITING);
		const draft = session.answers(LONG);
		expect(session.draws(LONG)).toBe("");
		session.ends();
		expect(session.draws("the", { streaming: true })).toBe("the");
		session.answers(SECOND);
		session.settle();

		expect(session.draws(LONG)).toBe("");
		expect(session.draws(SECOND)).toBe(SECOND);
		expect(session.kept(KEPT_ENTRY)).toEqual([]);
		expect(session.kept(REPLACED_ENTRY)).toEqual([{ draft, text: LONG }]);
	});

	it("stays off the screen of a session that opens the log later", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.ends();
		const second = session.answers(SECOND);
		session.settle();

		session.opens();

		expect(session.draws(LONG, { id: draft })).toBe("");
		expect(session.draws(SECOND, { id: second })).toBe(SECOND);
	});

	it("is asked again in the person's next run", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();
		session.answers(SECOND);
		session.settle();
		session.line();
		session.answers(`${LONG} next`);

		expect(session.ends()).toMatchObject({ continue: true });
	});
});

describe("while a reply is written again", () => {
	const REFUSED = { block: true, reason: REREAD_WRITES_ONLY };

	it("no tool runs", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();

		expect(session.calls()).toEqual(REFUSED);
	});

	it("no tool runs after one was refused", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();
		session.calls();
		session.results();

		expect(session.calls()).toEqual(REFUSED);
	});

	it("a script under way since before the ask calls its tools", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();

		expect(session.scriptCalls()).toBeUndefined();
		expect(session.calls()).toEqual(REFUSED);
	});

	it("a tool runs again once the second reply is written", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();
		session.answers(SECOND);

		expect(session.calls()).toBeUndefined();
	});

	it("a tool runs once a line of the person's has joined the run", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();
		session.joins();
		session.hearsLine();

		expect(session.calls()).toBeUndefined();
	});

	it("a tool runs once a peer's message has come", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();
		session.hearsPeer();

		expect(session.calls()).toBeUndefined();
	});

	it("a tool runs where another handler's entries took the ask's place", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends({ dropped: true });

		expect(session.calls()).toBeUndefined();
	});
});

describe("a run nothing was asked of", () => {
	it("runs its tools", () => {
		const session = underWay();

		expect(session.calls()).toBeUndefined();
	});

	it("runs its tools in the person's next run, after one read again", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();
		session.answers(SECOND);
		session.settle();
		session.line();

		expect(session.calls()).toBeUndefined();
	});
});

describe("a second reply that says the draft again word for word", () => {
	it("is drawn, not kept off the screen with it", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();
		session.answers(LONG);
		session.settle();

		expect(session.draws(LONG)).toBe(LONG);
		expect(session.kept(KEPT_ENTRY)).toEqual([]);
	});
});

describe("a draft held back that nothing took the place of", () => {
	it("is shown after all when the run ends with no second reply", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.ends();

		session.settle();

		expect(session.kept(KEPT_ENTRY)).toEqual([{ draft, text: LONG }]);
		expect(session.kept(REPLACED_ENTRY)).toEqual([]);
	});

	it("is shown after all when the second reply is a remark, not a reply", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.ends();
		session.answers("Understood, sending it.");
		session.settle();

		expect(session.kept(KEPT_ENTRY)).toEqual([{ draft, text: LONG }]);
	});

	it("is shown after all when the next reply answers a peer's message that came since", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.ends();
		session.hearsPeer();
		session.answers(SECOND);

		expect(session.kept(KEPT_ENTRY)).toEqual([{ draft, text: LONG }]);
		expect(session.kept(REPLACED_ENTRY)).toEqual([]);
		session.settle();
		expect(session.kept(KEPT_ENTRY)).toHaveLength(1);
	});

	it("is shown after all when the run goes on for another reason", () => {
		const session = underWay();
		const draft = session.answers(LONG);

		expect(session.ends({ continue: true })).toEqual({});

		expect(session.kept(KEPT_ENTRY)).toEqual([{ draft, text: LONG }]);
	});

	it.each(["aborted", "error"] as const)(
		"is shown after all, unasked, when the run ends %s",
		(outcome) => {
			const session = underWay();
			const draft = session.answers(LONG);

			expect(session.ends({ outcome })).toEqual({});

			expect(session.kept(KEPT_ENTRY)).toEqual([{ draft, text: LONG }]);
		},
	);

	it("is shown after all, unasked, when a line of the person's came as it ended", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.pending = true;

		expect(session.ends()).toEqual({});

		expect(session.kept(KEPT_ENTRY)).toEqual([{ draft, text: LONG }]);
	});

	it("is shown after all when the run went on past it to another answer", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.answers("and one thing more");

		expect(session.kept(KEPT_ENTRY)).toEqual([{ draft, text: LONG }]);
		expect(session.draws("and one thing more")).toBe("and one thing more");
	});

	it("is shown after all when another handler's entries took the ask's place", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.ends({ dropped: true });

		session.answers(SECOND);

		expect(session.kept(KEPT_ENTRY)).toEqual([{ draft, text: LONG }]);
		expect(session.kept(REPLACED_ENTRY)).toEqual([]);
		expect(session.ends()).toMatchObject({ continue: true });
	});

	it("is shown after all when the next run starts and pi never settled its own", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.ends();

		session.line();

		expect(session.kept(KEPT_ENTRY)).toEqual([{ draft, text: LONG }]);
		session.answers(`${LONG} next`);
		expect(session.ends()).toMatchObject({ continue: true });
	});

	it("is shown once, by its entry, in a session that opens the log later", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.ends();
		session.settle();

		session.opens();

		expect(session.draws(LONG, { id: draft })).toBe("");
	});
});

describe("a later reply that says a draft read again word for word", () => {
	it("is drawn", () => {
		const session = underWay();
		session.answers(LONG);
		session.ends();
		session.answers(SECOND);
		session.settle();
		session.starts("custom");

		session.answers(LONG);

		expect(session.draws(LONG)).toBe(LONG);
	});
});

describe("a draft whose pi died before the second reply", () => {
	it("is drawn by a session that opens the log later", () => {
		const session = underWay();
		const draft = session.answers(LONG);
		session.ends();

		session.opens();

		expect(session.draws(LONG, { id: draft })).toBe(LONG);
		expect(session.kept(KEPT_ENTRY)).toEqual([]);
	});
});

describe("a line the person typed while a run was under way", () => {
	it("makes the run theirs, though a peer started it", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.starts("custom");
		session.joins();
		session.answers(LONG);

		expect(session.ends()).toMatchObject({ continue: true });
	});
});

describe("a reply left as it was", () => {
	it.each(["reread", "read-again"])(
		"is any where only %s, a name of the switch that older harnesses read, names the session",
		(name) => {
			const earlier = join(dirname(rereadSwitch()), name);
			mkdirSync(dirname(earlier), { recursive: true });
			writeFileSync(earlier, "all Ada\n");
			const session = new Session();
			session.line();
			session.answers(LONG);

			expect(session.ends()).toEqual({});
			expect(session.draws(LONG)).toBe(LONG);
		},
	);

	it("is any in a session no switch names", () => {
		switchSays("s2 Ada\n");
		const session = new Session();
		session.line();
		session.answers(LONG);

		expect(session.ends()).toEqual({});
		expect(session.draws(LONG)).toBe(LONG);
		expect(session.draws("w0", { streaming: true })).toBe("w0");
	});

	it("is one to a run a peer started", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.starts("custom");
		session.answers(LONG);

		expect(session.ends()).toEqual({});
		expect(session.draws(LONG)).toBe(LONG);
	});

	it("is one to a run a peer started after the person's own", () => {
		const session = underWay();
		session.answers("yes");
		session.ends();
		session.settle();
		session.starts("custom");
		session.answers(LONG);

		expect(session.ends()).toEqual({});
	});

	it("is one to a run that started long after a typed line that started none", () => {
		switchSays("all Ada\n");
		const session = new Session();
		session.types();
		vi.advanceTimersByTime(11_000);
		session.starts();
		session.answers(LONG);

		expect(session.ends()).toEqual({});
	});

	it("is a short one", () => {
		const session = underWay();
		session.answers("yes, it is done");

		expect(session.ends()).toEqual({});
		expect(session.draws("yes, it is done")).toBe("yes, it is done");
	});

	it("is one that closes on a line a harness reads", () => {
		const asking = `${LONG}\n\nNeeds you: which of the two`;
		const session = underWay();
		session.answers(asking);

		expect(session.ends()).toEqual({});
		expect(session.draws(asking)).toBe(asking);
		expect(session.kept(KEPT_ENTRY)).toEqual([]);
	});

	it("is words said before a tool is called, and the short answer after", () => {
		const session = underWay();
		session.answers(LONG, true);
		session.answers("done");

		expect(session.ends()).toEqual({});
		expect(session.draws(LONG)).toBe(LONG);
		expect(session.kept(KEPT_ENTRY)).toEqual([]);
	});

	it("is one written while another line of the person's waits", () => {
		const session = underWay();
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

	it("is one in a hosted conversation, whose agent writes no second reply", () => {
		switchSays("all Ada\n");
		const session = new Session();
		// Installed once the session stands: a host hands an extension
		// its session as it registers, which this stand-in does not.
		const host = installTestHost();
		try {
			session.line();
			session.answers(LONG);

			expect(session.ends()).toEqual({});
			expect(session.draws(LONG)).toBe(LONG);
		} finally {
			host.dispose();
		}
	});

	it("is one in the first run of a pi not yet seen to settle a run", () => {
		switchSays("all Ada\n");
		const session = new Session(true);
		session.line();
		session.answers(LONG);

		expect(session.ends()).toEqual({});
		expect(session.draws(LONG)).toBe(LONG);
	});
});

describe("a switch line for the session that names no reader", () => {
	it("is passed over and said once", () => {
		switchSays("s1 Ada; and then some\n");
		const session = new Session();
		session.line();
		session.answers(LONG);
		expect(session.ends()).toEqual({});
		session.settle();
		session.line();

		expect(session.warnings).toEqual([
			"The reread switch has a line for this session that names no reader, so it was passed over: s1 Ada; and then some",
		]);
	});
});
