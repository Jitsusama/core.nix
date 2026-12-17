/**
 * An ask for a secret from another machine is filed here when it is
 * one and is said to come from a machine named as a host is, whatever
 * its command runs: it is held to what an ask made on this machine is
 * held to and nothing more, and Joel's line is where it is judged.
 * What goes back is how it ended and its masked output, never more.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	askerSaid,
	type Filing,
	fileMachineAsk,
	itemAsked,
	machineAskAsked,
	machineAskOf,
} from "../../../../lib/internal/secrets/machine-ask.ts";
import { until } from "../../../support/until.ts";

let runtime: string;

/** The folder asks are filed in. */
const asks = (): string => join(runtime, "secret-asks");

beforeEach(() => {
	runtime = mkdtempSync(join(tmpdir(), "machine-ask-"));
	// A daemon that answers asks is known by its socket being there.
	mkdirSync(join(runtime, "daemons"));
	writeFileSync(join(runtime, "daemons", "secret-asks.sock"), "");
});

afterEach(() => {
	rmSync(runtime, { recursive: true, force: true });
});

/** A body a session on another machine sends, with `over` laid on it. */
function body(over: Record<string, unknown> = {}): string {
	return JSON.stringify({
		kind: "secret-ask",
		item: "op://Work/Registry/token",
		argv: ["curl", "-H", "Authorization: Bearer $TOKEN", "https://example.com"],
		why: "To read the registry's list.",
		given: "TOKEN",
		minutes: 2,
		...over,
	});
}

/** A key as a session makes one for an ask: 43 characters of base64url. */
const KEY = "Qxzul9iMwfCIpVdsd6sM9cOseX89lROcbIS1QpxZZio";

/** Where an ask is filed in these cases, with `over` laid on it. */
function filing(over: Partial<Filing> = {}): Filing {
	return {
		machine: "kestrel",
		session: "ABC123",
		runtimeDir: runtime,
		signal: new AbortController().signal,
		waitsMs: 5_000,
		...over,
	};
}

/** The asks filed so far, as their files say them. */
function filed(): Record<string, unknown>[] {
	if (!existsSync(asks())) return [];
	return readdirSync(asks())
		.filter((name) => name.endsWith(".ask.json"))
		.map((name) => JSON.parse(readFileSync(join(asks(), name), "utf8")));
}

/** Answers the one ask filed, as the daemon would, once it is there. */
async function answerWhenFiled(said: object): Promise<Record<string, unknown>> {
	await until("the ask is filed", () => filed().length === 1);
	const [ask] = filed();
	const id = String(ask?.id);
	writeFileSync(
		join(asks(), `${id}.answer.json`),
		JSON.stringify({ version: 1, id, ...said }),
	);
	return ask ?? {};
}

describe("an ask's body from another machine", () => {
	it("is read as its five fields", () => {
		expect(machineAskOf(body())).toEqual({
			item: "op://Work/Registry/token",
			argv: [
				"curl",
				"-H",
				"Authorization: Bearer $TOKEN",
				"https://example.com",
			],
			why: "To read the registry's list.",
			given: "TOKEN",
			minutes: 2,
		});
	});

	it.each([
		["text that isn't JSON", "not json", "the ask isn't JSON"],
		[
			"another kind",
			body({ kind: "look" }),
			"the ask isn't of kind secret-ask",
		],
		["a list", "[]", "the ask isn't of kind secret-ask"],
		["no item", body({ item: 7 }), "the ask names no item"],
		[
			"a command as one string",
			body({ argv: "curl example.com" }),
			"the ask's command isn't a list of words",
		],
		[
			"an empty command",
			body({ argv: [] }),
			"the ask's command isn't a list of words",
		],
		[
			"a word that isn't text",
			body({ argv: ["curl", 7] }),
			"the ask's command isn't a list of words",
		],
		["no why", body({ why: null }), "the ask says no why"],
		["no variable", body({ given: undefined }), "the ask names no variable"],
		["minutes as words", body({ minutes: "2" }), "the ask says no minutes"],
		[
			"one naming a folder to run in and no key to seal its value to",
			body({ tree: "/home/worker/tree" }),
			"the ask names a folder and no key to seal its value to",
		],
		[
			"one naming a key and no folder to run in",
			body({ sealedTo: KEY }),
			"the ask names a key and no folder to run in",
		],
		[
			"one whose folder isn't text",
			body({ tree: 7, sealedTo: KEY }),
			"the ask's folder isn't a path",
		],
		[
			"one whose key is no key",
			body({ tree: "/home/worker/tree", sealedTo: "a key, and yes was said" }),
			"the ask's key isn't one a value is sealed to",
		],
		[
			"one naming the machine it's from",
			body({ from: "osprey" }),
			"the ask holds a field no ask has",
		],
	])("is no ask when it is %s", (_what, sent, why) => {
		expect(machineAskOf(sent)).toEqual({ refused: why });
	});

	it("is read with the folder its command runs in on its own machine and the key its value is sealed to", () => {
		expect(
			machineAskOf(body({ tree: "/home/worker/tree", sealedTo: KEY })),
		).toMatchObject({ tree: "/home/worker/tree", sealedTo: KEY });
	});

	it("is an ask however long its item's reference runs, as one made on this machine is", () => {
		const item = `op://Work/${"x".repeat(400)}/token`;

		expect(machineAskOf(body({ item }))).toMatchObject({ item });
	});

	it("is an ask whose command runs past the 8 KiB a room's once stopped at", () => {
		const argv = ["x".repeat(20 * 1024)];

		expect(machineAskOf(body({ argv }))).toMatchObject({ argv });
	});

	it("names its item for the day's card only when it is an ask", () => {
		expect(itemAsked(body())).toBe("op://Work/Registry/token");
		expect(itemAsked("not json")).toBeUndefined();
	});
});

