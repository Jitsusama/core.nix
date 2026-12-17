/**
 * What a finished tool call comes to as a pain: a call that was
 * refused, or a tool that failed, told by a rule and never by a model.
 *
 * Until 16 December 2026 what slowed or blocked the sessions was found
 * by one watcher cell reading the laptop's logs every twenty minutes,
 * and by Joel. He said (16 December, 04:25Z): "I really don't want
 * to have to rely on dedicated cells that the system maintains
 * keeping the system in check either. those won't scale. the system
 * has to somehow know when it is lacking a need". Read as ruling
 * such a watcher out, so the session that meets a pain reads it
 * itself, as the call ends.
 *
 * Two kinds are read here:
 *
 * - refused: a guard, an interceptor or a lease stopped the call
 *   before it ran; or a tool other than bash, codemode and the three
 *   file tools ran and its answer opens with the harness's mark for
 *   no, `⊘`, or the mesh's "Not sent:".
 * - failed: a tool ran and answered with an error. bash, codemode and
 *   the three file tools are left out: a failing test, a grep that
 *   found nothing and an edit whose old text was not there are the
 *   work's own answers, and nothing in them says the system is at
 *   fault.
 *
 * Seven things that look like one are none:
 *
 * - A call the run's stop ended, before or as it ran: nothing refused
 *   it.
 * - The person's own no at a gate ("User rejected the commit."): that
 *   is their answer, and no cell mends it.
 * - The model's own slip, which pi or the host answers before any
 *   tool runs: a call cut at the output limit, arguments that fail
 *   their check, a tool that is not there, a call a restart cut.
 *   Five of those in a day on one tool are five unlike mistakes.
 * - What bash, codemode and the file tools print. Their output is the
 *   work's, and often a stranger's: a file whose first line is "⊘"
 *   or "Blocked:" is content. On 16 December one machine's logs held
 *   eight such answers opening "Not held:" and "Not read:".
 * - A replay the work tool halted at a conflict. It says so with the
 *   mark for no, since the tree is not where it was asked to be, but
 *   two sides changed the same lines and the tool did its work. On 17
 *   December it went sore on two machines within three hours, and
 *   each session told had only a conflict to settle. It is left out
 *   only where its answer names the paths left unmerged, so a halt
 *   that names none is still read: something else stopped it. And a
 *   halt that is the session's last one over again, at the same
 *   commit on the same paths, is read: a resume that changed nothing
 *   is the tool not taking what was settled, or a session resuming
 *   with nothing settled, and five of either are worth a cell.
 * - A need the mesh sent to nobody because a hypha holds its pain
 *   already. On 17 December one pain was put from five machines in
 *   thirteen hours, each machine counting its own five, and the cell
 *   that held it answered six times. The mesh now names the hypha in
 *   place of sending, and that answer is the count's own question
 *   answered, not a send refused ({@link heldOf}).
 * - A need the mesh answered with a cell of its own: one started for
 *   it, one that may have started, or one already asked for the same
 *   words. Each says nothing was sent to a live cell, and the send's
 *   tool gives it as an error, but the mesh did its work. Only the
 *   first is the need put ({@link cellStarted}); the others say when
 *   to ask again.
 *
 * A pain is known again by its signature: its kind, its tool and the
 * first six words of its answer's first line, with what most often
 * differs from one call to the next taken out: quoted text, paths,
 * addresses, ids and numbers. Those six words are all that is kept of
 * an answer. They can still hold a bare name the answer opened with,
 * as a branch with no slash in it.
 *
 * Known wrong: a guard that words one refusal two ways counts as two
 * pains, and two refusals that open alike count as one. A tool the
 * harness does not own that prints `⊘` first is read as refusing. A
 * bash that fails for the machine's reasons, as a gate red for a cause
 * that is not the change's, is not read here at all. A stack's
 * restack that halts at a conflict is still read as refused: its
 * answer has another shape, and none has gone sore.
 */

import { createHash } from "node:crypto";

/** The kinds of pain a finished call is read for. */
export type PainKind = "refused" | "failed";

/** A tool call as it ended, as far as a pain is read from it. */
export interface EndedCall {
	readonly tool: string;
	readonly isError: boolean;
	/** Whether the tool ran: a call stopped before it did has no duration. */
	readonly ran: boolean;
	/** Whether its run was being stopped as it ended. */
	readonly stopped: boolean;
	/** The text of its answer. */
	readonly text: string;
}

/** A pain a call came to. */
export interface Met {
	readonly kind: PainKind;
	readonly tool: string;
	/** The signature's words: what the answer opened with, made alike. */
	readonly words: string;
	/** The signature: `pain-` and ten hex digits, the same for the same pain. */
	readonly sign: string;
}

/** Tools whose error is the work's own answer, never read as failed. */
const OWN_ANSWERS: ReadonlySet<string> = new Set([
	"bash",
	"codemode",
	"read",
	"edit",
	"write",
]);

/**
 * How a tool that ran says no: the harness's mark, or the mesh's word
 * for a message that went to nobody.
 */
const REFUSAL = /^(?:⊘|Not sent:)/u;

