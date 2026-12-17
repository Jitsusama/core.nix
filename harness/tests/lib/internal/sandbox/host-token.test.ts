/**
 * A change host's token for the fence comes from the program the
 * machine tells at most once a quarter hour, is asked for afresh when
 * it has under two hours left, and is never handed on spent, malformed
 * or missing. It is asked for the change host the machine's config
 * names, and of nobody where it names none; and which program, with
 * which words, into which variables, is the config's to say.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	ASK_EVERY_MS,
	askEnvironment,
	askedOf,
	askWords,
	expiresAt,
	FRESH_BELOW_MS,
	hostTokens,
	hostVariables,
	programOf,
	type TokenAsk,
} from "../../../../lib/internal/sandbox/host-token.ts";
import { HOST_TOKEN_BEFORE } from "../../../../lib/internal/sandbox/host-token-told-before.ts";
import type { Look } from "../../../../lib/internal/sandbox/system-program.ts";
import type { HostTokenTold } from "../../../../lib/internal/workplace/change-host-token.ts";

const HOUR = 60 * 60_000;

/** The change host every source here is told, unless a case says. */
const HOST = "changes.tideline.example";

/** The two variables every source here is told, unless a case says. */
const NAMES = { token: "TIDE_TOKEN", host: "TIDE_HOST" };

/** How every source here is told its token is asked, unless a case says. */
const TOLD: HostTokenTold = {
	command: ["skiff", "token"],
	fresh: "--anew",
	variables: NAMES,
};

/**
 * The token a source told {@link HOST} and {@link TOLD} hands on, each
 * time it is asked: what most cases judge, the host and the names it
 * goes beside judged by their own.
 */
function tokensFrom(
	ask: TokenAsk,
	now: () => number,
	unowned: () => "namespace" | "unread" | undefined = () => undefined,
): () => string | undefined {
	const source = hostTokens(ask, now, unowned, () => ({
		host: HOST,
		told: TOLD,
	}));
	return () => source()?.token;
}

/** A JWT whose claims are `claims`, its signature made up. */
function jwt(claims: unknown): string {
	const part = (value: unknown) =>
		Buffer.from(JSON.stringify(value)).toString("base64url");
	return `${part({ alg: "RS256" })}.${part(claims)}.c2lnbmF0dXJl`;
}

/** A token expiring `at` milliseconds after the epoch. */
function expiring(at: number): string {
	return jwt({ exp: at / 1000, sub: "the person" });
}

/** A program answering `answers` in turn, saying whether each ask was fresh. */
function program(...answers: Array<string | Error>) {
	const asked: boolean[] = [];
	const hosts: string[] = [];
	const tolds: HostTokenTold[] = [];
	const ask: TokenAsk = (told, fresh, host) => {
		const answer = answers[Math.min(asked.length, answers.length - 1)];
		asked.push(fresh);
		hosts.push(host);
		tolds.push(told);
		if (answer instanceof Error) throw answer;
		return answer ?? "";
	};
	return { ask, asked, hosts, tolds };
}