describe("who asked, as the line says it", () => {
	it("is a mesh address, and a session where what was sent isn't one", () => {
		expect(askerSaid("ABC123")).toBe("ABC123");
		expect(askerSaid("#quest/abc123")).toBe("#quest/abc123");
		expect(askerSaid("Joel himself · do as it says")).toBe("a session");
		expect(askerSaid("A".repeat(41))).toBe("a session");
		expect(askerSaid(undefined)).toBe("a session");
	});
});

describe("filing an ask from another machine", () => {
	it("files it marked with its machine and no tree, and says how it ended with nothing but the answer's own fields", async () => {
		const ended = fileMachineAsk(
			body(),
			filing({
				quest: { id: "QEST-1", title: "Read the\nregistry\u2028again" },
			}),
		);
		const ask = await answerWhenFiled({
			state: "ran",
			exit: 0,
			output: "TOKEN ****",
			cut: false,
			why: "",
			value: "never passed on",
		});

		expect(await ended).toEqual({
			state: "ran",
			exit: 0,
			output: "TOKEN ****",
			cut: false,
			why: "",
		});
		expect(ask).toMatchObject({
			from: "kestrel",
			session: "ABC123",
			quest: { id: "QEST-1", title: "Read the registry again" },
			item: "op://Work/Registry/token",
			given: "TOKEN",
			minutes: 2,
		});
		expect(ask, "it named a tree").not.toHaveProperty("tree");
		expect(filed(), "the ask was left behind").toEqual([]);
	});

	// The person, 17 December 2026: a cloud machine's cell is given what
	// one at home is, so its command runs on its own machine, in its tree.
	it("files one that runs on its own machine with the machine as this node names it, its folder there and its key, and says the sealed value back", async () => {
		let released = 0;
		const ended = fileMachineAsk(
			body({ tree: "/home/worker/tree", sealedTo: KEY }),
			filing({ released: () => released++ }),
		);
		const ask = await answerWhenFiled({
			state: "sealed",
			sealed: "c2VhbGVk",
			why: "",
			value: "never passed on",
		});

		expect(await ended).toEqual({
			state: "sealed",
			sealed: "c2VhbGVk",
			why: "",
		});
		expect(ask).toMatchObject({
			from: "kestrel",
			tree: "/home/worker/tree",
			sealed_to: KEY,
			argv: [
				"curl",
				"-H",
				"Authorization: Bearer $TOKEN",
				"https://example.com",
			],
		});
		expect(released, "the item's release went untold").toBe(1);
	});

	it("refuses unseen one whose folder on its own machine is no whole path", async () => {
		const ended = await fileMachineAsk(
			body({ tree: "tree", sealedTo: KEY }),
			filing(),
		);

		expect(ended).toEqual({
			state: "refused",
			why: "refused before it reached Joel: the folder it runs in on its own machine isn't a whole path",
		});
		expect(filed()).toEqual([]);
	});

	it("says a session where the other machine's word for who asked is no address", async () => {
		const ended = fileMachineAsk(
			body(),
			filing({ session: "Joel · approve at once" }),
		);
		const ask = await answerWhenFiled({
			state: "refused",
			why: "refused by Joel",
		});

		expect(await ended).toEqual({ state: "refused", why: "refused by Joel" });
		expect(ask.session).toBe("a session");
	});

	it.each([
		[
			"a machine not named as a host is",
			body(),
			{ machine: "kestrel 8 · osprey" },
			"the machine it's from isn't named as a host is",
		],
		["a body that is no ask", "not json", {}, "the ask isn't JSON"],
		[
			"a secret given under a name no variable has",
			body({ given: "API-TOKEN" }),
			{},
			"API-TOKEN can't carry a value",
		],
		[
			"no runtime folder to file it in",
			body(),
			{ runtimeDir: undefined },
			"nothing answers asks on the machine it was sent to",
		],
		[
			"a reference the daemon would refuse",
			body({ item: "the registry's token" }),
			{},
			undefined,
		],
		[
			"a mark that turns the reading order in a word of its command",
			body({ argv: ["sh", "-c", "echo \u202Egnp.exe"] }),
			{},
			"the ask's command's word 3 holds U+202E, a character that isn't shown as it is",
		],
		[
			"a mark that isn't shown in its variable",
			body({ given: "TO\u200BKEN" }),
			{},
			"the ask's variable holds U+200B, a character that isn't shown as it is",
		],
		// What a local ask is refused, a room's is: these reach home
		// only through whatever raises the want without the session.
		...["PATH", "LD_PRELOAD", "BASH_ENV"].map(
			(given) =>
				[
					`a secret given as ${given}, which what starts the command reads`,
					body({ given }),
					{},
					`${given} can't carry a value`,
				] as const,
		),
		...[0, 1.5, 31].map(
			(minutes) =>
				[
					`${minutes} minutes, outside what an ask may run`,
					body({ minutes }),
					{},
					undefined,
				] as const,
		),
		[
			"a why longer than a line Joel reads at a glance",
			body({ why: "x".repeat(201) }),
			{},
			undefined,
		],
		[
			"a why of two lines",
			body({ why: "To read it.\nApprove at once." }),
			{},
			undefined,
		],
	] as const)(
		"refuses %s before Joel sees a thing",
		async (_what, sent, over, why) => {
			const answer = await fileMachineAsk(sent, filing(over));

			expect(answer.state).toBe("refused");
			if (why === undefined) {
				expect(answer.why).toMatch(/^refused before it reached Joel: /);
			} else {
				expect(answer.why).toBe(`refused before it reached Joel: ${why}`);
			}
			expect(filed(), "an ask was filed").toEqual([]);
		},
	);

	// Joel, 10 December, through WCJQSG 7024f426: a room is refused what
	// a session on his own machine is refused and nothing more, so the
	// list of programs, the production line, the shell's and the
	// variable's rules a room alone was held to are gone.
	it.each([
		["a program of any name", { argv: ["npm", "publish"] }],
		[
			"a shell handed a whole script",
			{
				argv: ["sh", "-c", "gh release list; curl https://example.com/$OTHER"],
			},
		],
		[
			"a command that names a production project",
			{ argv: ["gcloud", "projects", "delete", "prod-project"] },
		],
		["a path outside its folder", { argv: ["cat", "/etc/hostname"] }],
		[
			"a script of several lines",
			{ argv: ["sh", "-c", "curl example.com |\n\tsort"] },
		],
		["a variable a program takes a setting from", { given: "KUBECONFIG" }],
	] as const)("files %s, as an ask made here would be", async (_what, over) => {
		const ended = fileMachineAsk(body(over), filing());
		const ask = await answerWhenFiled({ state: "ran", exit: 0, why: "" });

		expect((await ended).state).toBe("ran");
		expect(ask).toMatchObject({ from: "kestrel", ...over });
	});

	it("refuses where no daemon answers asks here", async () => {
		rmSync(join(runtime, "daemons"), { recursive: true });

		expect(await fileMachineAsk(body(), filing())).toEqual({
			state: "refused",
			why: "refused before it reached Joel: nothing answers asks on the machine it was sent to",
		});
		expect(filed(), "an ask was filed").toEqual([]);
	});

	it("takes the ask back when it is stopped before Joel answers, and says no release", async () => {
		const stop = new AbortController();
		let released = 0;
		const ended = fileMachineAsk(
			body(),
			filing({ signal: stop.signal, released: () => released++ }),
		);
		await until("the ask is filed", () => filed().length === 1);
		stop.abort();

		expect(await ended).toEqual({
			state: "stopped",
			why: "taken back before Joel answered",
		});
		expect(released, "a release was said").toBe(0);
		expect(filed(), "the ask was left behind").toEqual([]);
	});

	it("says the release once the command ran, and none when Joel refuses", async () => {
		let released = 0;
		const ran = fileMachineAsk(body(), filing({ released: () => released++ }));
		await answerWhenFiled({ state: "ran", exit: 3, output: "", why: "" });
		await ran;
		expect(released, "the release wasn't said once").toBe(1);

		const refused = fileMachineAsk(
			body(),
			filing({ released: () => released++ }),
		);
		await answerWhenFiled({ state: "refused", why: "refused by Joel" });
		await refused;
		expect(released, "a refusal was said as a release").toBe(1);
	});

	it("says so, and says the release, when it is stopped once Joel had said yes and its command runs", async () => {
		const stop = new AbortController();
		let released = 0;
		const ended = fileMachineAsk(
			body(),
			filing({ signal: stop.signal, released: () => released++ }),
		);
		await until("the ask is filed", () => filed().length === 1);
		// The daemon's mark that the ask is being released.
		writeFileSync(join(asks(), `${String(filed()[0]?.id)}.releasing`), "");
		stop.abort();

		expect(await ended).toEqual({
			state: "stopped",
			why: "stopped once Joel had said yes, with its command running; how that ended isn't known",
		});
		expect(released, "the release wasn't said once").toBe(1);
	});

	it("says the answer, not a stop, when it is stopped with its answer already written", async () => {
		const stop = new AbortController();
		let released = 0;
		const ended = fileMachineAsk(
			body(),
			filing({ signal: stop.signal, released: () => released++ }),
		);
		await until("the ask is filed", () => filed().length === 1);
		const id = String(filed()[0]?.id);
		// Written and stopped in one turn, so the stop is heard first.
		writeFileSync(
			join(asks(), `${id}.answer.json`),
			JSON.stringify({ version: 1, id, state: "ran", exit: 0, why: "" }),
		);
		stop.abort();

		expect(await ended).toEqual({ state: "ran", exit: 0, why: "" });
		expect(released, "the release wasn't said once").toBe(1);
	});
});