/**
 * An answer that opens with the mark for no and refuses nothing: a
 * review's finding dismissed as asked is marked as left out.
 */
const DONE_AS_ASKED = /^⊘ F\d+ dismissed\b/u;

/** How the work tool opens its answer for a replay that halted. */
const REPLAY_HALTED = /^⊘ Replay halted[:.]/u;

/** How that answer says each path the halt left unmerged. */
const UNMERGED = /^ {3}▪ \S/u;

/**
 * Where the work tool's replay halted at a conflict, as `call`'s
 * answer says it: its first line, which names the branch and the
 * commit, and the unmerged paths under it. Nothing for any other
 * answer, and nothing for a halt that names no unmerged path, so an
 * answer that changes its shape is read as a refusal again.
 */
export function haltOf(call: EndedCall): string | undefined {
	if (call.tool !== "work") return undefined;
	const [head = "", ...under] = call.text.trimStart().split("\n");
	if (!REPLAY_HALTED.test(head)) return undefined;
	const end = under.findIndex((line) => !UNMERGED.test(line));
	const paths = end === -1 ? under : under.slice(0, end);
	return paths.length === 0 ? undefined : [head, ...paths].join("\n");
}

/** The tool a session puts a need to the network with. */
const SENDS = "mesh_send";

/** A cell's address as the mesh says one: a hypha's six or a session's eight. */
const CELL = "[A-Za-z0-9]{6,8}";

/** How far a need got before the mesh said no cell was started for it. */
const PASSED =
	"(?:as many as a need is sent on past|and no other cell works on a word of it)";

/**
 * The three ways the mesh says why no cell was started for a need, in
 * its own fixed words: spelled whole, since other answers that open
 * «Not sent» carry the sender's own input in the same place.
 */
const NO_CELL_WHY = `(?:no word of its about is one any cell works on\\.|${CELL}(?:, ${CELL})* said it is no work of (?:its own|theirs), ${PASSED}\\.|${CELL} asks it past itself, ${PASSED}\\.)`;

/**
 * How the mesh answers a need it sent to nobody because a hypha holds
 * its pain already, on the answer's first line and in the mesh's own
 * order: why no cell was started, where it says that; the hypha's tag,
 * and its title and status where its record has them; the pain's
 * signature between `holds` and `already`; and whether a cell is on
 * the hypha now. It is held to that shape whole, since other answers
 * that open «Not sent» go on in other cells' words: the records a
 * lost need is told of under its refusal, and a hypha's own title.
 */
const HELD_ALREADY = new RegExp(
	`^Not sent: (?:${NO_CELL_WHY} No cell was started for it: )?hypha ([A-Z0-9]{6})(?: «[^»\\n]{0,200}»)?(?: \\([^()\\n]{1,40}\\))? holds (pain-[0-9a-f]{10}) already, and (?:no live cell is on it\\b|(${CELL})(?:, ${CELL})* (?:is|are) on it now\\b)`,
	"u",
);

/**
 * How the mesh opens every answer to a need it answered with a cell
 * of its own, started or only asked for: said of no other answer.
 */
const TO_NO_LIVE_CELL = /^Not sent to a live cell: /u;

/** Such an answer where it says a cell was started for this need. */
const CELL_STARTED =
	/^Not sent to a live cell: [^\n]{1,400}? So a cell was started for it, /u;

/** A pain a hypha holds already, as the mesh answered a need of it. */
export interface Held {
	/** The pain's signature. */
	readonly sign: string;
	/** The tag of the hypha that holds it. */
	readonly hypha: string;
	/** The first cell on that hypha now; none where no live cell is. */
	readonly cell?: string;
}

/**
 * The pain `call`'s answer says a hypha holds already, and which
 * hypha, or nothing for any other answer: only a need's send is
 * answered so, and an answer that changes its shape is read as a
 * refusal again.
 */
export function heldOf(call: EndedCall): Held | undefined {
	if (call.tool !== SENDS) return undefined;
	const said = HELD_ALREADY.exec(call.text.trimStart());
	const [, hypha, sign, cell] = said ?? [];
	return hypha === undefined || sign === undefined
		? undefined
		: { sign, hypha, ...(cell !== undefined && { cell }) };
}

/**
 * Whether `call` is a need's send the mesh answered by starting a
 * cell for it: the need was put, though to no live cell. Not so where
 * the answer says a cell may have started, or was asked for by another
 * need of the same words: those say when to ask again.
 */
export function cellStarted(call: EndedCall): boolean {
	return call.tool === SENDS && CELL_STARTED.test(call.text.trimStart());
}

/**
 * What a call stopped before or as it ran is answered with: pi's own
 * words, and Node's for a signal that fired under a tool.
 */
const STOPPED =
	/^(?:Operation|The operation|This operation) (?:was )?aborted\b/u;

/**
 * What pi and the host answer the model's own slip with, before any
 * tool runs: a call cut at the output limit, arguments that fail their
 * check, a tool that is not there, a call a restart cut.
 */
const OWN_SLIP =
	/^(?:Tool call \S+ was not executed:|Validation failed for tool |Invalid arguments for tool |Tool \S+ (?:not found|did not run|was interrupted by a restart)\b)/u;