describe("a change host's tokens from the program a machine tells", () => {
	it("are its cached answer, asked for once a quarter hour", () => {
		const token = expiring(24 * HOUR);
		const { ask, asked } = program(`${token}\n`);
		let now = 0;
		const tokens = tokensFrom(ask, () => now);
		expect(tokens()).toBe(token);
		now = ASK_EVERY_MS - 1;
		expect(tokens()).toBe(token);
		expect(asked).toEqual([false]);
		now = ASK_EVERY_MS;
		tokens();
		expect(asked).toEqual([false, false]);
	});

	it("are asked for afresh when its cached one has under two hours left", () => {
		const nearlySpent = expiring(FRESH_BELOW_MS - 1);
		const fresh = expiring(24 * HOUR);
		const { ask, asked } = program(nearlySpent, fresh);
		expect(tokensFrom(ask, () => 0)()).toBe(fresh);
		expect(asked).toEqual([false, true]);
	});

	it("are asked again before the quarter hour once the one held runs low", () => {
		const { ask, asked } = program(
			expiring(FRESH_BELOW_MS + 60_000),
			expiring(24 * HOUR),
		);
		let now = 0;
		const tokens = tokensFrom(ask, () => now);
		tokens();
		now = 2 * 60_000;
		tokens();
		expect(asked.length).toBe(2);
	});

	it("still hand on a short-lived one when no fresh one comes, but never a spent one", () => {
		const short = expiring(HOUR);
		expect(tokensFrom(program(short, new Error("no")).ask, () => 0)()).toBe(
			short,
		);
		const spent = expiring(HOUR);
		expect(tokensFrom(program(spent, spent).ask, () => HOUR)()).toBeUndefined();
	});

	it("keep a short-lived one until the quarter hour when no fresh one comes, not asking on every command", () => {
		const short = expiring(HOUR);
		const { ask, asked } = program(short, new Error("no"));
		let now = 0;
		const tokens = tokensFrom(ask, () => now);
		expect(tokens()).toBe(short);
		now = ASK_EVERY_MS - 1;
		expect(tokens()).toBe(short);
		expect(asked).toEqual([false, true]);
		now = ASK_EVERY_MS;
		tokens();
		expect(asked).toEqual([false, true, false, true]);
	});

	it("ask again once a short-lived one runs out, even before the quarter hour", () => {
		const soon = expiring(60_000);
		const { ask, asked } = program(soon, new Error("no"));
		let now = 0;
		const tokens = tokensFrom(ask, () => now);
		expect(tokens()).toBe(soon);
		now = 60_000;
		expect(tokens()).toBeUndefined();
		expect(asked).toEqual([false, true, false, true]);
	});

	it("are none where the program gives none, and it isn't asked again at once", () => {
		const { ask, asked } = program(new Error("spawnSync skiff ENOENT"));
		const tokens = tokensFrom(ask, () => 0);
		expect(tokens()).toBeUndefined();
		expect(tokens()).toBeUndefined();
		expect(asked).toEqual([false, true]);
	});

	it("aren't asked for where no owner can be trusted, for either cause, nor once it's gone", () => {
		for (const why of ["namespace", "unread"] as const) {
			const { ask, asked } = program(expiring(24 * HOUR));
			let now = 0;
			let unowned: typeof why | undefined = why;
			const tokens = tokensFrom(
				ask,
				() => now,
				() => unowned,
			);
			expect(tokens(), `the token handed on, ${why}`).toBeUndefined();
			now = ASK_EVERY_MS;
			expect(tokens(), `a quarter hour on, ${why}`).toBeUndefined();
			expect(asked, `the program asked, ${why}`).toEqual([]);
			// Trusted again, it is asked at the next quarter hour, not before.
			unowned = undefined;
			now = 2 * ASK_EVERY_MS - 1;
			expect(tokens(), `before the quarter hour, ${why}`).toBeUndefined();
			now = 2 * ASK_EVERY_MS;
			expect(tokens(), `once trusted, ${why}`).toBeDefined();
			expect(asked, `the program asked once trusted, ${why}`).toEqual([false]);
		}
	});

	it("are none when the program answers with something other than a token", () => {
		for (const answer of [
			"",
			"not a token",
			"a.b",
			`${expiring(24 * HOUR)} extra`,
			"$(rm -rf ~).e30.x",
			jwt({ sub: "no expiry" }),
			jwt({ exp: "tomorrow" }),
			"bm90IGpzb24.bm90IGpzb24.bm90IGpzb24",
			jwt({ exp: 24 * 3600, pad: "x".repeat(9000) }),
		]) {
			expect(
				tokensFrom(program(answer).ask, () => 0)(),
				answer,
			).toBeUndefined();
		}
	});

	// The package holds no host's name: the machine's config tells it.
	it("are asked for the change host the machine is told, and handed on beside it under the names it tells", () => {
		const token = expiring(24 * HOUR);
		const { ask, hosts, tolds } = program(token);
		const source = hostTokens(
			ask,
			() => 0,
			() => undefined,
			() => ({ host: "changes.shoal.example", told: TOLD }),
		);
		expect(source()).toEqual({
			token,
			host: "changes.shoal.example",
			names: NAMES,
		});
		expect(hosts).toEqual(["changes.shoal.example"]);
		expect(tolds).toEqual([TOLD]);
	});

	it("aren't asked for on a machine told no change host, until it is told one", () => {
		const { ask, asked } = program(expiring(24 * HOUR));
		let now = 0;
		let told: string | undefined;
		const source = hostTokens(
			ask,
			() => now,
			() => undefined,
			() => (told === undefined ? undefined : { host: told, told: TOLD }),
		);
		expect(source(), "told no host").toBeUndefined();
		expect(asked, "the program asked, told no host").toEqual([]);
		told = HOST;
		now = ASK_EVERY_MS - 1;
		expect(source(), "before the quarter hour").toBeUndefined();
		now = ASK_EVERY_MS;
		expect(source()?.host, "once told").toBe(HOST);
		expect(asked, "the program asked once told").toEqual([false]);
	});

	it("are never handed on beside a host they weren't made for", () => {
		const first = expiring(24 * HOUR);
		const second = expiring(25 * HOUR);
		const { ask, hosts } = program(first, second);
		let now = 0;
		let told = "changes.tideline.example";
		const source = hostTokens(
			ask,
			() => now,
			() => undefined,
			() => ({ host: told, told: TOLD }),
		);
		source();
		told = "changes.shoal.example";
		now = ASK_EVERY_MS - 1;
		expect(source(), "within the quarter hour").toEqual({
			token: first,
			host: "changes.tideline.example",
			names: NAMES,
		});
		now = ASK_EVERY_MS;
		expect(source(), "at the quarter hour").toEqual({
			token: second,
			host: "changes.shoal.example",
			names: NAMES,
		});
		expect(hosts).toEqual([
			"changes.tideline.example",
			"changes.shoal.example",
		]);
	});

	// A config that can't be read says nothing of which program to run,
	// so none is run: a slip hands a fenced command less.
	it("aren't asked for where how to ask can't be read, until it can", () => {
		const { ask, asked } = program(expiring(24 * HOUR));
		let now = 0;
		let told: HostTokenTold | undefined;
		const source = hostTokens(
			ask,
			() => now,
			() => undefined,
			() => (told === undefined ? undefined : { host: HOST, told }),
		);
		expect(source(), "how to ask unread").toBeUndefined();
		expect(asked, "the program asked, unread").toEqual([]);
		told = TOLD;
		now = ASK_EVERY_MS;
		expect(source()?.names, "once it can be read").toEqual(NAMES);
		expect(asked, "the program asked once read").toEqual([false]);
	});

	it("are never handed on under names they weren't asked with", () => {
		const first = expiring(24 * HOUR);
		const second = expiring(25 * HOUR);
		const { ask } = program(first, second);
		let now = 0;
		let told = TOLD;
		const source = hostTokens(
			ask,
			() => now,
			() => undefined,
			() => ({ host: HOST, told }),
		);
		source();
		const other = { token: "EBB_TOKEN", host: "EBB_HOST" };
		told = { ...TOLD, variables: other };
		now = ASK_EVERY_MS - 1;
		expect(source()?.names, "within the quarter hour").toEqual(NAMES);
		now = ASK_EVERY_MS;
		expect(source(), "at the quarter hour").toEqual({
			token: second,
			host: HOST,
			names: other,
		});
	});

	// With no word for a fresh one, a second ask would only be given the
	// cache's token again.
	it("are asked for once, never afresh, where the machine names no word for a fresh one", () => {
		const short = expiring(HOUR);
		const { ask, asked } = program(short, expiring(24 * HOUR));
		const source = hostTokens(
			ask,
			() => 0,
			() => undefined,
			() => ({
				host: HOST,
				told: { command: ["skiff"], variables: NAMES },
			}),
		);
		expect(source()?.token).toBe(short);
		expect(asked).toEqual([false]);
	});
});