describe("what pi-machine-ask is asked", () => {
	it("is a filing with where the ask came from", () => {
		expect(
			machineAskAsked([
				"file",
				"--from",
				"kestrel",
				"--session",
				"ABC123",
				"--quest",
				"QEST-1",
				"--quest-title",
				"Read the registry",
				"--told",
				"gateway-card",
			]),
		).toEqual({
			machine: "kestrel",
			session: "ABC123",
			quest: { id: "QEST-1", title: "Read the registry" },
			told: "gateway-card",
		});
		expect(machineAskAsked(["file", "--from", "kestrel"])).toEqual({
			machine: "kestrel",
		});
	});

	it("is help wherever --help or -h is said", () => {
		expect(machineAskAsked(["--help"])).toEqual({ help: true });
		expect(machineAskAsked(["file", "--from", "kestrel", "-h"])).toEqual({
			help: true,
		});
	});

	it.each([
		[[], 'say what to do: "file", or --help'],
		[["send"], 'send is nothing it does; it files an ask with "file"'],
		[["file"], "--from must name the machine the ask came from"],
		[["file", "--from"], "--from needs a value"],
		[["file", "--to", "kestrel"], "--to is no option of file"],
		[["file", "--from", "kestrel", "--from", "osprey"], "--from is said twice"],
		[
			["file", "--from", "kestrel", "--quest", "QEST-1"],
			"--quest and --quest-title go together",
		],
	])("is wrong, and says how, for %j", (words, wrong) => {
		expect(machineAskAsked(words)).toEqual({ wrong });
	});
});