/** How a gate words the person's own no: their answer, not a refusal. */
const PERSONS_NO = /^User (?:cancelled|rejected|blocked)\b/u;

/** How many words of an answer's first line a signature keeps. */
const SIGNATURE_WORDS = 6;

/** The longest first line read for a signature. */
const FIRST_LINE_MAX = 400;

/**
 * The longest a signature's words are, six long ones cut: the file
 * keeps them at this length, and a signature is of the words as kept.
 */
export const WORDS_MAX = 160;

/**
 * What a tool's name reads as, kept or read back: a name of pi's or of
 * a server's, with no room for anything a model made up to be told on.
 */
export const TOOL = /^[A-Za-z0-9_.:-]{1,80}$/u;

/** What a signature reads as: it is also part of a file's name. */
export const SIGN = /^pain-[0-9a-f]{10}$/u;

/** One reading of `line`: what differs made alike, cut to its first words. */
function madeAlike(line: string): string {
	return line
		.replace(
			/«[^»]*»|"[^"]*"|`[^`]*`|(?<![\p{L}\p{N}])'[^']*'(?![\p{L}\p{N}])/gu,
			"Q",
		)
		.replace(/\S*\/\S+/gu, "P")
		.replace(/\S+@\S+/gu, "A")
		.replace(/\b(?:[A-Z0-9]{6}|[0-9A-F]{8})\b/gu, "A")
		.replace(/\b[0-9a-f]{7,}\b/gu, "H")
		.replace(/\d+/gu, "N")
		.replace(/[\p{Cc}\s]+/gu, " ")
		.trim()
		.split(" ")
		.slice(0, SIGNATURE_WORDS)
		.join(" ")
		.slice(0, WORDS_MAX)
		.trimEnd();
}

/**
 * The first line of `text` that says anything, with what differs from
 * one call to the next made alike, cut to its first words. What it
 * answers it makes of its own answer again, so a line read back is
 * held to being words this made.
 */
export function signatureWords(text: string): string {
	const first =
		text
			.split("\n")
			.find((line) => line.trim() !== "")
			?.trim()
			.slice(0, FIRST_LINE_MAX) ?? "";
	let words = madeAlike(first);
	// A cut can leave the end of a word reading as an id. Each further
	// reading that changes the words shortens them, so this ends.
	for (
		let again = madeAlike(words);
		again !== words;
		again = madeAlike(words)
	) {
		words = again;
	}
	return words;
}

/**
 * What is taken out of words a caller chose: a quote mark left with
 * no pair, which would end the quoting a session is told them in, and
 * the marks that are no width or turn a line about, which hide what a
 * line says.
 */
const NO_WORD = /[«»`"\u200b-\u200f\u2028-\u202f\u2060-\u2069\ufeff]/gu;

/**
 * The six words kept of what a caller said in its own words, a
 * program of its pain or a session of why a pain was its own doing:
 * made alike again once the marks are out, as a line read back is
 * held to.
 */
export function plainWords(said: string): string {
	return signatureWords(signatureWords(said).replace(NO_WORD, ""));
}

/** The signature of a pain of `kind` from `tool` that opens with `words`. */
export function signOf(kind: PainKind, tool: string, words: string): string {
	const digest = createHash("sha1")
		.update(kind)
		.update("\0")
		.update(tool)
		.update("\0")
		.update(words)
		.digest("hex");
	return `pain-${digest.slice(0, 10)}`;
}

/** What kind of pain `call` is, or nothing where it is none. */
function kindOf(call: EndedCall): PainKind | undefined {
	const opening = call.text.trimStart();
	if (call.stopped || STOPPED.test(opening)) return undefined;
	if (!call.ran) {
		const nobodys = OWN_SLIP.test(opening) || PERSONS_NO.test(opening);
		return call.isError && !nobodys ? "refused" : undefined;
	}
	if (OWN_ANSWERS.has(call.tool)) return undefined;
	if (REFUSAL.test(opening) && !DONE_AS_ASKED.test(opening)) return "refused";
	return call.isError ? "failed" : undefined;
}

/**
 * The pain `call` came to, or nothing where it came to none: a call
 * that went as asked, an error that is the work's own answer, a
 * replay halted at a conflict, a need a hypha holds the pain of
 * already or the mesh answered with a cell of its own, or a tool whose
 * name does not read as one. `haltedBefore` is where the session's last replay halted,
 * as `haltOf` says it: a halt there again is a pain.
 */
export function painOf(
	call: EndedCall,
	haltedBefore?: string,
): Met | undefined {
	if (!TOOL.test(call.tool)) return undefined;
	const halt = call.stopped ? undefined : haltOf(call);
	if (halt !== undefined && halt !== haltedBefore) return undefined;
	const answered =
		heldOf(call) !== undefined ||
		(call.tool === SENDS && TO_NO_LIVE_CELL.test(call.text.trimStart()));
	if (!call.stopped && answered) return undefined;
	const kind = kindOf(call);
	if (kind === undefined) return undefined;
	const words = signatureWords(call.text);
	return { kind, tool: call.tool, words, sign: signOf(kind, call.tool, words) };
}
