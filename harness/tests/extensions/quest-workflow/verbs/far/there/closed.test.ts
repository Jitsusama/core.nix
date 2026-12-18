/**
 * A close asked from another machine, done by the machine that keeps
 * the hypha: it closes for the cell the record names as its asker and
 * for no other, refuses each hypha a session there would hold for the
 * person or is still at work on, and changes nothing where it
 * refuses, where it only says what it would do, and where it has
 * closed it already. What it closed, the same cell undoes.
 */

import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	closeThere,
	type There,
} from "../../../../../../extensions/quest-workflow/verbs/far/there/closed.ts";
import {
	type CloseAnswer,
	type CloseAsk,
	ENDS,
} from "../../../../../../extensions/quest-workflow/verbs/far/there/wire.ts";
import { scaffoldQuestReadme } from "../../../../../../lib/internal/quest/creation/scaffold.ts";
import { discoverQuests } from "../../../../../../lib/internal/quest/discovery/discovery.ts";
import { harnessLogPath } from "../../../../../../lib/internal/quest/documents/harness-log.ts";
import { setJournalSession } from "../../../../../../lib/internal/quest/fields/structural-journal.ts";
import { atomicWriteFile } from "../../../../../../lib/internal/quest/io.ts";
import type { QuestFrontMatter } from "../../../../../../lib/quest/index.ts";
import { caseFolder, journeyOf } from "../../../_helpers.ts";

const folder = caseFolder("far-close-there-");

const QUEST = "QEST-20261218-AVB9W0";
const LEADS = "QEST-20261217-K3STRL";
/** The cell the record names as its asker, and one that is not it. */
const ASKER = "K3STRL";
const OTHER = "SK1FF2";
const WHY = "a throwaway of a proof, ended";

afterEach(() => setJournalSession(undefined));

const dirOf = (id = QUEST) => join(folder.root, "quests", id);

/** A hypha kept on this machine, as its README says it. */
function keeps(over: Partial<QuestFrontMatter> = {}, id = QUEST): string {
	const frontMatter: QuestFrontMatter = {
		id,
		kind: "quest",
		parent: null,
		status: "active",
		priority: "driving",
		rank: 1,
		started: "2026-12-18",
		updated: "2026-12-18",
		aliases: [],
		sessions: [],
		_extra: { asker: ASKER },
		...over,
	};
	mkdirSync(dirOf(id), { recursive: true });
	atomicWriteFile(
		join(dirOf(id), "README.md"),
		scaffoldQuestReadme({ frontMatter, title: "A Throwaway of a Proof" }),
	);
	return dirOf(id);
}

/** What osprey reads of itself: no row, no session, nothing waiting. */
function osprey(over: Partial<There> = {}): There {
	return {
		machine: "osprey",
		questsRoot: join(folder.root, "quests"),
		row: () => undefined,
		extending: () => Promise.resolve([]),
		waiting: () => 0,
		askerOn: () => Promise.resolve("tern"),
		scratch: () => Promise.resolve(undefined),
		...over,
	};
}

const fed = (ask: Partial<CloseAsk> & { act: CloseAsk["act"] }) =>
	`${JSON.stringify({ id: QUEST, ...ask })}\n`;

/** What the hypha's README says its status and priority are. */
function kept(id = QUEST) {
	const front = discoverQuests(join(folder.root, "quests")).index.quests.get(id)
		?.doc.frontMatter;
	return { status: front?.status, priority: front?.priority };
}

const logOf = (id = QUEST) =>
	existsSync(harnessLogPath(dirOf(id)))
		? readFileSync(harnessLogPath(dirOf(id)), "utf8")
		: "";

/** The answer a close that ended well wrote. */
function answer(ended: Awaited<ReturnType<typeof closeThere>>): CloseAnswer {
	if (!("out" in ended)) throw new Error(`refused: ${ended.why}`);
	return JSON.parse(ended.out) as CloseAnswer;
}

/** The code and the words a close that was refused ended on. */
function refusal(ended: Awaited<ReturnType<typeof closeThere>>) {
	if ("out" in ended) throw new Error(`closed: ${ended.out}`);
	return ended;
}

/** Each thing a refusal must leave as it was. */
function unchanged(): void {
	expect(kept()).toEqual({ status: "active", priority: "driving" });
	expect(journeyOf(dirOf())).not.toMatch(/Autolysed|Regressed|Closed for/u);
}

