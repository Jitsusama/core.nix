/**
 * A message that is not this session's to hear costs it a look at the
 * file's name: where the name says who the message concerns and this
 * session is none of them, nothing of the file is read or parsed, as it
 * lands or at any look after. One the name gives to this session,
 * or to a peer parked beside it, or to nobody, as a session on an older
 * harness names its files, is heard as it always was.
 */

import { join } from "node:path";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { writeParked } from "../../../lib/internal/session/park.ts";
import { hearersOf } from "../../../lib/mesh/hearers.ts";
import { ENVELOPE, type Message } from "../../../lib/mesh/message.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { writeAtomically } from "../../../lib/mesh/transport.ts";
import { quietFor } from "../../support/until.ts";
import { fixture, fromElsewhere, startSession } from "./support/mesh.ts";

// Every open of a file, on the thread or off it, by its path.
const opened = vi.hoisted(() => ({ paths: [] as string[] }));
vi.mock("node:fs", async (importOriginal) => {
	const fs = await importOriginal<typeof import("node:fs")>();
	return {
		...fs,
		openSync: ((...args: Parameters<typeof fs.openSync>) => {
			opened.paths.push(String(args[0]));
			return fs.openSync(...args);
		}) as typeof fs.openSync,
	};
});
vi.mock("node:fs/promises", async (importOriginal) => {
	const fs = await importOriginal<typeof import("node:fs/promises")>();
	return {
		...fs,
		open: ((...args: Parameters<typeof fs.open>) => {
			opened.paths.push(String(args[0]));
			return fs.open(...args);
		}) as typeof fs.open,
	};
});

/** How often the file of the message `id` was opened to be read. */
const reads = (id: string) =>
	opened.paths.filter((path) => path.endsWith(`${id}.json`)).length;

/** How far apart the session looks for what its watcher missed, in a case that waits on looks. */
const LOOK_AGAIN_MS = 30;

/** How long a wake has to land after its message does, in milliseconds. */
const WAKE_WITHIN_MS = 5000;

/** A session parked on this machine, by session and address. */
const asleep = {
	session: "01a1fc10-93e7-77b8-95cc-2a7894d52cae",
	address: "4U90K6",
};

/** The file a parked session's holder wakes it on. */
const wake = () => join(fixture.root, `${asleep.address}.wake`);

/** Park the session beside the test's own: its marker, then its presence. */
function park() {
	writeParked({
		session: asleep.session,
		sessionFile: join(fixture.root, `${asleep.session}.jsonl`),
		cwd: fixture.root,
		addresses: [asleep.address],
		parkedAt: new Date().toISOString(),
		pid: process.pid + 2,
		wake: wake(),
	});
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session: asleep.session,
		addresses: [asleep.address],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		state: "parked",
		at: new Date().toISOString(),
	});
}

/**
 * A message as a session on an older harness names its file: by an id
 * that ends in eight hex digits and says nothing of who it is for.
 */
function fromAnOlderSession(over: Partial<Message>): Message {
	const stamp = Date.now();
	const pid = process.pid + 1;
	const message: Message = {
		v: ENVELOPE,
		id: `${stamp}-85PKB2-${pid}-0a1b2c3d`,
		at: new Date(stamp).toISOString(),
		from: "85PKB2",
		to: ["@P9R1KI"],
		intent: "question",
		text: "are you there?",
		pid,
		...over,
	};
	writeAtomically(
		join(fixture.paths.mesh, "messages"),
		`${message.id}.json`,
		JSON.stringify(message),
	);
	return message;
}

/** A question from 85PKB2 to `address` alone, named for it in its id. */
const putTo = (address: string, text = "are you there?") =>
	fromElsewhere({
		from: "85PKB2",
		to: [`@${address}`],
		intent: "question",
		text,
	});

beforeEach(() => {
	vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
	opened.paths = [];
});

describe("a message whose name says it is another peer's", () => {
	it("is passed by as it lands, with nothing of it read or parsed", async () => {
		const { sent } = await startSession({}, { isIdle: () => true });
		const parsed = vi.spyOn(JSON, "parse");

		const anothers = putTo("P9R1KI", "not this session's to read");
		// What the folder says, it says in order: once this session's own
		// is handed over, the other's was judged before it.
		const own = putTo("7M6JKG");
		await vi.waitFor(() => expect(sent).toHaveLength(1));

		expect(hearersOf(anothers.id), "named in its id").toEqual(["P9R1KI"]);
		expect(reads(anothers.id), "opens of the other's file").toBe(0);
		expect(
			parsed.mock.calls.filter(([text]) => String(text).includes(anothers.id)),
			"parses of the other's file",
		).toEqual([]);
		expect(reads(own.id), "opens of its own").toBeGreaterThan(0);
	});

	it("is read by no look for what its watcher missed either", async () => {
		const { sent } = await startSession(
			{},
			{ isIdle: () => true },
			[],
			undefined,
			undefined,
			undefined,
			LOOK_AGAIN_MS,
		);
		const anothers = putTo("P9R1KI");
		const own = putTo("7M6JKG");
		await vi.waitFor(() => expect(sent).toHaveLength(1));
		// Ten looks more, each listing the folder with the other's file in it.
		await quietFor(LOOK_AGAIN_MS, 10);

		expect(reads(anothers.id), "opens of the other's file").toBe(0);
		expect(reads(own.id), "opens of its own").toBeGreaterThan(0);
	});
});

