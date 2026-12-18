/**
 * What a host says it came back on, and how the attended host reads its
 * realm's background host by it: over an install of versions in a
 * folder of the case's own, a runtime folder, and a real socket that
 * answers `list` as a background host would.
 */
import { existsSync } from "node:fs";
import {
	mkdir,
	mkdtemp,
	readdir,
	realpath,
	rename,
	rm,
	symlink,
	writeFile,
} from "node:fs/promises";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { hostSocketPath } from "../../../host/service/address.ts";
import {
	cameBackIn,
	cameBackPath,
	NOT_BACK,
	SAYS_IT,
	sayCameBack,
	waitsOnBackground,
} from "../../../host/service/came-back.ts";
import type { HostIdentity } from "../../../host/service/dispatch.ts";
import { socketName } from "../../../lib/internal/socket-name.ts";

const HARNESS = fileURLToPath(new URL("../../..", import.meta.url));

let dir: string;
let install: string;
let runtime: string;
let server: Server | undefined;

/** A background host of the work realm, as its `list` names it. */
function background(pid: number): HostIdentity {
	return { key: "work-background", owner: { pid, startedAt: pid * 1000 } };
}

beforeEach(async () => {
	dir = await realpath(await mkdtemp(join(tmpdir(), "h1-came-back-")));
	install = join(dir, "install");
	runtime = join(dir, "run");
	await mkdir(join(runtime, "pi-host"), { recursive: true });
	// One and two differ in what a host loads; same loads what two does.
	// Former is two from before hosts said what they came back on.
	for (const [version, body, says] of [
		["one", "export const a = 1;\n", true],
		["two", "export const a = 2;\n", true],
		["same", "export const a = 2;\n", true],
		["former", "export const a = 3;\n", false],
	] as const) {
		const root = join(install, "versions", version);
		await mkdir(join(root, "scripts"), { recursive: true });
		await mkdir(join(root, dirname(SAYS_IT)), { recursive: true });
		await writeFile(
			join(root, "scripts", "pi-host.ts"),
			'import "../host/a.ts";\n',
		);
		await writeFile(join(root, "host", "a.ts"), body);
		if (says) await writeFile(join(root, SAYS_IT), "export {};\n");
	}
	await symlink(version("one"), join(install, "current"));
});

afterEach(async () => {
	await stopListening();
	await rm(dir, { recursive: true, force: true });
});

function version(name: string): string {
	return join(install, "versions", name);
}

async function moveTo(name: string): Promise<void> {
	const next = join(install, "next");
	await symlink(version(name), next);
	await rename(next, join(install, "current"));
}

const socket = () => hostSocketPath("work", "background", runtime);
const file = () => cameBackPath("work-background", runtime);

/** A host at the background's socket answering each request with what `answer` makes. */
async function listening(
	answer: (id: string) => unknown = (id) => ({
		v: 1,
		id,
		ok: true,
		result: { sessions: [], host: background(41) },
	}),
): Promise<void> {
	server = createServer((client) => {
		client.setEncoding("utf8");
		client.on("data", (line: string) => {
			const said = answer(JSON.parse(line).id);
			if (said !== undefined) client.write(`${JSON.stringify(said)}\n`);
		});
	});
	const bound = server;
	await new Promise<void>((done) => bound.listen(socketName(socket()), done));
}

async function stopListening(): Promise<void> {
	const bound = server;
	server = undefined;
	if (bound) await new Promise((closed) => bound.close(closed));
}

/** The attended host of the work realm, running version one, asking. */
function attended(answerMs?: number): () => Promise<string | undefined> {
	return waitsOnBackground({
		realm: "work",
		root: version("one"),
		runtimeDir: runtime,
		...(answerMs === undefined ? {} : { answerMs }),
	});
}

describe("what a host came back on", () => {
	it("is said beside the host's socket and read back whole", () => {
		const said = { host: background(41), root: version("two") };
		sayCameBack(file(), said);
		expect(file()).toBe(join(runtime, "pi-host", "work-background.came-back"));
		expect(cameBackIn(file())).toEqual(said);
	});

	it("replaces the last host's word through a rename, leaving nothing beside it", async () => {
		sayCameBack(file(), { host: background(41), root: version("one") });
		sayCameBack(file(), { host: background(42), root: version("two") });
		expect(cameBackIn(file())).toEqual({
			host: background(42),
			root: version("two"),
		});
		expect(await readdir(join(runtime, "pi-host"))).toEqual([
			"work-background.came-back",
		]);
	});

	it("reads as nothing said where there is no file, half of one or another shape", async () => {
		expect(cameBackIn(file()), "no file").toBeUndefined();
		await writeFile(file(), '{"host":');
		expect(cameBackIn(file()), "half a file").toBeUndefined();
		await writeFile(file(), JSON.stringify({ host: background(41) }));
		expect(cameBackIn(file()), "no version").toBeUndefined();
		await writeFile(
			file(),
			JSON.stringify({ host: background(41), root: "versions/two" }),
		);
		expect(cameBackIn(file()), "a version by no whole path").toBeUndefined();
	});

	it("passes over what a later version adds to it", async () => {
		const said = { host: background(41), root: version("two") };
		await writeFile(file(), JSON.stringify({ ...said, since: "later" }));
		expect(cameBackIn(file())).toEqual(said);
	});

	it("names this module, which a version that says it holds", () => {
		expect(
			existsSync(join(HARNESS, SAYS_IT)),
			`${SAYS_IT} is a file of this version`,
		).toBe(true);
		expect(join(HARNESS, SAYS_IT)).toBe(
			fileURLToPath(
				new URL("../../../host/service/came-back.ts", import.meta.url),
			),
		);
	});
});

