/**
 * The mesh as a session meets it: messages reach it as context at the
 * attention they bear, never as a prompt that stops what it is doing,
 * and never not at all.
 *
 * What pins that here is what pi is handed: the delivery options, and
 * the digest a glance arrives in. pi's own rules decide the rest:
 * without a turn, a message sent mid-run is appended once the current
 * step's tool results are in, one sent while idle is appended with no
 * turn, and one returned from before_agent_start opens the next run.
 *
 * This file keeps what a session's presence says; the rest of the mesh
 * as a session meets it is in the mesh-*.test.ts files beside it, each
 * by what its cases test, over the setup in support/mesh.ts.
 */

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { automatedText } from "../../../lib/internal/automated.ts";
import { ownWordsAsk } from "../../../lib/internal/quest/sessions/necromass.ts";
import {
	SESSION_LANDED,
	SESSION_UNLANDED,
} from "../../../lib/internal/session/landings.ts";
import { SESSION_WANTS } from "../../../lib/internal/session/wants.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { askWasStartedAt } from "../../../lib/mesh/typed-mark.ts";
import {
	type MarkingNode,
	markingNode,
} from "../../lib/mesh/support/marking-node.ts";
import {
	fixture,
	pausedByItsPerson,
	session,
	startSession,
} from "./support/mesh.ts";

/** What a cell's sprout hands a session as its first words. */
const SPROUTED = "The cell VTE40Q sprouted this session from its words";

describe("groups", () => {
	it("says in presence what this session waits on, from the bus, held until it starts", async () => {
		const kept = () =>
			createPresences(join(fixture.paths.mesh, "presence")).of(session)?.wants;
		const held = {
			kind: "approval",
			since: "2026-10-22T08:00:00.000Z",
			said: "Push to main?",
		};
		const asked = {
			kind: "question",
			since: "2026-10-22T08:05:00.000Z",
			said: "Which launcher?",
		};

		const { emit } = await startSession(
			{},
			{},
			[],
			undefined,
			undefined,
			(early) => early(SESSION_WANTS, held),
		);
		const withId = (want: { kind: string; since: string }) => ({
			...want,
			id: `${want.kind}@${want.since}`,
		});
		expect(kept()).toEqual(withId(held));

		emit(SESSION_WANTS, asked);
		expect(kept()).toEqual(withId(held));
		emit(SESSION_WANTS, { kind: "approval", said: null });
		expect(kept()).toEqual(withId(asked));
		emit(SESSION_WANTS, { kind: "question", said: null });
		expect(kept()).toBeUndefined();
		emit(SESSION_WANTS, { kind: "lunch", since: held.since, said: "hi" });
		expect(kept()).toBeUndefined();
	});

	it("keeps in presence what this session landed, from the bus, held until it starts", async () => {
		const kept = () =>
			createPresences(join(fixture.paths.mesh, "presence"))
				.of(session)
				?.landings?.map((one) => one.ref);
		const landing = (ref: string) => ({
			at: new Date().toISOString(),
			ref,
			what: `${ref} landed`,
		});

		const { emit } = await startSession(
			{},
			{},
			[],
			undefined,
			undefined,
			(early) => early(SESSION_LANDED, landing("agentic-harness.pi#920")),
		);
		expect(kept()).toEqual(["agentic-harness.pi#920"]);

		emit(SESSION_LANDED, landing("PLAN-20261030-QMUYBH#15"));
		expect(kept()).toEqual([
			"PLAN-20261030-QMUYBH#15",
			"agentic-harness.pi#920",
		]);
		// An untick takes its item back.
		emit(SESSION_UNLANDED, { ref: "PLAN-20261030-QMUYBH#15" });
		expect(kept()).toEqual(["agentic-harness.pi#920"]);
	});
});

