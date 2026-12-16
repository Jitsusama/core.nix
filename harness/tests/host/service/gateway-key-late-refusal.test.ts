/**
 * A command told late is kept through a refusal that comes late, of a
 * key an earlier command printed. The case starts a program, so the
 * file runs alone (vitest.config.ts, PROCESS_TESTS), and stands apart
 * from gateway-key-command.test.ts, which is as long as a file may be.
 */
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import {
	gatewayKey,
	type ToldCommand,
} from "../../../host/service/gateway-key.ts";

let dir: string;
beforeEach(async () => {
	dir = await mkdtemp(join(tmpdir(), "gateway-key-late-refusal-"));
});
afterEach(async () => {
	await rm(dir, { recursive: true, force: true });
});

// A request still out on a key an earlier command printed is refused
// after the config told a command that printed another. The gateway
// never saw the key held, so the command kept since stays, and
// nothing is said let go for it.
it("keeps a command told late through a refusal of a key an earlier command printed", async () => {
	const program = join(dir, "print-key.mjs");
	await writeFile(program, 'console.log("the-key");\n');
	const wrong = join(dir, "print-other.mjs");
	await writeFile(wrong, 'console.log("not-the-key");\n');
	// The config tells the wrong command first, then the right one.
	const told: ToldCommand[] = [wrong, program].map((file) => ({
		command: [process.execPath, file],
	}));
	const unknown: ToldCommand = { command: [join(dir, "osprey")] };
	let asked = 0;
	let letGo = 0;
	const key = gatewayKey({
		env: {},
		stampFile: join(dir, "expires_at"),
		toldNow: () => told[asked++] ?? unknown,
		refusedLate: () => letGo++,
	});
	const older = await key.current();
	expect(older).toBe("not-the-key");
	key.refused(older);
	expect(await key.current()).toBe("the-key");
	expect(letGo).toBe(1);

	key.refused(older);
	expect(letGo, "the key refused is not the one the kept command printed").toBe(
		1,
	);
	expect(await key.current()).toBe("the-key");
	expect(asked, "the config is not asked again").toBe(2);

	key.refused("the-key");
	expect(letGo, "a refusal of the key held lets its command go").toBe(2);
});