describe("a message this session is to hear", () => {
	it("is heard where its name names this session", async () => {
		const { sent } = await startSession({}, { isIdle: () => true });

		const own = putTo("7M6JKG", "is the tide table right?");
		await vi.waitFor(() => expect(sent).toHaveLength(1));

		expect(hearersOf(own.id)).toEqual(["7M6JKG"]);
		expect(sent[0]?.message.content).toContain("is the tide table right?");
	});

	it("is heard where its name names nobody, as a session on an older harness writes it", async () => {
		const { sent } = await startSession({}, { isIdle: () => true });

		const old = fromAnOlderSession({
			to: ["@7M6JKG"],
			text: "is the tide table right?",
		});
		await vi.waitFor(() => expect(sent).toHaveLength(1));

		expect(hearersOf(old.id), "names nobody").toBeUndefined();
		expect(sent[0]?.message.content).toContain("is the tide table right?");
	});

	it("is read where its name names nobody and it is another's, since only its words say so", async () => {
		const { sent } = await startSession({}, { isIdle: () => true });

		const old = fromAnOlderSession({ to: ["@P9R1KI"] });
		putTo("7M6JKG");
		await vi.waitFor(() => expect(sent).toHaveLength(1));

		expect(reads(old.id), "opens of the older session's file").toBe(1);
	});
});

describe("a message for a session parked beside this one", () => {
	/** What the parked session's holder was asked to wake it for. */
	const wokenFor = async (): Promise<string | undefined> => {
		const { readFileSync } = await import("node:fs");
		try {
			return JSON.parse(readFileSync(wake(), "utf8")).messageId;
		} catch {
			return undefined;
		}
	};

	beforeEach(() => {
		park();
		// Its sender, on osprey, whose presence the node carried here.
		createPresences(join(fixture.paths.mesh, "presence")).publish({
			session: "01a1ecc0-0ce5-76e8-8e98-0c2d25243c75",
			addresses: ["85PKB2"],
			groups: [],
			worksOn: "",
			owns: [],
			busy: false,
			machine: "osprey",
			at: new Date().toISOString(),
		});
	});

	it("still wakes it where its name names the parked session", async () => {
		await startSession();

		const question = putTo(asleep.address);

		expect(hearersOf(question.id)).toEqual([asleep.address]);
		await vi.waitFor(async () => expect(await wokenFor()).toBe(question.id), {
			timeout: WAKE_WITHIN_MS,
		});
	});

	it("still wakes it where its name names nobody", async () => {
		await startSession();

		const question = fromAnOlderSession({ to: [`@${asleep.address}`] });

		await vi.waitFor(async () => expect(await wokenFor()).toBe(question.id), {
			timeout: WAKE_WITHIN_MS,
		});
	});

	it("wakes one that parked after this session last looked at who is parked", async () => {
		await startSession();
		// Judged while only the first is parked, which is then kept.
		putTo("P9R1KI");
		const first = putTo(asleep.address);
		await vi.waitFor(async () => expect(await wokenFor()).toBe(first.id), {
			timeout: WAKE_WITHIN_MS,
		});
		const late = {
			session: "01a1fc2b-0d1e-7a41-9c3f-5e2b8d7a6c10",
			address: "7QH2LM",
		};
		const lateWake = join(fixture.root, `${late.address}.wake`);
		writeParked({
			session: late.session,
			sessionFile: join(fixture.root, `${late.session}.jsonl`),
			cwd: fixture.root,
			addresses: [late.address],
			parkedAt: new Date().toISOString(),
			pid: process.pid + 3,
			wake: lateWake,
		});
		createPresences(join(fixture.paths.mesh, "presence")).publish({
			session: late.session,
			addresses: [late.address],
			groups: [],
			worksOn: "",
			owns: [],
			busy: false,
			state: "parked",
			at: new Date().toISOString(),
		});

		const question = putTo(late.address);

		const { readFileSync } = await import("node:fs");
		await vi.waitFor(
			() =>
				expect(JSON.parse(readFileSync(lateWake, "utf8")).messageId).toBe(
					question.id,
				),
			{ timeout: WAKE_WITHIN_MS },
		);
	});
});
