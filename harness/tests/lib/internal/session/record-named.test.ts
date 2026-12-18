/**
 * A held pi's naming of the command that carries its record on: which
 * hold it names for, by which road, and what it says where it names
 * none.
 */

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { KEEPS_SESSIONS_ENV } from "../../../../lib/internal/reload/laid.ts";
import { AGAIN_ENV, WAKE_ENV } from "../../../../lib/internal/session/park.ts";
import {
	ASKS_AGAIN_AFTER_MS,
	commandNames,
	FIRST_PI_UNNAMED,
	type HeldPi,
	KEEPS_NONE,
	OWN_IS_ANOTHER,
	recordNamer,
	STRICT_NAMED_NONE,
	type Unnamed,
	unnamedLine,
} from "../../../../lib/internal/session/record-named.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../lib/mesh/worker-socket.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { quietFor, until } from "../../../support/until.ts";

const SESSION = "01a24583-8364-767f-b626-0b2e14c90f66";
const CARRIES_ON = ["pi", "--session", SESSION];

const scratch = scratchFolder("record-named-");
let dir: string;
let record: string;

beforeEach(() => {
	dir = scratch();
	record = join(dir, `2026-12-16_${SESSION}.jsonl`);
	writeFileSync(record, "{}\n");
});

/** A pi on a worker machine, whose node keeps its hold. */
function onWorker(env: NodeJS.ProcessEnv = {}): HeldPi {
	return {
		env: {
			[WORKER_SOCKET_VARIABLE]: join(dir, "worker.sock"),
			[KEEPS_SESSIONS_ENV]: "1",
			...env,
		},
		pid: process.pid,
		args: ["--model", "kestrel/large"],
		session: SESSION,
		sessionFile: record,
		folder: dir,
	};
}

/**
 * A namer whose node's hold was started with `first`, and what it
 * heard; its launcher's words are read from `saysAt` where one is
 * given. Its node says the hold's own session only once `heard.own`
 * is set, as a node from before that word never does. A start made
 * again comes back as itself unless `astray` says otherwise.
 */
function namerOf(
	first: readonly string[],
	refuses?: string,
	saysAt?: string,
	astray: (
		pi: HeldPi,
	) => string | undefined | Promise<string | undefined> = () => undefined,
) {
	const heard = {
		named: [] as (readonly string[])[],
		unnamed: [] as Unnamed[],
		own: undefined as string | undefined,
		tookBack: 0,
		held: 0,
		at: 0,
	};
	const namer = recordNamer({
		say: (unnamed) => heard.unnamed.push(unnamed),
		astray,
		...(saysAt === undefined ? {} : { saysAt }),
		now: () => heard.at,
		held: async () => {
			heard.held += 1;
			return heard.own === undefined
				? { ok: true, command: first }
				: { ok: true, command: first, ownSession: heard.own };
		},
		name: async (_socket, command) => {
			heard.named.push(command);
			return refuses === undefined
				? { ok: true, held: "h1" }
				: { ok: false, why: refuses };
		},
		takeBack: async () => {
			heard.tookBack += 1;
			return { ok: true, held: "h1" };
		},
	});
	return { namer, heard };
}

describe("commandNames", () => {
	it.each([
		[["pi", "--session", SESSION], true],
		[["pi", "--session-id", SESSION, "say the seed"], true],
		[["env", "A=b", "pi", `--session=${SESSION}`], true],
		[["pi", "--session", `/home/w/sessions/2026-12-16_${SESSION}.jsonl`], true],
		[["pi", "say the seed"], false],
		[["pi", "--session", "another"], false],
		[["pi", "--session", `/home/w/x${SESSION}.jsonl`], false],
		[["pi", "--model", SESSION], false],
	])("%j names the session: %s", (command, names) => {
		expect(commandNames(command, SESSION)).toBe(names);
	});
});