describe("the words a machine's program is run with", () => {
	it("are the command's own, then the host, then the word for a fresh one where one is asked for", () => {
		expect(askWords(TOLD, false, HOST)).toEqual(["token", HOST]);
		expect(askWords(TOLD, true, HOST)).toEqual(["token", HOST, "--anew"]);
		const bare = { command: ["skiff"], variables: NAMES };
		expect(askWords(bare, true, HOST)).toEqual([HOST]);
	});
});

// The program's name comes from a config, so the one folder it is
// looked for in is the whole of what keeps it to a program the
// machine's owner installed.
describe("the program a machine tells", () => {
	/** A disk of root's own folders holding `programs`, each runnable. */
	const holding = (programs: readonly string[]): Look => {
		const folders = programs.flatMap((program) => {
			const parts = program.split("/").slice(1, -1);
			return parts.map((_, at) => `/${parts.slice(0, at + 1).join("/")}`);
		});
		const there = new Set(["/", ...folders, ...programs]);
		return {
			lstat(path) {
				if (!there.has(path)) throw new Error(`ENOENT ${path}`);
				return { uid: 0, mode: 0o755, isSymbolicLink: () => false };
			},
			readlink: () => "",
			runnable: (path) => programs.includes(path),
		};
	};

	it("is the one in /usr/local/bin", () => {
		expect(programOf(TOLD, holding(["/usr/local/bin/skiff"]))).toBe(
			"/usr/local/bin/skiff",
		);
	});

	it("is none where only another folder holds one of its name", () => {
		const elsewhere = holding([
			"/run/current-system/sw/bin/skiff",
			"/usr/bin/skiff",
			"/home/p/bin/skiff",
		]);
		expect(programOf(TOLD, elsewhere)).toBeUndefined();
	});
});

