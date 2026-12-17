/**
 * A session's reading of its own calls: each one that ends is read for
 * a pain and counted, the session is told where its call makes a pain
 * sore, and what it then sends is read for the pain's signature, which
 * says the pain was put to the network. A need the mesh answers by
 * naming a hypha that holds the pain already went to nobody: the pain
 * is kept as held by that hypha, which ends it here as a put does, and
 * the answer is no pain of the send's (`met.ts`).
 *
 * pi says every call's end with `tool_execution_end`, a call stopped
 * before it ran included, which has no `tool_result`. What a send or a
 * sprout sent is read from its `tool_result`, the one event that
 * carries a call's input beside its answer.
 *
 * A program's own pain has no session to tell (`sore.ts`), so a
 * session that could put a need looks, as a call of its own ends that
 * met no pain and no oftener than {@link LOOK_EVERY_MS}, whether one
 * stands on the machine with nobody told, and is told of it.
 *
 * A told session may say the pain was its own doing, by a bash call
 * that only echoes the pain's signature, `mine:` and why
 * (`telling.ts`). The word is read here from that call's
 * `tool_result`, where the session's id is known and the harness
 * itself writes, since a fenced command can write nothing where the
 * count is kept; it is kept under this session alone, and what became
 * of it is said under the echo's own answer.
 *
 * A sore pain's moves are also kept as lines of the mesh's record of
 * strains (`strained.ts`), for a count of a day's strains to read.
 *
 * It hurts nothing: each event is answered at once and with nothing,
 * so no call waits on a file, but for the one echo that is a session's
 * word, which waits on its mark to say what became of it; no model is
 * called and no entry written.
 * Whatever fails is dropped, and what is kept after it goes on being
 * kept. Only a session's end waits on what is still being kept, so a
 * process that goes just after a call leaves its line, and it waits no
 * longer than {@link END_WAIT_MS}: a folder that stopped answering
 * costs lines, never a session its end.
 *
 * A session told of a pain that ends its run with nothing put gives
 * the telling back, so the next session to meet the pain is told. A
 * session whose run had ended by the time its call was counted is not
 * told at all: the words would lie in its transcript until a later
 * run, by when another session has put the pain. A session killed
 * mid-run gives nothing back, and its telling runs out by itself
 * (`PUT_WITHIN_MS`).
 */

import type {
	ExtensionAPI,
	ExtensionContext,
	ToolResultEvent,
} from "@earendil-works/pi-coding-agent";
import { type Pain, painsFolder } from "../../lib/internal/pain/kept.ts";
import {
	cellStarted,
	haltOf,
	heldOf,
	painOf,
	plainWords,
} from "../../lib/internal/pain/met.ts";
import {
	countPain,
	markKept,
	type Owned,
	painOwn,
	painPut,
	programPainFor,
	type Sore,
	tellingBack,
} from "../../lib/internal/pain/sore.ts";
import {
	keepPainMove,
	type Strained,
	soreWhy,
} from "../../lib/internal/pain/strained.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { ownAnswer, tellSore } from "./telling.ts";

/** The tool a session puts a need to the network with. */
const SENDS = "mesh_send";

/** The tools whose words can put a pain: a need sent, or a cell started. */
const PUTS: ReadonlySet<string> = new Set([SENDS, "mesh_sprout"]);

/** The tool a session says a pain was its own doing through. */
const SAYS = "bash";

/** A pain's signature and `mine:`, as a session's word opens. */
const MINE = "(pain-[0-9a-f]{10}) mine:";

/**
 * A command that only echoes a pain's signature, `mine:` and why, in
 * either quotes or bare, with nothing a shell would run in it: a
 * session's word that the pain was its own doing.
 */
const OWN_WORD = new RegExp(
	`^\\s*echo\\s+(?:"${MINE}([^"\\n$\`\\\\]*)"|'${MINE}([^'\\n]*)'|${MINE}([^"'\\n;&|<>$\`\\\\]*))\\s*$`,
	"u",
);

/** A pain's signature, wherever a sent text holds one. */
const SIGNS = /\bpain-[0-9a-f]{10}\b/gu;

/** How much of an answer is read for how it opens. */
const OPENING_MAX = 2048;

/** The longest a session's end waits on what is still being kept. */
const END_WAIT_MS = 2000;

/**
 * How long a session leaves between its looks for a program's pain
 * that stands with nobody told: a look lists one folder, and a pain a
 * program said waits at most this long on a session that is working.
 */
const LOOK_EVERY_MS = 5 * 60_000;

/** The reading, as far as anything outside follows it. */
export interface OwnPain {
	/** Settles once every call judged so far is kept; for a test. */
	counted(): Promise<void>;
}

/** The opening of the first text an answer's content holds. */
function openingOf(content: unknown): string {
	if (!Array.isArray(content)) return "";
	for (const part of content) {
		if (
			isRecord(part) &&
			part.type === "text" &&
			typeof part.text === "string"
		) {
			return part.text.slice(0, OPENING_MAX);
		}
	}
	return "";
}