describe("a close asked by the cell the record names as its asker", () => {
	it("autolyses the hypha and says what undoes it", async () => {
		keeps();

		const said = answer(
			await closeThere(osprey(), ASKER, fed({ act: "autolyse" })),
		);

		expect(said).toEqual({
			did: "autolysed",
			said: `osprey autolysed ${QUEST} («A Throwaway of a Proof») for its asker ${ASKER}. It has no scratch there. Undo it with \`hypha undo\` and id ${QUEST}, which puts back its status and priority.`,
		});
		expect(kept()).toEqual({ status: "concluded", priority: "someday" });
	});

	it("regresses it with the reason, which its Journey keeps", async () => {
		keeps();

		const said = answer(
			await closeThere(osprey(), ASKER, fed({ act: "regress", reason: WHY })),
		);

		expect(said.did).toBe("regressed");
		expect(kept().status).toBe("retired");
		expect(journeyOf(dirOf())).toContain(`Regressed the hypha (bulk): ${WHY}.`);
	});

	it("says in its Journey who asked, from where, and that no session was asked", async () => {
		keeps();

		await closeThere(osprey(), ASKER, fed({ act: "autolyse" }));

		expect(journeyOf(dirOf())).toContain(
			`Closed for its asker ${ASKER}, who asked from tern through this machine's node, with no session here asked.`,
		);
	});

	it("takes the asker's address in any letters", async () => {
		keeps();

		const said = answer(
			await closeThere(osprey(), "k3strl", fed({ act: "autolyse" })),
		);

		expect(said.did).toBe("autolysed");
	});

	it("closes for the cell whose hypha leads it, where the record names no asker", async () => {
		keeps({ parent: LEADS, _extra: {} });
		keeps({}, LEADS);

		const said = answer(
			await closeThere(osprey(), ASKER, fed({ act: "autolyse" })),
		);

		expect(said.did).toBe("autolysed");
	});

	it("writes who asked, from which machine, which close, why and what undoes it to the hypha's log", async () => {
		keeps();
		const there = osprey({ scratch: () => Promise.resolve("12.0 MB") });

		await closeThere(there, ASKER, fed({ act: "regress", reason: WHY }));

		expect(logOf()).toContain(
			`A close asked from another machine: ${ASKER} on tern asked to regress it, saying: ${WHY}. Its scratch there, 12.0 MB, stands as it was: nothing was removed. Undo it with \`hypha undo\` and id ${QUEST}, which puts back its status and priority.`,
		);
	});

	it("leaves the scratch where it was, and says how much stands", async () => {
		keeps();
		const scratch = join(folder.root, "scratch", QUEST);
		mkdirSync(scratch, { recursive: true });
		writeFileSync(join(scratch, "run.log"), "kept");

		const said = answer(
			await closeThere(
				osprey({ scratch: () => Promise.resolve("4 B") }),
				ASKER,
				fed({ act: "autolyse" }),
			),
		);

		expect(said.said).toContain(
			"Its scratch there, 4 B, stands as it was: nothing was removed.",
		);
		expect(readFileSync(join(scratch, "run.log"), "utf8")).toBe("kept");
	});

	it("names the hyphae it leads that are still live, and leaves them open", async () => {
		keeps();
		keeps({ parent: QUEST }, "QEST-20261218-T3RN22");

		const said = answer(
			await closeThere(osprey(), ASKER, fed({ act: "autolyse" })),
		);

		expect(said.said).toContain(
			"It leads 1 still live, left open: QEST-20261218-T3RN22.",
		);
		expect(kept("QEST-20261218-T3RN22").status).toBe("active");
	});

	it("says a machine the mesh doesn't show where it shows the asker on none", async () => {
		keeps();

		await closeThere(
			osprey({ askerOn: () => Promise.resolve(undefined) }),
			ASKER,
			fed({ act: "autolyse" }),
		);

		expect(logOf()).toContain(
			`${ASKER} on a machine the mesh doesn't show asked to autolyse it.`,
		);
	});
});

describe("a close asked twice", () => {
	it("answers that it is closed already, and changes nothing", async () => {
		keeps({ status: "concluded", priority: "someday" });

		const said = answer(
			await closeThere(osprey(), ASKER, fed({ act: "autolyse" })),
		);

		expect(said).toEqual({
			did: "already",
			said: `osprey holds ${QUEST} («A Throwaway of a Proof») as concluded already, so nothing changed.`,
		});
		expect(logOf()).toBe("");
	});
});

describe("a dry run", () => {
	it("says what it would do and changes nothing", async () => {
		keeps();

		const said = answer(
			await closeThere(osprey(), ASKER, fed({ act: "autolyse", dryRun: true })),
		);

		expect(said).toEqual({
			did: "would",
			said: `osprey would autolyse ${QUEST} («A Throwaway of a Proof») for its asker ${ASKER}, and changed nothing. It has no scratch there.`,
		});
		unchanged();
		expect(logOf()).toBe("");
	});

	it("refuses what a real close would refuse, and logs nothing", async () => {
		keeps();

		const ended = refusal(
			await closeThere(osprey(), OTHER, fed({ act: "autolyse", dryRun: true })),
		);

		expect(ended.code).toBe(ENDS.held);
		expect(logOf()).toBe("");
	});
});