describe("a message that names no group", () => {
	it("says nothing in presence of what the file holds, as a session starts", async () => {
		fixture.paths = {
			...fixture.paths,
			waiting: join(fixture.root, "waiting"),
		};
		mkdirSync(fixture.paths.waiting ?? "", { recursive: true });
		writeFileSync(
			join(fixture.root, "waiting", "7M6JKG.json"),
			JSON.stringify({
				updated: "2026-10-26T03:00:00.000Z",
				quest: "QEST-20261021-7M6JKG",
				items: [
					{
						id: "look",
						title: "Look at the sheet",
						why: "His taste",
						minutes: 1,
						when: "now",
						window: null,
						quest: "QEST-20261021-7M6JKG",
						ready: true,
					},
				],
			}),
		);

		await startSession();

		expect(
			createPresences(join(fixture.paths.mesh, "presence")).of(session)?.wants,
		).toBeUndefined();
	});

	it("keeps what waits on the person where the launcher reads it, and out of presence", async () => {
		fixture.paths = {
			...fixture.paths,
			waiting: join(fixture.root, "waiting"),
		};
		const { tools } = await startSession();
		const wait = (params: Record<string, unknown>) =>
			tools.get("mesh_wait")?.execute("call-w", params);
		const file = join(fixture.root, "waiting", "7M6JKG.json");
		const presence = () =>
			createPresences(join(fixture.paths.mesh, "presence")).of(session);

		const unknowable = await wait({
			id: "eero-login",
			title: "Log in to eero",
			why: "Only Joel has the account",
			minutes: 2,
		});
		expect(unknowable?.content[0]?.text).toContain(
			"Nothing was kept: say how it will be known done",
		);
		expect(existsSync(file), `${file} is not written`).toBe(false);

		// Nothing writes the file a sign-in would be heard from, so an item
		// waiting on one would never clear.
		const signin = await wait({
			id: "eero-login",
			title: "Log in to eero",
			why: "Only Joel has the account",
			minutes: 2,
			doneWhen: { signal: "signin:eero" },
			steps: ["Open the eero app", "Sign in"],
		});
		expect(signin?.content[0]?.text).toContain(
			"Nothing was kept: nothing says signin:eero yet",
		);
		expect(existsSync(file), `${file} is not written`).toBe(false);

		const kept = await wait({
			id: "eero-login",
			title: "Log in to eero",
			why: "Only Joel has the account",
			minutes: 2,
			when: "now",
			doneWhen: { check: "eero-signed-in" },
			steps: ["Open the eero app", "Sign in"],
		});

		expect(kept?.content[0]?.text).toContain("Kept eero-login");
		expect(kept?.content[0]?.text).toContain(
			"clears itself once `eero-signed-in` succeeds",
		);
		// No daemon judges here, so the session runs its check itself.
		expect(kept?.content[0]?.text).toContain(
			"No desktop's daemon judges checks here, so this session runs its own while it runs: as it starts, as each run of it ends and on its clock between. Once it has ended nothing judges them: say the item again from the session that takes it up, or settle it with done: true.",
		);
		expect(kept?.content[0]?.text).not.toContain("so settle it with done");
		// Joel, 8 November: "I have no clue what to act on or even how."
		const stepless = await wait({
			id: "router-look",
			title: "Look at the router",
			why: "Only Joel is home",
			minutes: 1,
			doneWhen: { by: "person" },
		});
		expect(stepless?.content[0]?.text).toContain("give the steps he takes");
		const later = await wait({
			id: "router-look",
			title: "Look at the router",
			why: "Only Joel is home",
			minutes: 1,
			readyWhen: { signal: "switch:d6f916e3" },
			doneWhen: { by: "person" },
			steps: ["Look at its light"],
		});
		expect(later?.content[0]?.text).toContain(
			"Nothing hears signals yet, since the desktop's daemon hasn't written its verdicts, so say it again with ready: true once it is.",
		);
		await wait({ id: "router-look", done: true });
		mkdirSync(join(fixture.root, "verdicts"), { recursive: true });
		writeFileSync(
			join(fixture.root, "verdicts", "verdicts.json"),
			JSON.stringify({ v: 1, updated: new Date().toISOString(), items: {} }),
		);
		const judged = await wait({
			id: "router-look",
			title: "Look at the router",
			why: "Only Joel is home",
			minutes: 1,
			readyWhen: { signal: "switch:d6f916e3" },
			doneWhen: { by: "person" },
			steps: ["Look at its light"],
		});
		expect(judged?.content[0]?.text).not.toContain("Nothing hears");
		await wait({ id: "router-look", done: true });
		expect(JSON.parse(readFileSync(file, "utf8"))).toMatchObject({
			v: 2,
			quest: "QEST-20261021-7M6JKG",
			items: [
				{
					id: "eero-login",
					title: "Log in to eero",
					why: "Only Joel has the account",
					minutes: 2,
					when: "now",
					quest: "QEST-20261021-7M6JKG",
					ready: true,
					doneWhen: { check: "eero-signed-in" },
					steps: ["Open the eero app", "Sign in"],
					// The daemon refuses a strict session's check; this one runs open.
					owner: { session, sandbox: "none" },
					raisedAt: expect.any(String),
					checkedAt: expect.any(String),
				},
			],
		});
		expect(presence()?.wants).toBeUndefined();
		expect(presence()?.state).not.toBe("waiting");

		const refused = await wait({ id: "look", title: "Look" });
		expect(refused?.content[0]?.text).toContain("Nothing was kept");

		await wait({ id: "eero-login", done: true });

		expect(existsSync(file), `${file} is removed`).toBe(false);
		expect(presence()?.wants).toBeUndefined();
	});
});

