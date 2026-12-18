/**
 * A need sent on: mesh_send's `notMine`, by which the cell a need
 * reached says it is no work of its own, and what its asker's harness
 * does on hearing so (lib/mesh/need-onward.ts says why).
 *
 * The cell that turns a need away answers the need's own message and
 * names who holds it where it knows. That answer is an fyi: it asks
 * nothing of the asker, whose harness sends the need on as the answer
 * arrives, with no turn of its model: to the cell named, where that
 * cell is there and has not turned it away itself, and otherwise
 * through routing again, past every cell that said so (need.ts), which
 * starts it a cell once nobody is left to take it. A need walks at
 * most one cell by one word alone: once such a cell has turned it
 * away, routing sends it on only to a cell that works on two words of
 * it, and each later sending carries which cell that was. What it did is said
 * under the answer's words, as the mesh's and not the answering
 * cell's, so the asker's next turn knows where its need is without
 * sending it again. A need this peer's own overload put goes no
 * further once that overload has passed: it asked for load to be
 * taken, and a cell sent it then, or started for it, finds none.
 *
 * Only the cell a need was sent to may turn it away, and only its own
 * asker's harness sends it on, once for each sending: an answer naming
 * another's need, or one already acted on, is read as any message.
 * Who said so is a message's `from`, which is what its sender wrote,
 * as everywhere on the mesh: a forged one can send a need on a step
 * sooner, to a cell that works on it or a cell of its own within the
 * start's limits, and nowhere else.
 */

import { homeOf } from "../../../lib/mesh/group.ts";
import {
	type Message,
	senderIdentity,
	shortId,
	stillBears,
} from "../../../lib/mesh/message.ts";
import {
	holderNamed,
	MOST_NOT_MINE,
	type NeedPut,
	needPutIn,
	needPutOmni,
	notMineIn,
	notMineOmni,
} from "../../../lib/mesh/need-onward.ts";
import { sentBy } from "../../../lib/mesh/thread.ts";
import { type Answer, answer, type Local, peers } from "./local.ts";
import { type NeedOnward, needRead } from "./need.ts";
import type { SendDetails, SendParams } from "./send.ts";

/** A send refused, with why. */
const refused = (why: string): Answer =>
	answer(`Not sent: ${why}`, { sent: false } satisfies SendDetails);

/**
 * Says to a need's asker that the need is no work of this peer, `asked`
 * being the message `re` names: an fyi answering it that carries the
 * need's id and who holds it, where `notMine` names a cell.
 */
export function sayNotMine(
	at: Local,
	params: SendParams,
	asked: Message | undefined,
): Answer {
	const named = holderNamed(params.notMine ?? "");
	if ("unfit" in named) return refused(`${named.unfit}.`);
	const put = asked === undefined ? undefined : needPutIn(asked);
	const self = { addresses: at.peer.addresses, ...senderIdentity() };
	if (asked === undefined || put === undefined || sentBy(asked, self)) {
		return refused(
			"notMine answers a need that reached this peer, and re names no such message. Set re to the id of the need's message, as shown in brackets beside it; anything else is answered without notMine.",
		);
	}
	const { holder } = named;
	if (holder !== undefined && at.peer.addresses.includes(holder)) {
		return refused(
			`notMine names ${holder}, this peer itself, as the cell that holds the need. Answer it as your own work, or name the cell that does hold it, or unknown.`,
		);
	}
	const message = at.transport.send({
		from: at.peer.signature,
		to: [homeOf(asked.from)],
		intent: "fyi",
		text: params.text,
		...senderIdentity(),
		re: asked.id,
		omni: notMineOmni({ id: put.id, ...(holder ? { holder } : {}) }),
	});
	at.sent(message);
	const next =
		holder === undefined
			? "past this peer to the next cell that works on it, or to a cell of its own"
			: `to ${holder}, or past this peer where ${holder} is not there`;
	return answer(
		`Sent as ${message.from}: [${shortId(message)}] to ${asked.from}, answering [${shortId(asked)}]. Its harness sends the need on ${next}; nothing more is asked of this peer.`,
		{ sent: true, message } satisfies SendDetails,
	);
}

/** What stands before what the mesh did with a need, under a cell's words. */
const THE_MESH = "(The mesh, not its sender:";

/**
 * Sends this peer's own need on when `message` is the word of the cell
 * it reached that it is no work of its own, and says what became of
 * it; nothing where the message is no such word about a need this
 * peer sent that cell, or one in `done`, the sendings already acted on.
 * `passed` answers what this peer was put in the last hour where the
 * need was its own overload's and that has passed.
 */