describe("a pi on a worker machine", () => {
	it("names its session by its id, with the model it runs, once", async () => {
		const { namer, heard } = namerOf(["pi", "--session-id", SESSION, "seed"]);

		namer.runs(onWorker());
		await until("it is named", () => heard.named.length === 1);
		namer.ended();
		namer.ended();
		await until("its last ask is over", () => heard.held === 1);

		expect(heard.named).toEqual([[...CARRIES_ON, "--model", "kestrel/large"]]);
		expect(heard.unnamed).toEqual([]);
	});

	it("names nothing for a first pi whose hold's command names no session, and says so once", async () => {
		const { namer, heard } = namerOf(["pi", "say the seed"]);

		namer.runs(onWorker());
		await until("it says why", () => heard.unnamed.length === 1);
		namer.ended();

		expect(heard.named).toEqual([]);
		expect(heard.unnamed).toEqual([
			{ session: SESSION, why: FIRST_PI_UNNAMED, first: true },
		]);
		expect(heard.held).toBe(1);
		expect(unnamedLine(heard.unnamed[0] as Unnamed)).toBe(
			`pi: session ${SESSION} is named no command to carry its record on, a first pi: ${FIRST_PI_UNNAMED}`,
		);
	});

	it("names a first pi whose node says its hold's own session is it", async () => {
		const { namer, heard } = namerOf(["pi", "say the seed"]);
		heard.own = SESSION;

		namer.runs(onWorker());
		await until("it is named", () => heard.named.length === 1);

		expect(heard.named).toEqual([[...CARRIES_ON, "--model", "kestrel/large"]]);
		expect(heard.unnamed).toEqual([]);
	});

	it("asks again after a while for a first pi, and names it once its node says it is its hold's own", async () => {
		const { namer, heard } = namerOf(["pi", "say the seed"]);
		namer.runs(onWorker());
		await until("it says why", () => heard.unnamed.length === 1);

		heard.own = SESSION;
		heard.at = ASKS_AGAIN_AFTER_MS;
		namer.ended();

		await until("it is named", () => heard.named.length === 1);
		expect(heard.held).toBe(2);
		expect(heard.unnamed.map((one) => one.why)).toEqual([FIRST_PI_UNNAMED]);
	});

	it("names nothing while its node holds another session as its hold's own, and says so once", async () => {
		const { namer, heard } = namerOf(["pi", "say the seed"]);
		heard.own = "another";

		namer.runs(onWorker());
		await until("it says why", () => heard.unnamed.length === 1);
		namer.ended();
		heard.at = ASKS_AGAIN_AFTER_MS;
		namer.ended();
		await until("it asks again", () => heard.held === 2);

		expect(heard.named).toEqual([]);
		expect(heard.unnamed).toEqual([
			{ session: SESSION, why: OWN_IS_ANOTHER, first: false },
		]);
	});

	it.each([
		["runs strictly fenced", { PI_SANDBOX: "strict" }, STRICT_NAMED_NONE],
		["keeps no record", { [KEEPS_SESSIONS_ENV]: undefined }, KEEPS_NONE],
	])(
		"asks its node nothing where it %s, and says why once",
		async (_case, env, why) => {
			const { namer, heard } = namerOf(CARRIES_ON);

			namer.runs(onWorker(env));
			await until("it says why", () => heard.unnamed.length === 1);
			namer.ended();

			expect(heard.unnamed).toEqual([{ session: SESSION, why, first: false }]);
			expect([heard.held, heard.named.length]).toEqual([0, 0]);
		},
	);

	it("is named where the file its launcher lays says it keeps a record, though what it runs with says nothing", async () => {
		const says = join(dir, "launcher-says");
		writeFileSync(says, "keeps-sessions\n");
		const { namer, heard } = namerOf(CARRIES_ON, undefined, says);

		namer.runs(onWorker({ [KEEPS_SESSIONS_ENV]: undefined }));
		await until("it is named", () => heard.named.length === 1);

		expect(heard.unnamed).toEqual([]);
	});

	it("asks its node nothing where that file says no word, though what it runs with says it keeps one", async () => {
		const says = join(dir, "launcher-says");
		writeFileSync(says, "# no word\n");
		const { namer, heard } = namerOf(CARRIES_ON, undefined, says);

		namer.runs(onWorker());
		await until("it says why", () => heard.unnamed.length === 1);

		expect(heard.unnamed).toEqual([
			{ session: SESSION, why: KEEPS_NONE, first: false },
		]);
		expect([heard.held, heard.named.length]).toEqual([0, 0]);
	});

	it("is named again once what its hold was named was taken back", async () => {
		const { namer, heard } = namerOf(CARRIES_ON);
		namer.runs(onWorker());
		await until("it is named", () => heard.named.length === 1);

		namer.takenBack("another session");
		namer.takenBack(SESSION);

		await until("it is named again", () => heard.named.length === 2);
	});

	it("asks a node that refused again only after a while, and says why once", async () => {
		const { namer, heard } = namerOf(CARRIES_ON, "no fence said");
		namer.runs(onWorker());
		await until("it says why", () => heard.unnamed.length === 1);

		namer.ended();
		heard.at = ASKS_AGAIN_AFTER_MS;
		namer.ended();

		await until("it asks again", () => heard.named.length === 2);
		expect(heard.unnamed.map((one) => one.why)).toEqual([
			"its node wouldn't name it: no fence said",
		]);
	});

	it("waits at its start for no answer on whether it would stray, and names once one came", async () => {
		let answer: (why: string | undefined) => void = () => {};
		const { namer, heard } = namerOf(
			CARRIES_ON,
			undefined,
			undefined,
			() =>
				new Promise((resolve) => {
					answer = resolve;
				}),
		);

		namer.runs(onWorker());
		const before = { held: heard.held, named: heard.named.length };
		answer(undefined);
		await until("it is named", () => heard.named.length === 1);

		expect(before).toEqual({ held: 0, named: 0 });
		expect(heard.unnamed).toEqual([]);
	});

	it.each([
		["it would stray", "its record lies where no start reads it"],
		["it would not", undefined],
	])(
		"neither names nor refuses a session it left while it was asked whether that one would stray, answered that %s",
		async (_what, stale) => {
			const answers: ((why: string | undefined) => void)[] = [];
			const { namer, heard } = namerOf(
				CARRIES_ON,
				undefined,
				undefined,
				() =>
					new Promise((resolve) => {
						answers.push(resolve);
					}),
			);
			const next = join(dir, "2026-12-16_next.jsonl");
			writeFileSync(next, "{}\n");
			heard.own = "next";

			namer.runs(onWorker());
			namer.runs({ ...onWorker(), session: "next", sessionFile: next });
			answers[0]?.(stale);
			await until(
				"it is asked of the one it runs now",
				() => answers.length > 1,
			);
			answers[1]?.(undefined);
			await until("it is named", () => heard.named.length === 1);

			expect(heard.named).toEqual([
				["pi", "--session", "next", "--model", "kestrel/large"],
			]);
			expect(heard.unnamed).toEqual([]);
			expect(heard.held).toBe(1);
		},
	);

	it("names nothing where its runtime ended while its node was asked what its hold starts with", async () => {
		let answer: (command: readonly string[]) => void = () => {};
		const named: (readonly string[])[] = [];
		let asked = 0;
		const namer = recordNamer({
			say: () => {},
			astray: () => undefined,
			held: () =>
				new Promise((resolve) => {
					asked += 1;
					answer = (command) => resolve({ ok: true, command });
				}),
			name: async (_socket, command) => {
				named.push(command);
				return { ok: true, held: "h1" };
			},
		});

		namer.runs(onWorker());
		await until("its node is asked", () => asked === 1);
		namer.left();
		answer(CARRIES_ON);
		await quietFor(20);

		expect(named).toEqual([]);
	});

	it("names nothing by an ask that waited behind the one its runtime's end let go", async () => {
		let answer: (why: string | undefined) => void = () => {};
		const { namer, heard } = namerOf(
			CARRIES_ON,
			undefined,
			undefined,
			() =>
				new Promise((resolve) => {
					answer = resolve;
				}),
		);

		namer.runs(onWorker());
		// A run's end while the first is still asked waits behind it.
		namer.ended();
		namer.left();
		answer(undefined);
		await quietFor(20);
		answer(undefined);
		await quietFor(20);

		expect({ named: heard.named, held: heard.held }).toEqual({
			named: [],
			held: 0,
		});
	});

	it("names nothing of an ask its runtime's end let go, and is asked again at its next run's end where it stayed", async () => {
		let answer: (why: string | undefined) => void = () => {};
		const { namer, heard } = namerOf(
			CARRIES_ON,
			undefined,
			undefined,
			() =>
				new Promise((resolve) => {
					answer = resolve;
				}),
		);

		namer.runs(onWorker());
		namer.left();
		answer(undefined);
		await quietFor(20);
		const letGo = { named: [...heard.named], held: heard.held };
		namer.ended();
		answer(undefined);
		await until("it is named", () => heard.named.length === 1);

		expect(letGo).toEqual({ named: [], held: 0 });
		expect(heard.unnamed).toEqual([]);
	});

	it("takes its naming back as it goes on to a conversation with no record", async () => {
		const { namer, heard } = namerOf(CARRIES_ON);
		namer.runs(onWorker());
		await until("it is named", () => heard.named.length === 1);

		namer.runs({ ...onWorker(), session: "next", sessionFile: undefined });

		await until("it is taken back", () => heard.tookBack === 1);
	});
});