describe("presence", () => {
	it("names this process, so others can ask whether it is still there", async () => {
		await startSession();

		const own = createPresences(join(fixture.paths.mesh, "presence")).of(
			session,
		);

		expect(own?.owner?.pid).toBe(process.pid);
	});

	it("says whether the peer is mid-run", async () => {
		const { fire } = await startSession();
		const own = () =>
			createPresences(join(fixture.paths.mesh, "presence")).of(session)?.busy;

		expect(own(), "a peer not yet running reads as not busy").toBe(false);
		await fire("agent_start");
		expect(own(), "a peer mid-run reads as busy").toBe(true);
		await fire("agent_end");
		expect(own(), "a peer whose run ended reads as not busy").toBe(false);
	});

	it("says a run's step and what its model calls took, from pi's events", async () => {
		const { fire } = await startSession();
		const own = () =>
			createPresences(join(fixture.paths.mesh, "presence")).of(session);
		const answer = {
			role: "assistant",
			provider: "anthropic",
			model: "claude-opus-5-5",
			content: [],
			usage: {
				input: 5,
				output: 40,
				cacheRead: 9_000,
				cacheWrite: 100,
				cost: { total: 0.1 },
			},
		};

		await fire("agent_start");
		await fire("turn_start", { turnIndex: 0, timestamp: Date.now() });
		expect(own()?.stepDetail).toMatchObject({ kind: "thinking" });
		await fire("message_update", { message: answer });
		await fire(
			"message_end",
			{ message: answer },
			{
				getContextUsage: () => ({
					tokens: 9_145,
					contextWindow: 200_000,
					percent: 4,
				}),
			},
		);
		await fire("tool_execution_start", {
			toolName: "bash",
			args: { command: "pnpm check" },
		});
		await fire("agent_end");

		expect(own()?.stepDetail).toBeUndefined();
		expect(own()?.usage).toMatchObject({
			"gen_ai.request.model": "claude-opus-5-5",
			"gen_ai.provider.name": "anthropic",
			today: { "gen_ai.usage.cache_read.input_tokens": 9_000 },
			context: { used: 9_145, limit: 200_000 },
			turns: { today: 1, last: { first_token_ms: expect.any(Number) } },
			"pi.cost.usd": { last: 0.1, today: 0.1 },
		});
	});

	it("keeps a pause through a reload, until the person types in the window", async () => {
		const presences = pausedByItsPerson();
		let aborted = 0;
		const { fire } = await startSession({}, { abort: () => aborted++ });
		expect(presences.of(session)?.state).toBe("paused");

		await fire("input", { source: "extension", text: "a job's report" });
		await fire("agent_start");
		expect(aborted).toBe(1);

		await fire("agent_end");
		await fire("input", { source: "interactive", text: "what now?" });
		await fire("agent_start");
		expect(aborted).toBe(1);
		expect(presences.of(session)?.state).toBe("busy");
	});

	it("says a person drives it once a person's words reach it, and not before", async () => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		const { fire } = await startSession();
		expect(presences.of(session)?.driven, "undriven at first").toBe(false);

		await fire("input", {
			source: "extension",
			text: automatedText("background work is reporting", "j1 exited 0"),
		});
		expect(presences.of(session)?.driven, "the harness is no person").toBe(
			false,
		);
		expect(presences.of(session)?.spoken_at, "nor a time").toBeUndefined();
		await fire("input", { source: "rpc", text: "ship it" });
		expect(presences.of(session)?.driven, "a client's prompt is").toBe(true);
		const spoken = Date.parse(presences.of(session)?.spoken_at ?? "");
		expect(Date.now() - spoken, "and when, as it came").toBeLessThan(5_000);
		expect(Date.now() - spoken).toBeGreaterThanOrEqual(0);
	});

	// It comes as an extension's line under no header, as a launcher's
	// talk does, minutes or days after they last wrote in the session.
	it("dates no line by the ask its quest's end sends it", async () => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		const wrote = "2020-05-01T09:30:00.000Z";
		const { fire } = await startSession({}, {}, [
			{
				type: "message",
				timestamp: wrote,
				message: { role: "user", content: "fix the lock" },
			},
		]);

		await fire("input", {
			source: "extension",
			text: ownWordsAsk("its quest being ended"),
		});

		expect(presences.of(session)?.spoken_at, "when they wrote").toBe(wrote);
	});

	it("says a person drives it from the log it starts on", async () => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		const wrote = {
			type: "message",
			timestamp: "2020-05-01T09:30:00.000Z",
			message: { role: "user", content: [{ type: "text", text: "." }] },
		};
		const log = [wrote];
		const { reload } = await startSession({}, {}, log);
		expect(presences.of(session)?.driven, "a lone dot is a person's").toBe(
			true,
		);
		expect(presences.of(session)?.spoken_at, "and when, by its date").toBe(
			wrote.timestamp,
		);

		// The log dates a line as it is appended, later than its input
		// said: a reload that read it would move the time, nobody writing.
		log.push({ ...wrote, timestamp: "2020-05-01T09:30:07.000Z" });
		await reload();
		expect(presences.of(session)?.spoken_at, "left by a reload").toBe(
			wrote.timestamp,
		);
	});

	// P2VUG0, 15 December: a cell's sprout handed a plain pi its first
	// words on the command line, which pi reads as it reads a typed line,
	// and its presence said the person spoke at that second.
	it("says nobody drives it for words pi's command line handed it, until a person types", async () => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		const argv = process.argv;
		process.argv = [...argv.slice(0, 2), SPROUTED];
		try {
			const { fire } = await startSession();

			await fire("input", { source: "interactive", text: SPROUTED });
			expect(presences.of(session)?.driven, "a start's words").toBe(false);
			expect(presences.of(session)?.spoken_at, "nor a time").toBeUndefined();

			await fire("input", { source: "interactive", text: "go on" });
			expect(presences.of(session)?.driven, "a line typed after").toBe(true);
		} finally {
			process.argv = argv;
		}
	});

	it("leaves the words a start handed it out of what its log says the person wrote", async () => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		const line = (text: string, timestamp: string) => ({
			type: "message",
			timestamp,
			message: { role: "user", content: [{ type: "text", text }] },
		});
		const handed = {
			type: "custom",
			customType: "session-start-handed",
			data: { first: SPROUTED, files: false, later: [] },
		};
		const log: unknown[] = [handed, line(SPROUTED, "2020-05-01T09:30:00.000Z")];
		const { reload } = await startSession({}, {}, log);
		expect(presences.of(session)?.driven, "a start's words alone").toBe(false);
		expect(presences.of(session)?.spoken_at, "nor a time").toBeUndefined();

		const typed = line("go on", "2020-05-01T09:40:00.000Z");
		log.push(typed);
		await reload();
		expect(presences.of(session)?.spoken_at, "the line typed after").toBe(
			typed.timestamp,
		);
	});

	// A line written while no peer of this session heard it, as where
	// its presence stood on another machine, is dated by the log alone.
	it("takes a later line its log holds at a start that is no reload", async () => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		const wrote = {
			type: "message",
			timestamp: "2020-05-01T09:30:00.000Z",
			message: { role: "user", content: "fix the lock" },
		};
		const log = [wrote];
		const { restart } = await startSession({}, {}, log);
		expect(presences.of(session)?.spoken_at).toBe(wrote.timestamp);

		const unheard = "2020-05-02T14:00:00.000Z";
		log.push({ ...wrote, timestamp: unheard });
		await restart();

		expect(presences.of(session)?.spoken_at, "the later of the two").toBe(
			unheard,
		);
	});
});