/** The session's id, or nothing where the session can no longer say. */
function sessionOf(ctx: ExtensionContext): string | undefined {
	try {
		return ctx.sessionManager.getSessionId();
	} catch {
		// A context the session replaced throws on use.
		return undefined;
	}
}

/** Whether the session's run is being stopped, as far as it can say. */
function stopping(ctx: ExtensionContext): boolean {
	try {
		return ctx.signal?.aborted === true;
	} catch {
		// A context the session replaced throws on use: no stop is known.
		return false;
	}
}

/** Whether the session is in no run, as far as it can say. */
function atRest(ctx: ExtensionContext): boolean {
	try {
		return ctx.isIdle();
	} catch {
		// A context the session replaced is in no run of this session's.
		return true;
	}
}

/** Settles after `ms`, holding no process open meanwhile. */
function after(ms: number): Promise<void> {
	return new Promise((done) => {
		setTimeout(done, ms).unref();
	});
}

/** Whether this session could put a need to the network. */
function canPut(pi: ExtensionAPI): boolean {
	try {
		return pi.getActiveTools().includes(SENDS);
	} catch {
		// A pi that can't say what it holds is asked nothing more.
		return false;
	}
}

/** The words a put's call sent, by the fields either tool sends them in. */
function sentWords(input: unknown): string {
	if (!isRecord(input)) return "";
	// The mesh carries what a send is about only for a need.
	const toNeed =
		typeof input.to === "string" &&
		input.to.split(",").some((one) => one.trim() === "need");
	return [input.text, toNeed ? input.about : undefined, input.words]
		.filter((one): one is string => typeof one === "string")
		.join("\n");
}

/** The pain a command's call says was its session's own doing, and why. */
function ownWord(input: unknown): { sign: string; why: string } | undefined {
	if (!isRecord(input) || typeof input.command !== "string") return undefined;
	const said = OWN_WORD.exec(input.command);
	const sign = said?.[1] ?? said?.[3] ?? said?.[5];
	const why = plainWords(said?.[2] ?? said?.[4] ?? said?.[6] ?? "");
	return sign === undefined || why === "" ? undefined : { sign, why };
}

/** The peers a send says it reached, where it says. */
function reachedBy(details: unknown): string[] {
	if (!isRecord(details) || !Array.isArray(details.reached)) return [];
	return details.reached.filter(
		(one): one is string => typeof one === "string",
	);
}