describe("a pi its holder runs itself", () => {
	/** As its holder starts it: a wake file, its record beside it, an again file. */
	function heldHere(): HeldPi {
		const wake = join(dir, "h1.wake");
		writeFileSync(join(dir, "h1.json"), JSON.stringify({ pid: process.pid }));
		const env = { [WAKE_ENV]: wake, [AGAIN_ENV]: join(dir, "h1.again") };
		return { ...onWorker(), env: { ...onWorker().env, ...env }, args: [] };
	}

	it("writes the file its holder reads its next command from, and asks no node", async () => {
		const { namer, heard } = namerOf(["pi", "say the seed"]);
		const its = heldHere();

		namer.runs(its);
		await until("the file is written", () => existsSync(join(dir, "h1.again")));

		const command: string[] = JSON.parse(
			readFileSync(join(dir, "h1.again"), "utf8"),
		);
		expect(command.slice(-2)).toEqual(["--session", record]);
		expect(heard.held).toBe(0);

		namer.runs({ ...its, session: "next", sessionFile: undefined });
		await until("it is taken away", () => !existsSync(join(dir, "h1.again")));
	});

	it("says why where a start made again would drop a flag", async () => {
		const { namer, heard } = namerOf(CARRIES_ON);

		namer.runs({ ...heldHere(), args: ["-e", "an-extension.ts"] });

		await until("it says why", () => heard.unnamed.length === 1);
		expect(heard.unnamed[0]?.why).toBe("starting again would drop -e");
		expect(
			existsSync(join(dir, "h1.again")),
			"its holder is named no command where a start would stray",
		).toBe(false);
	});
});