describe("the attended host's wait for its realm's background host", () => {
	// 18 December (1ONUK7's finding): a swap moved `current` once and both
	// of a realm's hosts restarted onto it in the same minutes.
	it("holds while the background host still runs the code the install left", async () => {
		sayCameBack(file(), { host: background(41), root: version("one") });
		await listening();
		await moveTo("two");
		expect(await attended()()).toBe(
			`${NOT_BACK}: pid 41 answers at ${socket()} and says it came back on one, whose host code is not that of two, which the install names`,
		);
	});

	it("holds while the background host is down, saying where it asked and what was last said", async () => {
		sayCameBack(file(), { host: background(41), root: version("one") });
		await moveTo("two");
		expect(await attended()()).toBe(
			`${NOT_BACK}: nothing listens at ${socket()}, pid 41 last said it came back on one, and the install names two`,
		);
	});

	it("holds while a new process answers that has not said it came back, as one still starting", async () => {
		sayCameBack(file(), { host: background(40), root: version("one") });
		await listening();
		await moveTo("two");
		expect(await attended()()).toBe(
			`${NOT_BACK}: pid 41 answers at ${socket()} and has not said it came back, pid 40 last said it came back on one, and the install names two`,
		);
	});

	it("holds on a background host that fell after it came back, though its word names the new code", async () => {
		// The word is the fallen process's; what systemd started in its
		// place answers as another, and may fall the same way.
		sayCameBack(file(), { host: background(40), root: version("two") });
		await listening();
		await moveTo("two");
		expect(await attended()()).toContain("pid 41 answers at");
		await stopListening();
		expect(await attended()()).toContain("nothing listens at");
	});

	it("holds on a background host from before hosts said what they came back on, until it restarts", async () => {
		await listening();
		await moveTo("two");
		const ask = attended();
		expect(await ask()).toBe(
			`${NOT_BACK}: pid 41 answers at ${socket()} and has not said it came back, no host has said in ${file()} what it came back on, and the install names two`,
		);

		sayCameBack(file(), { host: background(41), root: version("two") });
		expect(await ask()).toBeUndefined();
	});

	it("holds where the background host gives no answer to go by", async () => {
		sayCameBack(file(), { host: background(41), root: version("two") });
		await moveTo("two");
		await listening((id) => ({
			v: 1,
			id,
			ok: false,
			error: { code: "busy", message: "not now" },
		}));
		expect(await attended()()).toBe(
			`${NOT_BACK}: asked at ${socket()} who listens, it gave no answer to go by (not now), pid 41 last said it came back on two, and the install names two`,
		);
		await stopListening();

		await listening(() => undefined);
		expect(await attended(50)()).toContain(
			"it gave no answer to go by (Host control request timed out; outcome unknown)",
		);
	});

	it("waits no longer once the background host came back on the install's version", async () => {
		sayCameBack(file(), { host: background(41), root: version("two") });
		await listening();
		await moveTo("two");
		expect(await attended()()).toBeUndefined();
	});

	it("waits no longer once the background host runs the install's host code under another version's name", async () => {
		// The background host restarted onto two, and the install then moved
		// to a version that changes nothing a host loads, so it stays put.
		sayCameBack(file(), { host: background(41), root: version("two") });
		await listening();
		await moveTo("same");
		expect(await attended()()).toBeUndefined();
	});

	it("waits on nothing in a realm with no background host", async () => {
		await moveTo("two");
		expect(await attended()()).toBeUndefined();
	});

	it("waits on nothing for a version from before hosts said what they came back on", async () => {
		// A swap turned back past this module: the background host on that
		// version would never say it, so waiting would keep this host here.
		sayCameBack(file(), { host: background(40), root: version("two") });
		await listening();
		await moveTo("former");
		expect(await attended()()).toBeUndefined();
	});

	it("waits on nothing for a host run from a tree, which no install moves", async () => {
		const tree = join(dir, "tree");
		await mkdir(tree);
		sayCameBack(file(), { host: background(41), root: version("one") });
		await moveTo("two");
		const ask = waitsOnBackground({
			realm: "work",
			root: tree,
			runtimeDir: runtime,
		});
		expect(await ask()).toBeUndefined();
	});

	it("can't tell where the install's current can't be read", async () => {
		sayCameBack(file(), { host: background(41), root: version("one") });
		await rm(join(install, "current"));
		await expect(attended()()).rejects.toThrow(/current/);
	});
});
