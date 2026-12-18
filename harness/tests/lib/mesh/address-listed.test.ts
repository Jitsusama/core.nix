/**
 * A peer's older addresses come from a hypha's record of its sessions,
 * never from words in its README that happen to hold a session's id.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { keepSeatSessions } from "../../../lib/internal/quest/sessions/seat-sessions.ts";
import {
	addressesOf,
	olderAddresses,
	olderAddressesOff,
} from "../../../lib/mesh/address.ts";

let root: string;
const session = "01a15f3a-2255-7463-9909-afa624b025fe";
const another = "01a28a8e-d498-73c9-b6d9-0dc74e01fc64";

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-address-listed-"));
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

const records = () => ({
	sessions: join(root, "sessions"),
	quests: join(root, "quests"),
});

/** A hypha whose README lists `listed` in its front matter and says `prose` under it. */
function hypha(id: string, listed: readonly string[], prose = ""): string {
	const dir = join(root, "quests", id);
	mkdirSync(dir, { recursive: true });
	const sessions =
		listed.length === 0
			? "sessions: []"
			: `sessions:\n${listed.map((one) => `  - id: ${one}`).join("\n")}`;
	writeFileSync(
		join(dir, "README.md"),
		`---\nid: ${id}\n${sessions}\n---\n# ${id}\n\n${prose}\n`,
		"utf8",
	);
	return dir;
}

/** Both readings of the session's older addresses, which must agree. */
async function older(): Promise<string[]> {
	const onThread = olderAddresses(session, records());
	expect(await olderAddressesOff(session, records()), "off the thread").toEqual(
		onThread,
	);
	return onThread;
}

describe("a hypha whose README names a session only in its words", () => {
	// 18 December: a hypha's summary, the words its cell was asked with,
	// named a parked session by its id. Its own session ended, and the
	// parked one woke answering to that hypha's address, and was handed a
	// question and two notes put to it alone.
	it("gives that session no address, whoever signs with it or nobody", async () => {
		hypha(
			"QEST-20261218-ZQ7K2M",
			[another],
			`Parked by adding its session id on a line: \`${session}\`.`,
		);

		expect(await older()).toEqual([]);
		expect(addressesOf(session, records())).toEqual(["24B025FE"]);
	});

	it("gives it none where the list is empty, or the README opens with no list", async () => {
		hypha("QEST-20261218-ZQ7K2M", [], `Wake ${session} and time it.`);
		const bare = join(root, "quests", "QEST-20261218-BARE00");
		mkdirSync(bare, { recursive: true });
		writeFileSync(join(bare, "README.md"), `- ${session}\n`, "utf8");

		expect(await older()).toEqual([]);
	});

	it("gives it none where front matter that can't be read holds its id", async () => {
		const dir = join(root, "quests", "QEST-20261218-TORN00");
		mkdirSync(dir, { recursive: true });
		writeFileSync(
			join(dir, "README.md"),
			`---\nsessions:\n  - id: ${session}\n  cut: [short\n---\n`,
			"utf8",
		);

		expect(await older()).toEqual([]);
	});
});

describe("a hypha whose record lists a session", () => {
	it("gives it the hypha's address, listed by its id alone or with more beside it", async () => {
		hypha("QEST-20261021-AF7P9P", [another, session]);
		const plain = join(root, "quests", "QEST-20261021-PLAIN0");
		mkdirSync(plain, { recursive: true });
		writeFileSync(
			join(plain, "README.md"),
			`---\nsessions:\n  - ${session}\n---\n`,
			"utf8",
		);

		expect((await older()).sort()).toEqual(["AF7P9P", "PLAIN0"]);
	});
});

describe("a room's own file of a hypha's sessions", () => {
	beforeEach(() => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "/run/mycelium/worker.sock");
	});

	it("gives a session the address where it holds it among its sessions", async () => {
		keepSeatSessions(hypha("QEST-20261021-AF7P9P", []), {
			sessions: [{ id: session }],
			gone: [],
		});

		expect(await older()).toEqual(["AF7P9P"]);
	});

	it("gives none to a session it says it took out, though the README lists it", async () => {
		keepSeatSessions(hypha("QEST-20261021-AF7P9P", [session]), {
			sessions: [{ id: another }],
			gone: [session],
		});

		expect(await older()).toEqual([]);
	});

	it("gives none for an id it holds anywhere but among its sessions", async () => {
		keepSeatSessions(hypha("QEST-20261021-AF7P9P", []), {
			sessions: [{ id: another, name: `for ${session}` }],
			gone: [session],
		});

		expect(await older()).toEqual([]);
	});

	it("leaves a session the README lists where the file says nothing of it", async () => {
		keepSeatSessions(hypha("QEST-20261021-AF7P9P", [session]), {
			sessions: [{ id: another }],
			gone: [],
		});

		expect(await older()).toEqual(["AF7P9P"]);
	});
});