/** Read this session's own calls for pains; see the module comment. */
export function registerOwnPain(pi: ExtensionAPI): OwnPain {
	let keeping: Promise<void> = Promise.resolve();
	/** The pains this session was told of and has not yet put. */
	const told = new Map<string, Strained>();
	/** When this session last looked for a program's pain. */
	let looked = 0;
	/** Where this session's replay last halted at a conflict, if it stands. */
	let halted: string | undefined;

	/** Do `next` once all before it is kept; what it throws is dropped. */
	const then = (next: () => Promise<void>) => {
		keeping = keeping.then(next).catch(() => {
			// Dropped, as the module comment says: the chain goes on.
		});
	};

	/** Tell `session` of `sore`, which its mark says it is the one told of. */
	const tell = async (sore: Sore, session: string, ctx: ExtensionContext) => {
		if (sore.fresh) {
			await keepPainMove(sore, { moved: "stands", why: soreWhy(sore) });
		}
		// A run that ended meanwhile reads nothing: the telling is unmade.
		if (atRest(ctx) || !tellSore(pi, sore)) {
			await tellingBack(painsFolder(), sore.sign, session, "unread");
			return;
		}
		told.set(sore.sign, { kind: sore.kind, sign: sore.sign });
	};

	/** Count `row`, and tell this session where it makes its pain sore. */
	const counted = async (row: Pain, puts: boolean, ctx: ExtensionContext) => {
		const sore = await countPain(painsFolder(), row, puts);
		if (sore) await tell(sore, row.session, ctx);
	};

	/** Tell `session` of a program's pain that stands with nobody told. */
	const lookedFor = async (session: string, ctx: ExtensionContext) => {
		const sore = await programPainFor(painsFolder(), session, Date.now());
		if (sore) await tell(sore, session, ctx);
	};

	/** Give back what `session` was told of and did not put. */
	const givenBack = async (session: string) => {
		for (const [sign, pain] of [...told]) {
			// Nothing is given back of a pain another session put meanwhile,
			// or was told of in this one's place.
			if (!(await tellingBack(painsFolder(), sign, session))) continue;
			await keepPainMove(pain, {
				moved: "unneeded",
				why: "the session told of it ended its run with nothing put",
			});
		}
		told.clear();
	};

	/**
	 * Keep `put` as the send that put the pain `sign`, where it is sore.
	 * One the mesh answered by naming the hypha that holds the pain
	 * already went to nobody, and is kept as held by it.
	 */
	const putKept = async (
		sign: string,
		put: {
			at: string;
			session: string;
			to: string[];
			held?: string;
			cell?: string;
		},
	) => {
		const before = await markKept(painsFolder(), sign);
		if (!(await painPut(painsFolder(), sign, put))) return;
		told.delete(sign);
		// The first send is the put; one after it says nothing new.
		if (before === undefined || before.put !== undefined) return;
		if (put.held !== undefined) {
			await keepPainMove(before, {
				moved: "unneeded",
				held: true,
				why: `hypha ${put.held} holds it already`,
			});
			return;
		}
		const took = put.to[0];
		await keepPainMove(before, {
			moved: "needed",
			...(took !== undefined && { took }),
		});
	};

	/** Keep `session`'s word that the pain `sign` was its own doing. */
	const ownKept = async (
		sign: string,
		why: string,
		session: string,
	): Promise<Owned> => {
		const pain = told.get(sign) ?? (await markKept(painsFolder(), sign));
		const at = new Date().toISOString();
		const became = await painOwn(painsFolder(), sign, { at, session, why });
		if (became !== "kept") return became;
		told.delete(sign);
		if (pain !== undefined) {
			await keepPainMove(pain, {
				moved: "unneeded",
				why: "the session told of it said it was its own doing",
			});
		}
		return became;
	};

	pi.on("tool_execution_end", async (event, ctx) => {
		const call = {
			tool: event.toolName,
			isError: event.isError,
			ran: event.durationMs !== undefined,
			stopped: stopping(ctx),
			text: openingOf(
				isRecord(event.result) ? event.result.content : undefined,
			),
		};
		const met = painOf(call, halted);
		// Whatever the work tool answers next is where its replay stands:
		// a halt to be known again, or anything else, which ends that halt.
		if (event.toolName === "work") halted = haltOf(call);
		const puts = canPut(pi);
		const now = Date.now();
		// A call that went as asked is the moment to look for a program's
		// pain: one that met a pain may be told of its own.
		const looks =
			met === undefined &&
			puts &&
			!stopping(ctx) &&
			now - looked >= LOOK_EVERY_MS;
		const session = met !== undefined || looks ? sessionOf(ctx) : undefined;
		if (session === undefined) return undefined;
		if (met === undefined) {
			looked = now;
			then(() => lookedFor(session, ctx));
			return undefined;
		}
		const row = { ...met, at: new Date(now).toISOString(), session };
		then(() => counted(row, puts, ctx));
		return undefined;
	});

	/**
	 * Where `event` is this session's word that a pain was its own
	 * doing, keep it and answer what became of it under the echo's own
	 * answer; nothing for any other command.
	 */
	const ownSaid = async (event: ToolResultEvent, ctx: ExtensionContext) => {
		const word = event.isError ? undefined : ownWord(event.input);
		const session = word === undefined ? undefined : sessionOf(ctx);
		if (word === undefined || session === undefined) return undefined;
		// After the calls before it are kept, so its own telling is there.
		const became = await new Promise<Owned>((done) => {
			then(() =>
				ownKept(word.sign, word.why, session).then(done, () => done("unkept")),
			);
		});
		const answer = {
			type: "text" as const,
			text: ownAnswer(word.sign, became),
		};
		return { content: [...event.content, answer] };
	};

	pi.on("tool_result", async (event, ctx) => {
		if (event.toolName === SAYS) return ownSaid(event, ctx);
		if (!PUTS.has(event.toolName)) return undefined;
		const signs: readonly string[] = sentWords(event.input).match(SIGNS) ?? [];
		const session = sessionOf(ctx);
		if (signs.length === 0 || session === undefined) return undefined;
		const sent = {
			tool: event.toolName,
			isError: false,
			ran: true,
			stopped: false,
			text: openingOf(event.content),
		};
		// A need the mesh sent to nobody because a hypha holds its pain
		// already is that pain's answer, and of no other the text names.
		// The mesh answers it as an error, as any send that went nowhere.
		const held = heldOf(sent);
		const at = new Date().toISOString();
		if (held !== undefined) {
			if (!signs.includes(held.sign)) return undefined;
			const { hypha, cell } = held;
			const put = { at, session, to: [], held: hypha, ...(cell && { cell }) };
			then(() => putKept(held.sign, put));
			return undefined;
		}
		// A need the mesh started a cell for was put, to that cell, though
		// the mesh gives its answer as an error since no live cell was sent
		// it. Any other send that went nowhere put nothing.
		const started = cellStarted(sent);
		if (!started && (event.isError || painOf(sent))) return undefined;
		const put = { at, session, to: started ? [] : reachedBy(event.details) };
		for (const sign of new Set(signs)) then(() => putKept(sign, put));
		return undefined;
	});

	pi.on("agent_end", async (_event, ctx) => {
		const session = sessionOf(ctx);
		// After the run's last calls are kept, so a put among them counts.
		if (session !== undefined) then(() => givenBack(session));
		return undefined;
	});
	pi.on("session_shutdown", async (event, ctx) => {
		const session = sessionOf(ctx);
		if (session !== undefined) then(() => givenBack(session));
		// The process may be going, so this one is waited on, a while. A
		// reload leaves it running, and what is being kept lands all the
		// same.
		if (event.reason !== "reload") {
			await Promise.race([keeping, after(END_WAIT_MS)]);
		}
	});

	return { counted: () => keeping };
}