describe("a close this machine refuses", () => {
	/** A refusal of `ask` from `address`, with nothing changed by it. */
	async function refusedFor(
		there: There,
		address: string | null = ASKER,
		ask: string = fed({ act: "autolyse" }),
	) {
		const ended = refusal(await closeThere(there, address ?? undefined, ask));
		unchanged();
		return ended;
	}

	it("refuses a cell the record does not name as its asker, and says who it names", async () => {
		keeps();

		const ended = await refusedFor(osprey(), OTHER);

		expect(ended).toEqual({
			code: ENDS.held,
			why: `osprey's record of ${QUEST} names ${ASKER} as its asker, not ${OTHER}, so it closes for ${ASKER} alone: tell ${ASKER} by mesh_send why it should close, and leave it open.`,
		});
	});

	it("refuses a hypha whose record names the person as its asker", async () => {
		keeps({ _extra: { asker: "person" } });

		const ended = await refusedFor(osprey());

		expect(ended.why).toBe(
			`osprey's record of ${QUEST} names the person as its asker, so no cell closes it from another machine: tell its own session what is done, which closes it on their word.`,
		);
	});

	it("refuses a hypha marked the person's steward, though its asker asks", async () => {
		keeps({ steward: true });

		const ended = await refusedFor(osprey());

		expect(ended.why).toBe(
			`osprey keeps ${QUEST} as a steward of the person's, which no cell closes from another machine: tell its own session what you want of it, and leave it open.`,
		);
	});

	it("refuses a hypha whose record names no asker", async () => {
		keeps({ _extra: {} });

		const ended = await refusedFor(osprey());

		expect(ended.why).toBe(
			`osprey's record of ${QUEST} names no asker, so no cell closes it from another machine: ask a session on osprey to close it by its id.`,
		);
	});

	it("refuses an asker the record names only as the cell its work split from", async () => {
		keeps({ _extra: { "split-from": ASKER } });

		const ended = await refusedFor(osprey());

		expect(ended.why).toBe(
			`osprey's record of ${QUEST} names ${ASKER} only as the cell its work split from, a line no node vouched for, so it stays open: ask a session on osprey to close it by its id.`,
		);
	});

	it("refuses while a row over its close waits on the person", async () => {
		keeps();

		const ended = await refusedFor(osprey({ row: () => "waits" }));

		expect(ended.why).toBe(
			`osprey holds a close of ${QUEST} for the person's word, on a row a session there raised, so nothing else closes it: leave it open and ask them nothing, since their answer there settles it.`,
		);
	});

	it("refuses a hypha the person said to keep open", async () => {
		keeps();

		const ended = await refusedFor(osprey({ row: () => "left" }));

		expect(ended.why).toBe(
			`osprey was told by the person to keep ${QUEST} open, on a row a session there raised, so nothing closes it: leave it open and ask them nothing.`,
		);
	});

	it("refuses while a session there still extends it, and says to end that one first", async () => {
		keeps();

		const ended = await refusedFor(
			osprey({ extending: () => Promise.resolve(["AVB9W0"]) }),
		);

		expect(ended.why).toBe(
			`osprey has a session that still extends ${QUEST}, AVB9W0, so it closes nothing under it: end that session first, by mesh_send to AVB9W0, and ask the close again.`,
		);
	});

	it("refuses while something waits on the person for it", async () => {
		keeps();

		const ended = await refusedFor(osprey({ waiting: () => 2 }));

		expect(ended.why).toBe(
			`osprey holds 2 waiting on the person for ${QUEST}, which a close would take from their list: have its session settle each with mesh_wait, and ask the close again.`,
		);
	});

	it("refuses where what waits on the person can't be read", async () => {
		keeps();

		const ended = await refusedFor(osprey({ waiting: () => undefined }));

		expect(ended.why).toBe(
			`osprey can't read what waits on the person for ${QUEST}, so it closes nothing: ask a session on osprey to close it by its id.`,
		);
	});

	it("refuses a hypha one of whose sessions keeps its log where this machine can't read it", async () => {
		keeps({
			sessions: [{ id: "0199aaaa-0000-7000-8000-000000000001" }],
		});

		const ended = await refusedFor(osprey());

		expect(ended.code).toBe(ENDS.held);
		expect(ended.why).toBe(
			`osprey lacks the log of a session of ${QUEST}, which may hold the person's line, so it stays open: tell the cell that asked for this work what is open, and rest.`,
		);
	});

	it("says each refusal of a hypha it keeps in that hypha's log, with nothing to undo", async () => {
		keeps();

		await refusedFor(osprey(), OTHER, fed({ act: "regress", reason: WHY }));

		expect(logOf()).toContain(
			`Refused a close asked from another machine: ${OTHER} on tern asked to regress it, saying: ${WHY}. osprey's record of ${QUEST} names ${ASKER} as its asker, not ${OTHER}, so it closes for ${ASKER} alone: tell ${ASKER} by mesh_send why it should close, and leave it open. Nothing changed, so nothing is to undo.`,
		);
	});

	it("refuses a hypha it holds no record of", async () => {
		const ended = refusal(
			await closeThere(osprey(), ASKER, fed({ act: "autolyse" })),
		);

		expect(ended).toEqual({
			code: ENDS.none,
			why: `osprey holds no record of ${QUEST}, so it closes nothing there: ask \`hypha locate ${QUEST}\` which machine keeps it, and ask the close again.`,
		});
	});

	it("refuses an ask in no shape it reads", async () => {
		keeps();

		const ended = await refusedFor(osprey(), ASKER, "close it please\n");

		expect(ended).toEqual({
			code: ENDS.shape,
			why: `osprey's hypha-close read no ask it knows: feed it one JSON line with "id", a hypha's long id, "act" (autolyse, regress or undo) and, for a regress, "reason".`,
		});
	});

	it.each([
		["no word at all", null],
		["the person's name", "person"],
		["a word that is no address", "not an address"],
	])("refuses where its node handed it %s as who asks", async (_, word) => {
		keeps();

		const ended = await refusedFor(osprey(), word);

		expect(ended).toEqual({
			code: ENDS.shape,
			why: "osprey's hypha-close was handed no address of who asks, so it closes nothing: ask it from a session that goes by an address, with `hypha autolyse` or `hypha regress`.",
		});
	});

	it("reads nothing an ask says of who asks", async () => {
		keeps();

		const ended = await refusedFor(
			osprey(),
			OTHER,
			`${JSON.stringify({ id: QUEST, act: "autolyse", asker: ASKER, address: ASKER })}\n`,
		);

		expect(ended.code).toBe(ENDS.held);
	});
});

