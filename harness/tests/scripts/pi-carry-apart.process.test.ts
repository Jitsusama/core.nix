/**
 * pi-carry's settle and its arrival of one session, kept apart on a
 * machine as the script itself runs them: each form of a settle lets
 * nothing go while an arrival's mark stands in the machine's state,
 * and an arrival reads nothing before a settle's mark is gone.
 */

import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, unlinkSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivalUnderWay,
	type Work,
} from "../../lib/internal/carry/settle-arrive-apart.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import {
	linesOf,
	machineIn,
	PI_CARRY,
	piCarry,
} from "./support/carry-machines.ts";

const QUEST = "QEST-20261218-APART1";
const SESSION = "01a19111-pi-apart";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine, and a mark of `work` on the session there as another process laid it just now. */
function machineMarked(work: Work) {
	const { env } = machineIn(made, "left", folder(made, "cache"));
	const dir = join(
		env.XDG_STATE_HOME ?? "",
		"pi",
		"agentic-harness.pi",
		"carry-settle",
		"apart",
	);
	mkdirSync(dir, { recursive: true });
	const mark = join(dir, `${QUEST}.${SESSION}.${work}.another`);
	writeFileSync(mark, "4242");
	return { env, mark };
}

describe("pi-carry settle while an arrival of its session is under way", () => {
	it("lets nothing go asked of the whole carry, and ends 1 on why", {
		timeout: 60_000,
	}, async () => {
		const { env } = machineMarked("arriving");

		const { code, lines } = await piCarry(
			env,
			"settle",
			QUEST,
			"--session",
			SESSION,
		);

		expect(lines).toEqual([{ kind: "failed", why: arrivalUnderWay(SESSION) }]);
		expect(code).toBe(1);
	});

	it("lets nothing of the scratch go asked with its landing's word, and ends 1 on why", {
		timeout: 60_000,
	}, () => {
		const { env } = machineMarked("arriving");
		const handed = JSON.stringify({
			on: "elsewhere-machine",
			arrival: { session: SESSION, whole: true },
		});

		const ran = spawnSync(
			"node",
			[
				"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
				PI_CARRY,
				"settle",
				QUEST,
				"--session",
				SESSION,
				"--landed",
			],
			{ env, input: handed, encoding: "utf8" },
		);

		expect(linesOf(ran.stdout)).toEqual([
			{ kind: "failed", why: arrivalUnderWay(SESSION) },
		]);
		expect(ran.status).toBe(1);
	});
});

describe("pi-carry arrive while a settle of its session is under way", () => {
	it("says it waits and looks for no done file until that settle's mark is gone", {
		timeout: 60_000,
	}, async () => {
		const { env, mark } = machineMarked("settling");
		const freshens = setInterval(() => {
			const now = new Date();
			utimesSync(mark, now, now);
		}, 200);
		let said = "";
		let looked = "";

		const arriving = spawn(
			"node",
			[
				"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
				PI_CARRY,
				"arrive",
				QUEST,
				"--from",
				"elsewhere-machine",
				"--session",
				SESSION,
			],
			{ env, stdio: ["ignore", "pipe", "pipe"] },
		);
		const closed = new Promise<void>((resolve) => {
			arriving.on("close", () => resolve());
		});
		/** Ends once what `read` answers holds `words`, or the arrival ended. */
		const says = (words: string, read: () => string) =>
			new Promise<void>((resolve) => {
				const look = setInterval(() => {
					if (read().includes(words)) resolve();
				}, 20);
				void closed.then(resolve);
				void closed.then(() => clearInterval(look));
			});
		arriving.stderr.on("data", (piece: Buffer) => {
			said += piece.toString("utf8");
		});
		arriving.stdout.on("data", (piece: Buffer) => {
			looked += piece.toString("utf8");
		});
		await says("waits for it to end", () => said);
		const waiting = { said, looked };
		clearInterval(freshens);
		unlinkSync(mark);
		await says(".done.json", () => looked + said);
		arriving.kill("SIGTERM");
		await closed;

		expect(waiting, "while the settle's mark stood").toEqual({
			said: `pi-carry: a settle of session ${SESSION} is under way here; this arrival waits for it to end\n`,
			looked: "",
		});
		expect(looked + said, "once the mark was gone").toMatch(
			/"kind":"waiting","file":"[^"]*01a19111-pi-apart\.done\.json"/,
		);
	});
});