// A start a node makes hands a pi of its own its first text in the
// environment. The node lays a mark of that text only where it saw the
// person's own login ask the start, and says `typed` only where the
// ask said they typed it: the session asks once its presence is said.
describe("the first text a start handed a session, asked of its node", () => {
	const FIRST =
		"The person sprouted this session from their words: mend the harbour";
	const SUM = createHash("sha256").update(FIRST, "utf8").digest("hex");
	const AT = Date.parse("2026-12-17T09:00:00.000Z");
	const MARK = { surface: "ostiole", at: AT, typed: true };
	let standIn: MarkingNode | undefined;
	afterEach(async () => {
		await standIn?.close();
		standIn = undefined;
	});

	/**
	 * A session started with {@link FIRST} beside a node at its realm's
	 * own socket that answers each `WasStarted` with `answer`, and every
	 * other word as a node that doesn't know it.
	 */
	async function startedBeside(answer: string) {
		const runtime = join(fixture.root, "run");
		mkdirSync(join(runtime, "mycelium"), { recursive: true });
		const node = await markingNode(
			join(runtime, "mycelium", "work.sock"),
			(asked: unknown) =>
				typeof asked === "object" && asked !== null && "WasStarted" in asked
					? answer
					: '{"Err":"not a request: no word this stand-in knows"}',
		);
		standIn = node;
		const started = await startSession({
			MYCELIUM_REALM: "work",
			XDG_RUNTIME_DIR: runtime,
			QUEST_WORKFLOW_FIRST_TEXT: FIRST,
		});
		/** What the log keeps of the node's word, once it has said one. */
		const kept = async () => {
			const said = () =>
				started.entries.filter((one) => one.type === "session-start-asked");
			await vi.waitFor(() => expect(said()).toHaveLength(1));
			return said()[0]?.data;
		};
		const asks = () =>
			node.heard
				.flat()
				.filter(
					(one) =>
						typeof one === "object" && one !== null && "WasStarted" in one,
				);
		return { ...started, kept, asks };
	}

	it("marks the session as one the person drives, from when the node saw them ask, where the node vouches they typed it", async () => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		const { kept, asks } = await startedBeside(
			JSON.stringify({ Ok: { WasStarted: MARK } }),
		);

		expect(await kept()).toEqual({ sha: SUM, answer: "marked", ...MARK });
		expect(asks(), "asked once, by its session and the text's sum").toEqual([
			{ WasStarted: { session, sha: SUM } },
		]);
		expect(presences.of(session)?.driven).toBe(true);
		expect(presences.of(session)?.spoken_at).toBe(new Date(AT).toISOString());
	});

	it.each([
		["holds no mark", '{"Ok":{"WasStarted":null}}', "unmarked"],
		[
			"says they typed none of it",
			JSON.stringify({ Ok: { WasStarted: { ...MARK, typed: false } } }),
			"marked",
		],
		[
			"is from before the word",
			'{"Err":"not a request: unknown variant `WasStarted`"}',
			"older",
		],
	])("says nobody drives it where the node %s", async (_, answer, said) => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		const { kept, asks } = await startedBeside(answer);

		expect(await kept()).toMatchObject({ sha: SUM, answer: said });
		expect(asks()).toHaveLength(1);
		expect(presences.of(session)?.driven).toBe(false);
		expect(presences.of(session)?.spoken_at).toBeUndefined();
	});

	// A refusal drops no mark: a node refuses an ask that came before it
	// took the session's presence, and answers the next.
	it("asks once more where the node refused, and takes its word then", async () => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		let refusals = 0;
		const runtime = join(fixture.root, "run");
		mkdirSync(join(runtime, "mycelium"), { recursive: true });
		standIn = await markingNode(
			join(runtime, "mycelium", "work.sock"),
			(asked: unknown) => {
				if (
					typeof asked !== "object" ||
					asked === null ||
					!("WasStarted" in asked)
				) {
					return '{"Err":"not a request: no word this stand-in knows"}';
				}
				return refusals++ === 0
					? '{"Err":"no presence says this session yet: ask once it stands"}'
					: JSON.stringify({ Ok: { WasStarted: MARK } });
			},
		);

		await startSession({
			MYCELIUM_REALM: "work",
			XDG_RUNTIME_DIR: runtime,
			QUEST_WORKFLOW_FIRST_TEXT: FIRST,
		});

		// The second ask comes a node's patience after the first.
		await vi.waitFor(() => expect(presences.of(session)?.driven).toBe(true), {
			timeout: 5_000,
		});
		expect(refusals, "asked twice, and no more").toBe(2);
	});

	it("reads the node's vouch from the log at a later start, and asks no more", async () => {
		const presences = createPresences(join(fixture.paths.mesh, "presence"));
		const vouched = {
			type: "custom",
			customType: "session-start-asked",
			data: { sha: SUM, answer: "marked", ...MARK },
		};
		const runtime = join(fixture.root, "run");
		mkdirSync(join(runtime, "mycelium"), { recursive: true });
		standIn = await markingNode(
			join(runtime, "mycelium", "work.sock"),
			() => '{"Ok":{"WasStarted":null}}',
		);

		await startSession(
			{
				MYCELIUM_REALM: "work",
				XDG_RUNTIME_DIR: runtime,
				QUEST_WORKFLOW_FIRST_TEXT: FIRST,
			},
			{},
			[vouched],
		);

		expect(presences.of(session)?.driven).toBe(true);
		expect(presences.of(session)?.spoken_at).toBe(new Date(AT).toISOString());
		// An ask of the session's would have reached the node before this one.
		const probe = { session: "a-probe", sha: SUM };
		await askWasStartedAt(join(runtime, "mycelium", "work.sock"), probe);
		expect(
			standIn.heard
				.flat()
				.filter(
					(one) =>
						typeof one === "object" && one !== null && "WasStarted" in one,
				),
			"the node answers once, so the session asked it once",
		).toEqual([{ WasStarted: probe }]);
	});
});
