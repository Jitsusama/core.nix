/**
 * What a session ending itself is answered before any row is laid for
 * the person's say: whose its work is, by the one judge the close of
 * a hypha reads too (lib/mesh/whose-work.ts), and what a session once
 * told the say is theirs is held to.
 *
 * On 18 December 2026 a session was told the person had their say
 * first, wrote an `asker` line into its own record 52 seconds on, and
 * was closed by its next call with no row laid. So a session told so
 * keeps that it was: a record that has come to name a cell since frees
 * it only where what it did not write says so too (mesh_end's
 * `theirsBy`, in extensions/mesh-workflow/tools/end-self.ts).
 *
 * Apart from that file, which takes the steps of an end in their
 * order: this is the one rule of what a telling holds a session to
 * on the hypha it was told on. What it holds a session to that has
 * put that hypha down is in told-put-down.ts.
 */

import type { OwnReading } from "./own-reading.ts";
import {
	dropTold,
	hisSayFirst,
	keepTold,
	type ToldTheirs,
	toldTheirs,
} from "./remains.ts";

/** What is read of a session ending itself to answer it before a row. */
export interface EndingTold {
	readonly session: string;
	/** The address it signs with. */
	readonly cell: string;
	/** The quest it is on, where it is on one. */
	readonly quest: string | undefined;
	/** Its own record, as its reading counts it. */
	readonly reading: OwnReading;
	/** The cells live on its mission, by address. */
	readonly web: readonly string[];
	/** The folder of the machine's fallow record. */
	readonly dir: string;
	now(): number;
	/**
	 * What says its work may be the person's whatever cell its record
	 * names, as a clause; nothing where nothing does.
	 */
	mayBeTheirs(): Promise<string | undefined>;
	/**
	 * Whose its work is, as the one judge reads it, whether its words
	 * name a session it serves, and what `held` work a cell asked for
	 * as theirs.
	 */
	whose(): Promise<{
		readonly whose: "person" | "cell" | "nobody";
		readonly serves: boolean;
		readonly held?: ToldTheirs["held"];
	}>;
	/** Its hypha's title, where it is known. */
	readonly title?: string;
	/** Write a line into its hypha's Journey; false where it could not. */
	journal(line: string): boolean;
	/**
	 * Whether its hypha's Journey holds `line` already, as where the
	 * close of its hypha counted a hold before its own end did. Left
	 * out where no Journey can be read.
	 */
	counted?(line: string): boolean;
}

/**
 * What a session is told where its hypha's record names nobody and
 * nothing shows the person asked for its work, on a worker machine:
 * no row is written and nothing ends, as where such a hypha would be
 * closed (quest-workflow's verbs/seal-asked.ts).
 */
const NAMES_NOBODY =
	"Nothing ended, and no row is written: nothing shows who asked for this hypha's work. Its record names nobody, the person wrote nothing in this session, and its node doesn't say they asked its start, so nobody is rung. Where a cell asked for this work, write `asker: ADDRESS`, with that cell's address, in the front matter of the hypha's README with your edit tool, and call mesh_end again, which then goes by the cell's road. Where you can't tell who asked, say what is open to the cell that started this session, or to need, and rest.";

/**
 * What a session says in `undelivered`, as each ask for it ends,
 * after the words that say to call mesh_end again.
 */
export const UNDELIVERED_SAID =
	"with `undelivered` saying in plain words they can read cold what they asked for that is not delivered and what ending now leaves undone; it is laid as that row, and this session waits on it.";

/** Who a record named when its session was told, as a phrase. */
const NAMED_THEN = {
	person: "the person",
	nobody: "nobody",
	cell: "a cell whose work may be theirs",
} as const;

/**
 * Why work a cell asked for is held for the person all the same, by
 * what held it: what the session is told, and the line its hypha's
 * Journey keeps, which the count of such holds reads by its case.
 */
const CELL_ASKED_THEIRS = {
	line: {
		why: "a cell asked for this hypha's work, but the newest line the person typed in this session has no finished reply: its run failed, was cut short or never began. That line is theirs and is not delivered, so they have their say on it first, once, from one row, which says so: put in `undelivered` what that line asked for.",
		journal: "held for an unanswered line of the person's",
	},
	start: {
		why: "this hypha's record names a cell only as the one its work split from, and its node names no cell as who asked this session's start, which they may then have asked. Nothing it holds is known to have reached them, so they have their say first, once, from one row.",
		journal: "held for a split with no cell named by its node",
	},
} as const;

/**
 * The line a hypha's Journey keeps of work a cell asked for that is
 * held for the person, by what `held` it and the address its `cell`
 * signs with: one line a hold, by its case, for the count of such
 * holds. A session's own end writes it at its first telling, and the
 * close of its hypha at its first hold (quest-workflow's
 * sessions/wrote-on-hypha.ts), whichever comes first and never both.
 */