describe("what a machine asks a token for, and how", () => {
	let home: string;

	/** Lays the home's own config with `workplace` as its section. */
	const laid = (workplace: unknown) => {
		const file = join(home, ".config/pi/agentic-harness.pi/config.json");
		mkdirSync(dirname(file), { recursive: true });
		writeFileSync(file, JSON.stringify({ sections: { workplace } }));
	};

	beforeEach(() => {
		home = mkdtempSync(join(tmpdir(), "host-token-"));
	});

	afterEach(() => {
		rmSync(home, { recursive: true, force: true });
	});

	it("is its host, asked as its own config tells", () => {
		laid({ changeHost: HOST, changeHostToken: TOLD });
		expect(askedOf(home)).toEqual({ host: HOST, told: TOLD });
	});

	// A machine made before the key keeps the config it was made with.
	it("is its host, asked as every machine's was before a config could say, where the config says nothing of how", () => {
		laid({ changeHost: HOST });
		expect(askedOf(home)).toEqual({ host: HOST, told: HOST_TOKEN_BEFORE });
	});

	it("is nothing where the config names no host, whatever it says of how", () => {
		laid({ changeHostToken: TOLD });
		expect(askedOf(home), "how alone").toBeUndefined();
		rmSync(join(home, ".config"), { recursive: true });
		expect(askedOf(home), "no config at all").toBeUndefined();
	});

	it("is nothing where the config tried to say how and can't be read", () => {
		for (const told of [
			{ ...TOLD, command: ["/planted/skiff"] },
			{ ...TOLD, variables: { token: "PATH", host: "TIDE_HOST" } },
			"skiff token",
		]) {
			laid({ changeHost: HOST, changeHostToken: told });
			expect(askedOf(home), JSON.stringify(told)).toBeUndefined();
		}
	});
});

describe("what the program runs with", () => {
	it("is who it runs as and where its broker listens, with a PATH of the system's folders alone", () => {
		const env = askEnvironment(
			{
				HOME: "/home/p",
				USER: "p",
				LOGNAME: "p",
				XDG_RUNTIME_DIR: "/run/user/1000",
				PATH: "/home/p/src/repo/.direnv/bin:/usr/bin",
				TIDE_TOKEN: "the person's",
				LD_PRELOAD: "/tmp/planted.so",
			},
			["/etc/profiles/per-user/p/bin", "/run/current-system/sw/bin"],
		);
		expect(env).toEqual({
			HOME: "/home/p",
			USER: "p",
			LOGNAME: "p",
			XDG_RUNTIME_DIR: "/run/user/1000",
			PATH: "/etc/profiles/per-user/p/bin:/run/current-system/sw/bin",
		});
	});
});

describe("a token's expiry", () => {
	it("is its exp claim, in milliseconds", () => {
		expect(expiresAt(jwt({ exp: 1795440000 }))).toBe(1795440000_000);
	});
});

describe("what a fenced command is handed for its change host", () => {
	it("is the token and the host it was made for, under the names they were asked with, or nothing", () => {
		expect(hostVariables({ token: "t.o.k", host: HOST, names: NAMES })).toEqual(
			{
				TIDE_TOKEN: "t.o.k",
				TIDE_HOST: HOST,
			},
		);
		expect(hostVariables(undefined)).toEqual({});
	});
});
