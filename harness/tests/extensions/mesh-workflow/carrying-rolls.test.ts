/**
 * A session's own carry rolling its log: only for a machine whose
 * word says its arrival lays the whole log that follows, by the roll
 * the session's pi said, and refused where an earlier carry's whole
 * log hasn't been laid here yet, so that log is never left on a
 * machine the session has gone from.
 */

import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import {
	handoverOf,
	readHandover,
} from "../../../lib/internal/carry/handover.ts";
import {
	PARENT,
	parentNamedIn,
	ROLLED_PAST,
} from "../../../lib/internal/carry/log-rolled.ts";
import { rollsWith } from "../../../lib/internal/carry/rolls-here.ts";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import {
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";
import {
	HEADER,
	line,
	rolledOf,
} from "../../lib/internal/carry/support/rolling.ts";
import { loaded, session } from "./support/carrying.ts";

const made: string[] = [];
const unsaid: (() => void)[] = [];
afterEach(() => {
	for (const id of ["s-rolls", "s-whole", "s-again", "s-older"])
		closeLanded(id);
	for (const unsay of unsaid.splice(0)) unsay();
	removeAll(made);
});

const QUEST = "QEST-20261217-ROLLSW";

/** A machine's word that its arrival lays a rolled log's parent. */
const LAYS = '{"takes":1,"sessionParent":true}';

/**
 * The session `id`, loaded on the quest, its log past the size one is
 * rolled past and its pi saying a roll keeps the log's last line;
 * `cameRolled` is whether an earlier carry rolled it, its record
 * naming the parent's place beside it here.
 */
function rolling(id: string, cameRolled = false) {
	const home = folder(made, "home");
	const name = `2026-12-10_${id}.jsonl`;
	const file = join(folder(made, "sessions"), name);
	const record = rolledOf(`${file}${PARENT}`, ["a"]).entries[1];
	const whole = [
		HEADER,
		line("a", null, "x".repeat(ROLLED_PAST)),
		...(cameRolled ? [JSON.stringify(record)] : []),
		line("b", "a"),
	];
	writeFileSync(file, `${whole.join("\n")}\n`);
	loaded(id, QUEST);
	unsaid.push(rollsWith(id, (_sessions, parent) => rolledOf(parent, ["b"])));
	const into = handoverOf(questWorkspacesRoot(), QUEST, thisMachine());
	return { ctx: session(id, home, file), home, name, into };
}

describe("a session's own carry of a log its pi rolls", () => {
	it("goes rolled, its done file naming the whole log that follows, to a machine that says it lays one", async () => {
		const { ctx, home, name, into } = rolling("s-rolls");

		const done = await carryThisSession(
			ctx,
			{ to: "skiff", takes: LAYS },
			{ home },
		);

		const handover = readHandover(done);
		expect(handover?.sessionFile).toBe(`${name}.gz`);
		expect(handover && parentNamedIn(handover)?.file).toBe(
			`${name}${PARENT}.gz`,
		);
		expect(
			existsSync(join(into, `${name}${PARENT}.gz`)),
			"the whole log is staged beside the done file",
		).toBe(true);
	});

	it("goes whole to a machine that said no such thing, and by a carry no order asked", async () => {
		const { ctx, home, name } = rolling("s-whole");

		const done = await carryThisSession(ctx, "skiff", { home });

		const handover = readHandover(done);
		expect(handover?.sessionFile).toBe(name);
		expect(Object.keys(handover ?? {})).not.toContain("sessionParent");
	});

	it("is refused, writing no done file, while the whole log an earlier carry rolled it from has yet to be laid here", async () => {
		const { ctx, home, name, into } = rolling("s-again", true);

		await expect(
			carryThisSession(ctx, { to: "skiff", takes: LAYS }, { home }),
		).rejects.toThrow(
			`its whole log, which follows it from the machine it left, hasn't been laid here yet as ${name}${PARENT}, so it stays here until that is, or that log would be whole on no machine`,
		);

		expect(
			existsSync(join(into, "s-again.done.json")),
			"no done file is written",
		).toBe(false);
		expect(existsSync(join(into, `${name}.gz`)), "nothing staged").toBe(false);
	});

	it("is refused, with that log laid here, for a machine whose word says it lays none", async () => {
		const { ctx, home, name, into } = rolling("s-older", true);
		writeFileSync(`${ctx.sessionManager.getSessionFile()}${PARENT}`, HEADER);

		await expect(
			carryThisSession(ctx, { to: "skiff", takes: '{"takes":1}' }, { home }),
		).rejects.toThrow(
			`its whole log lies here as ${name}${PARENT}, and skiff says nothing of laying one where a session lands, so it stays here until that machine's harness does, or the session would land where it can't read its own log`,
		);

		expect(
			existsSync(join(into, "s-older.done.json")),
			"no done file is written",
		).toBe(false);
	});
});
