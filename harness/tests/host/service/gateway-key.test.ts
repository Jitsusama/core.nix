import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { gatewayKey } from "../../../host/service/gateway-key.ts";

const NOON = Date.parse("2026-11-09T12:00:00-05:00");

describe("gatewayKey", () => {
	let dir: string;
	let stampFile: string;
	let issued: string[];
	const resolve = () => {
		const key = `key-${issued.length + 1}`;
		issued.push(key);
		return Promise.resolve(key);
	};

	beforeEach(async () => {
		dir = await mkdtemp(join(tmpdir(), "gateway-key-"));
		stampFile = join(dir, "expires_at");
		issued = [];
	});
	afterEach(async () => {
		await rm(dir, { recursive: true, force: true });
	});

	const stamp = (iso: string) => writeFile(stampFile, `${iso}\n`);
	const renewing = (now = () => NOON) =>
		gatewayKey({ env: {}, resolve, stampFile, now });

	describe("inherited from the host's environment", () => {
		it("takes the launcher's order and never renews", async () => {
			const key = gatewayKey({
				env: {
					PI_PROXY_API_KEY: " legacy ",
					PI_PROXY_AUTH_HEADER: "Bearer bearer",
					LAUNCHER_KEY: "canonical",
				},
				keyVariables: ["LAUNCHER_KEY"],
				resolve,
				stampFile,
			});
			key.refused();
			expect(await key.current()).toBe("legacy");
			expect(key.inherited, "an inherited key is marked fixed").toBe(true);
			expect(issued).toEqual([]);
		});

		it("takes a usable bearer above a variable it was told", async () => {
			const key = gatewayKey({
				env: {
					PI_PROXY_AUTH_HEADER: "Bearer bearer",
					LAUNCHER_KEY: "canonical",
				},
				keyVariables: ["LAUNCHER_KEY"],
				resolve,
				stampFile,
			});
			expect(
				await key.current(),
				"a told variable was read ahead of the header's bearer",
			).toBe("bearer");
		});

		it("skips blank and bang values as the launcher does", async () => {
			const key = gatewayKey({
				env: {
					PI_PROXY_API_KEY: "  ",
					PI_PROXY_AUTH_HEADER: "Bearer !op://vault/key",
					LAUNCHER_KEY: "canonical",
				},
				keyVariables: ["LAUNCHER_KEY"],
				resolve,
				stampFile,
			});
			expect(await key.current()).toBe("canonical");
		});

		it("takes the first usable of the variables it was told, in their order", async () => {
			const key = gatewayKey({
				env: { LAUNCHER_KEY: " ", OTHER_KEY: "other", LAST_KEY: "last" },
				keyVariables: ["LAUNCHER_KEY", "OTHER_KEY", "LAST_KEY"],
				resolve,
				stampFile,
			});
			expect(await key.current()).toBe("other");
		});

		it("reads no variable it wasn't told of", async () => {
			await stamp("2026-11-10T07:00:00-05:00");
			const key = gatewayKey({
				env: { LAUNCHER_KEY: "canonical" },
				resolve,
				stampFile,
				now: () => NOON,
			});
			expect(await key.current()).toBe("key-1");
			expect(
				key.inherited,
				"a variable it wasn't told of is not inherited",
			).toBe(false);
		});

		it("resolves the personal key when nothing usable is inherited", async () => {
			await stamp("2026-11-10T07:00:00-05:00");
			const key = gatewayKey({
				env: { LAUNCHER_KEY: "!unset" },
				keyVariables: ["LAUNCHER_KEY"],
				resolve,
				stampFile,
				now: () => NOON,
			});
			expect(await key.current()).toBe("key-1");
			expect(key.inherited, "a resolved key is marked renewing").toBe(false);
		});
	});

	describe("renewed from the dev cache", () => {
		it("keeps one key while its stamp holds and is far off", async () => {
			await stamp("2026-11-10T07:00:00-05:00");
			const key = renewing();
			expect(await key.current()).toBe("key-1");
			expect(await key.current()).toBe("key-1");
			expect(issued).toEqual(["key-1"]);
		});

		it("resolves again once the daemon rewrites the stamp", async () => {
			await stamp("2026-11-10T07:00:00-05:00");
			const key = renewing();
			await key.current();
			await stamp("2026-11-11T07:00:00-05:00");
			expect(await key.current()).toBe("key-2");
		});

		it("resolves again inside the renewal lead", async () => {
			await stamp("2026-11-09T12:09:00-05:00");
			const key = renewing();
			expect(await key.current()).toBe("key-1");
			expect(await key.current()).toBe("key-2");
		});

		it("resolves again once after the gateway refuses the key", async () => {
			await stamp("2026-11-10T07:00:00-05:00");
			const key = renewing();
			await key.current();
			key.refused();
			expect(await key.current()).toBe("key-2");
			expect(await key.current()).toBe("key-2");
		});

		// A request still out on the key before is refused late: the
		// gateway turned away a key the host no longer holds, which
		// says nothing of the one resolved since.
		it("passes over a refusal of a key it no longer holds", async () => {
			await stamp("2026-11-10T07:00:00-05:00");
			const key = renewing();
			const older = await key.current();
			key.refused(older);
			expect(await key.current()).toBe("key-2");

			key.refused(older);
			expect(
				await key.current(),
				"the key held was resolved again for a refusal of the one before it",
			).toBe("key-2");
			expect(issued).toEqual(["key-1", "key-2"]);

			key.refused("key-2");
			expect(
				await key.current(),
				"a refusal of the key held resolves again, named or not",
			).toBe("key-3");
		});

		// A refusal that lands while a resolve runs is of the key held
		// before it: the key that run brings is held for no later
		// request, though its far-off stamp would hold it.
		it("resolves again after a refusal that came while a resolve ran", async () => {
			await stamp("2026-11-10T07:00:00-05:00");
			let begun = () => {};
			const running = new Promise<void>((done) => {
				begun = done;
			});
			let open = () => {};
			const gate = new Promise<void>((done) => {
				open = done;
			});
			const key = gatewayKey({
				env: {},
				stampFile,
				now: () => NOON,
				resolve: async () => {
					const mine = await resolve();
					if (mine !== "key-2") return mine;
					begun();
					await gate;
					return mine;
				},
			});
			await key.current();
			key.refused();
			const under = key.current();
			await running;

			key.refused();
			open();

			expect(await under, "the run under way ends as it would").toBe("key-2");
			expect(
				await key.current(),
				"the refusal that came meanwhile is not lost with that run's end",
			).toBe("key-3");
			expect(await key.current()).toBe("key-3");
		});

		it("trusts no key when nothing dates it", async () => {
			const key = renewing();
			expect(await key.current()).toBe("key-1");
			expect(await key.current()).toBe("key-2");
		});

		it("shares one resolve between requests made at once", async () => {
			await stamp("2026-11-10T07:00:00-05:00");
			const key = renewing();
			const keys = await Promise.all([key.current(), key.current()]);
			expect(keys).toEqual(["key-1", "key-1"]);
			expect(issued).toEqual(["key-1"]);
		});

		it("fails the request on a failed resolve and tries again next time", async () => {
			await stamp("2026-11-10T07:00:00-05:00");
			let fail = true;
			const key = gatewayKey({
				env: {},
				stampFile,
				now: () => NOON,
				resolve: () =>
					fail
						? Promise.reject(new Error("Gateway key could not be resolved"))
						: resolve(),
			});
			await expect(key.current()).rejects.toThrow(
				"Gateway key could not be resolved",
			);
			fail = false;
			expect(await key.current()).toBe("key-1");
		});
	});

	// The host holds no name of the launcher's command: its machine's
	// config tells it, and a host told none says which setting would.
	// A command that runs is held in gateway-key-command.test.ts, which
	// starts a program and so runs alone.
	describe("resolved by the launcher's command", () => {
		it("fails each request of a host told no command, saying which setting names one", async () => {
			const key = gatewayKey({ env: {}, stampFile, now: () => NOON });
			await expect(key.current()).rejects.toThrow(
				"Gateway key could not be resolved: the host's environment holds no key and this machine's package config names no tokenCommand in its workplace section; once tokenCommand there names the launcher's command that prints the key, as the list of its words, restart the host",
			);
		});

		// The words after the reason say when to restart, not what to
		// write, so they read true after a config that couldn't be read
		// as after one that names none.
		it("says why no command was read, where the config tried to name one", async () => {
			for (const untold of [
				"the workplace section of the config isn't in the shape read",
				"this machine's package config couldn't be read",
			]) {
				const key = gatewayKey({ env: {}, untold, stampFile, now: () => NOON });
				await expect(key.current()).rejects.toThrow(
					`Gateway key could not be resolved: the host's environment holds no key and ${untold}; once tokenCommand there names the launcher's command`,
				);
			}
		});

		// The likeliest slip once any machine writes the command: a
		// program the host's PATH doesn't hold.
		it("names the setting and the program, never its words, where the program isn't found", async () => {
			const key = gatewayKey({
				env: {},
				tokenCommand: [join(dir, "never-there"), "--as=osprey@shoal"],
				stampFile,
				now: () => NOON,
			});
			const failed = await key.current().then(
				() => "resolved",
				(error: Error) => error.message,
			);
			expect(failed).toBe(
				`Gateway key could not be resolved: the launcher's command (${join(dir, "never-there")}), which tokenCommand in the workplace section of this machine's package config names, wasn't found by the host; mend the program's name there or the host's PATH, and restart the host`,
			);
		});

		it("runs no command where the host's environment holds a key", async () => {
			const key = gatewayKey({
				env: { PI_PROXY_API_KEY: "the host's own" },
				tokenCommand: [join(dir, "never-there")],
				stampFile,
			});
			expect(await key.current()).toBe("the host's own");
		});
	});
});
