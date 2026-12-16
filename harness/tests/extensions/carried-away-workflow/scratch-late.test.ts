/**
 * A session that came on without its scratch's archive lays it once
 * it has landed, as a run of it begins, and is told in that run: an
 * arrival waits a minute for the archive alone and nothing looked for
 * it after, so a slow share's archive lay beside its done file while
 * the session worked on without its notes.
 */
import {
	existsSync,
	mkdirSync,
	readFileSync,
	renameSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { recordArrival } from "../../../lib/internal/carry/arrival-record.ts";
import { absentSaid } from "../../../lib/internal/carry/crossing.ts";
import {
	readHandover,
	writeHandover,
} from "../../../lib/internal/carry/handover.ts";
import { LAID_LATE_TOLD } from "../../../lib/internal/carry/scratch-late.ts";
import { packedBeside } from "../../../lib/internal/carry/scratch-packed.ts";
import { turnAway } from "../../../lib/internal/session/turned-away.ts";
import {
	context,
	folder,
	loaded,
	NOW,
	putBack,
	QUEST,
	SESSION,
} from "./support/pi.ts";

afterEach(putBack);

const ARCHIVE = `${SESSION}.scratch.tar`;

/**
 * Hyphae's scratch on a machine the session came to from kestrel
 * without its scratch's archive, as its arrival recorded it, and what
 * lands that archive beside its done file.
 */
async function cameOnWithout() {
	const workspaces = folder("workspaces");
	const scratch = join(workspaces, QUEST);
	const from = join(scratch, "handover", "kestrel");
	const left = join(folder("left"), QUEST);
	mkdirSync(join(left, "labs"), { recursive: true });
	writeFileSync(join(left, "labs", "out.txt"), "ran\n");
	const staged = folder("staged");
	const packed = await packedBeside(left, staged, SESSION, []);
	if (packed === undefined) throw new Error("the scratch wasn't packed");
	mkdirSync(from, { recursive: true });
	const done = writeHandover(from, {
		session: SESSION,
		quest: QUEST,
		cwd: "~",
		trees: [],
		scratch: packed.said,
		sizes: { [ARCHIVE]: statSync(join(staged, ARCHIVE)).size },
	});
	const handover = readHandover(done);
	if (handover === undefined) throw new Error("the done file doesn't read");
	recordArrival(scratch, SESSION, {
		at: new Date(NOW - 60_000).toISOString(),
		from: "kestrel",
		whole: true,
		said: [],
		scratch: {
			laid: false,
			files: 0,
			bytes: 0,
			stayed: [
				{ path: ARCHIVE, why: absentSaid(handover, ARCHIVE), needed: true },
			],
			stayedNeeded: 1,
		},
	});
	return {
		workspaces,
		scratch,
		lands: () => renameSync(join(staged, ARCHIVE), join(from, ARCHIVE)),
	};
}

/** A run of the session beginning in `handlers`' pi: what the run is given. */
const begins = (handlers: ReturnType<typeof loaded>, ctx: unknown) =>
	handlers.get("before_agent_start")?.({ messageType: "user" }, ctx);

describe("a session that came on without its scratch's archive", () => {
	it("lays it as the first run begins after it landed, and is told in that run, once", async () => {
		const one = await cameOnWithout();
		const handlers = loaded({ workspaces: one.workspaces });
		const { ctx } = context("tui");

		expect(
			await begins(handlers, ctx),
			"a run before it landed is given nothing",
		).toBeUndefined();

		one.lands();
		const given = (await begins(handlers, ctx)) as {
			message: { customType: string; content: string; display: boolean };
		};

		expect(given.message.customType).toBe(LAID_LATE_TOLD);
		expect(given.message.display, "it is shown").toBe(true);
		expect(given.message.content).toContain(
			"landed on this machine after the session started here, and is laid now: 1 file, 4 bytes.",
		);
		expect(readFileSync(join(one.scratch, "labs/out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(
			await begins(handlers, ctx),
			"the next run is given nothing more",
		).toBeUndefined();
	});

	it("lays nothing in a pi that turned the session away, whose copy runs elsewhere", async () => {
		const one = await cameOnWithout();
		const handlers = loaded({ workspaces: one.workspaces });
		const { ctx } = context("tui");
		one.lands();
		turnAway(SESSION, "it runs on kestrel");

		expect(await begins(handlers, ctx)).toBeUndefined();
		expect(existsSync(join(one.scratch, "labs/out.txt")), "a file laid").toBe(
			false,
		);
	});

	it("gives a run nothing, and fails none, where no arrival of the session is recorded", async () => {
		const handlers = loaded({ workspaces: join(folder("none"), "missing") });
		const { ctx } = context("tui");

		expect(await begins(handlers, ctx)).toBeUndefined();
	});
});