export function heldCounted(
	cell: string,
	held: NonNullable<ToldTheirs["held"]>,
	title?: string,
): string {
	return `Its cell ${cell} is ${CELL_ASKED_THEIRS[held].journal}${title ? `: «${title}»` : ""}.`;
}

/** What a call says of why such work is `held`, where something held it. */
function heldWhy(held: ToldTheirs["held"]) {
	return held === undefined ? {} : { held, why: CELL_ASKED_THEIRS[held].why };
}

/** A time as the hour and minute of its UTC day, as «08:00Z». */
const clock = (at: string) => `${at.slice(11, 16)}Z`;

/**
 * What a call answers before any row is laid: that the session goes
 * by the cell's road, with what to say of it where it was told
 * otherwise before (`row`); what it is told while nothing ends
 * (`waits`); or that the say is `theirs`, with who the record named
 * when the session was first told so and, where the usual words don't
 * say it, why.
 */
export type BeforeRow =
	| { readonly had: false; readonly row?: string }
	| { readonly waits: string }
	| {
			readonly theirs: {
				readonly named: ToldTheirs["named"];
				readonly why?: string;
				readonly held?: ToldTheirs["held"];
			};
	  };

/**
 * What becomes of a session `told` the person has their say first,
 * whose record has since come to name a cell: it goes by the cell's
 * road where what it did not write says a cell asked for its work
 * (`mayBeTheirs`), and else the say stays theirs, with why, which
 * says the road left to it where there is one. A line that names no
 * address may name them in other letters, and frees nothing.
 */
async function toldStands(
	own: EndingTold,
	told: ToldTheirs,
): Promise<BeforeRow> {
	const at = clock(told.at);
	const { asker } = own.reading;
	const theirs =
		asker.by !== "cell" || asker.address === undefined
			? "the line names no cell by its address"
			: await own.mayBeTheirs();
	if (theirs !== undefined) {
		return {
			theirs: {
				named: told.named,
				why: `this session was told at ${at} that the person has their say first, when its hypha's record named ${NAMED_THEN[told.named]}. An \`asker\` line written since frees nothing alone, since it is this session's own to write, and ${theirs}. So they have their say first, once, from one row.`,
			},
		};
	}
	const why =
		"this hypha's record now names a cell as who asked for its work, and what this session did not write says so too: its node's record of who asked its start, that cell's yes by address, or the hypha's title and summary as they stood then";
	const kept = own.journal(
		`Its cell ${own.cell}, told at ${at} that the person has their say before it ends, goes by the cell's road: ${why}.`,
	);
	dropTold(own.dir, own.session);
	return {
		had: false,
		row: `No row is laid for the say this session was told at ${at} is the person's: ${why}.${kept ? "" : " Its hypha's Journey could not be written, so no line there says so."} Its end goes by the cell's road.`,
	};
}

/**
 * What the call of `own` answers before any row is laid. The first
 * answer is the one judge's, asked only where it can matter: work
 * known to have reached the person, and a record that names nobody
 * with a cell live to answer for it, go by the cell's road whoever
 * asked. A session answered that the say is theirs keeps that it was
 * told, with who its record named then.
 */
export async function beforeRow(own: EndingTold): Promise<BeforeRow> {
	const by = own.reading.asker.by;
	if (by === "no-quest") return { had: false };
	const told = toldTheirs(own.dir, own.session, own.quest);
	if (told !== undefined) {
		if (by === "cell" && told.named !== "cell") return toldStands(own, told);
		return { theirs: { named: told.named, ...heldWhy(told.held) } };
	}
	if (!hisSayFirst(own.reading, own.web.length, "person")) {
		return { had: false };
	}
	const judged = await own.whose();
	if (judged.whose === "cell") return { had: false };
	// A record that names nobody raises nothing where nothing shows
	// they asked.
	if (judged.whose === "nobody") return { waits: NAMES_NOBODY };
	const { held } = judged;
	keepTold(own.dir, own.session, {
		at: new Date(own.now()).toISOString(),
		named: by,
		quest: own.quest ?? "",
		serves: judged.serves,
		carried: false,
		...(held === undefined ? {} : { held }),
	});
	if (held !== undefined) {
		// One line a hold, where the close of its hypha wrote none.
		const line = heldCounted(own.cell, held, own.title);
		if (own.counted?.(line) !== true) own.journal(line);
	}
	return { theirs: { named: by, ...heldWhy(held) } };
}

/**
 * Keep that the session `own`, once told the say is theirs, has said
 * it carries on: what it was told of whose its work is stands, and
 * only the end it then meant is over, which the close of its hypha
 * reads (quest-workflow's verbs/seal-asked.ts).
 */
export function toldCarriesOn(own: EndingTold): void {
	const told = toldTheirs(own.dir, own.session, own.quest);
	if (told !== undefined) {
		keepTold(own.dir, own.session, { ...told, carried: true });
	}
}