describe("the undo of a close asked from another machine", () => {
	it("puts back the status and the priority, and finds the scratch as it was", async () => {
		keeps();
		const scratch = join(folder.root, "scratch", QUEST);
		mkdirSync(scratch, { recursive: true });
		writeFileSync(join(scratch, "run.log"), "kept");
		const there = osprey({ scratch: () => Promise.resolve("4 B") });
		await closeThere(there, ASKER, fed({ act: "autolyse" }));

		const said = answer(await closeThere(there, ASKER, fed({ act: "undo" })));

		expect(said).toEqual({
			did: "undone",
			said: `osprey undid the close of ${QUEST} that ${ASKER} asked for: its status and priority are as they were. Its scratch there, 4 B, stands as it was: nothing was removed.`,
		});
		expect(kept()).toEqual({ status: "active", priority: "driving" });
		expect(readFileSync(join(scratch, "run.log"), "utf8")).toBe("kept");
		expect(logOf()).toContain(
			`Undid a close asked from another machine: ${ASKER} on tern asked the undo.`,
		);
	});

	it("is refused a cell that did not ask the close", async () => {
		keeps();
		await closeThere(osprey(), ASKER, fed({ act: "autolyse" }));

		const ended = refusal(
			await closeThere(osprey(), OTHER, fed({ act: "undo" })),
		);

		expect(ended).toEqual({
			code: ENDS.none,
			why: `osprey holds no close of ${QUEST} that ${OTHER} asked for and nothing changed since, so nothing is undone: ask a session on osprey to set what you want.`,
		});
		expect(kept().status).toBe("concluded");
	});

	it("is refused where no close was asked", async () => {
		keeps();

		const ended = refusal(
			await closeThere(osprey(), ASKER, fed({ act: "undo" })),
		);

		expect(ended.code).toBe(ENDS.none);
		unchanged();
	});

	it("undoes the close of the hypha asked for, not a newer one the same cell asked", async () => {
		keeps();
		keeps({}, "QEST-20261218-T3RN22");
		await closeThere(osprey(), ASKER, fed({ act: "autolyse" }));
		await closeThere(
			osprey(),
			ASKER,
			fed({ act: "autolyse", id: "QEST-20261218-T3RN22" }),
		);

		answer(await closeThere(osprey(), ASKER, fed({ act: "undo" })));

		expect(kept().status).toBe("active");
		expect(kept("QEST-20261218-T3RN22").status).toBe("concluded");
	});
});