export async function needSentOn(
	at: Local,
	message: Message,
	done: Set<string>,
	now: number = Date.now(),
	passed?: (need: string, now: number) => Promise<number | undefined>,
): Promise<string | undefined> {
	const said = notMineIn(message);
	const first =
		message.re === undefined ? undefined : at.transport.read(message.re);
	const put = first === undefined ? undefined : needPutIn(first);
	if (said === undefined || first === undefined || put === undefined) {
		return undefined;
	}
	const self = { addresses: at.peer.addresses, ...senderIdentity() };
	if (put.id !== said.id || !sentBy(first, self) || done.has(first.id)) {
		return undefined;
	}
	const by = await tookAs(at, first, message.from);
	if (by === undefined) return undefined;
	done.add(first.id);
	const open = `${THE_MESH} ${by} said need ${put.id} is no work of its own`;
	const heard = await passed?.(put.id, now);
	if (heard !== undefined) {
		return `${open}. It was put for this cell's own overload, which has passed: the last hour's count by address is ${heard}. So it was sent on to nobody, and no cell was started for it.)`;
	}
	const turned = [...new Set([...put.passed, by])];
	// The first cell it reached by one word alone, this one where the
	// need's message says it was found so and names none before it.
	const [word, ...more] = put.by;
	const alone =
		put.alone ??
		(word !== undefined && more.length === 0 ? { cell: by, word } : undefined);
	const walked = alone === undefined ? {} : { alone };
	const named = await namedHolder(at, said.holder, turned);
	if (named !== undefined) {
		const sent = at.transport.send({
			from: at.peer.signature,
			to: [homeOf(named)],
			intent: first.intent,
			text: first.text,
			...senderIdentity(),
			...stillBears(first),
			omni: needPutOmni({ ...put, by: [], passed: turned, ...walked }),
		});
		at.sent(sent);
		await at.needKept?.({
			need: put.id,
			asker: first.from,
			words: put.about,
			at: now,
			path: [named],
			fit: named,
			cells: 0,
			// Its asker may have passed itself over (strain-need.ts), and no
			// line says an asker turned its own need away.
			notMine: turned.filter((one) => !at.peer.addresses.includes(one)),
			named: true,
		});
		return `${open} and named ${named} as holding it, so it was sent on to ${named} as [${shortId(sent)}]. Don't send it again.)`;
	}
	const went = await routedOn(
		at,
		first,
		put,
		{ need: put.id, passed: turned, ...walked },
		now,
	);
	return `${open}${said.holder === undefined ? "" : `, naming ${said.holder}, which is not there to take it`}. ${went})`;
}

/**
 * The address `first`, a need's message, went to that `from`, the
 * sender of an answer to it, answers to: the one routing found it
 * by, which may not be the one it signs with. Nothing where the need
 * went to no address of that sender, whose word on it then counts
 * for nothing.
 */
async function tookAs(
	at: Local,
	first: Message,
	from: string,
): Promise<string | undefined> {
	const standing = await peers(at);
	const sender = [...standing.present, ...standing.gone].find((one) =>
		one.addresses.includes(from),
	);
	return (sender?.addresses ?? [from]).find((address) =>
		first.to.includes(homeOf(address)),
	);
}

/**
 * The cell a turning away names as the holder, where the need may go
 * straight to it: there, not the asker, not one that turned it away,
 * and only while fewer said so than a need is sent on past.
 */
async function namedHolder(
	at: Local,
	holder: string | undefined,
	passed: readonly string[],
): Promise<string | undefined> {
	if (holder === undefined || passed.length >= MOST_NOT_MINE) return undefined;
	if (passed.includes(holder) || at.peer.addresses.includes(holder)) {
		return undefined;
	}
	const standing = await peers(at);
	return standing.present.some((one) => one.addresses.includes(holder))
		? holder
		: undefined;
}

/** A need routed again past who turned it away, and what became of it. */
async function routedOn(
	at: Local,
	first: Message,
	put: NeedPut,
	onward: NeedOnward,
	now: number,
): Promise<string> {
	const params: SendParams = {
		to: "need",
		intent: first.intent,
		text: first.text,
		about: put.about.join(" "),
	};
	const read = await needRead(at, params, now, onward);
	if ("refused" in read) {
		const why = read.refused.content.map((one) => one.text).join(" ");
		return `It was sent on to no cell. ${why}`;
	}
	const sent = at.transport.send({
		from: at.peer.signature,
		to: [homeOf(read.to)],
		intent: first.intent,
		text: first.text,
		...senderIdentity(),
		...stillBears(first),
		...(read.need ? { omni: needPutOmni(read.need) } : {}),
	});
	at.sent(sent);
	return `So it was sent on as [${shortId(sent)}]. ${read.note ?? ""} Don't send it again.`;
}
