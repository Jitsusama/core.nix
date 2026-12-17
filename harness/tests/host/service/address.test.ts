/** The realm a host serves and where its socket lies, whatever folder that is. */
import { chmod, mkdir, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { hostRealm, hostSocketPath } from "../../../host/service/address.ts";
import {
	MAX_SOCKET_PATH_BYTES,
	SOCKET_NAMES_ENV,
} from "../../../lib/internal/socket-name.ts";
import { SOCKET_ROOT } from "../../setup/temp-root.ts";

/** A runtime folder whose host's socket passes what a Unix address holds. */
const LONG = `/${"x".repeat(MAX_SOCKET_PATH_BYTES)}`;

afterEach(() => {
	vi.unstubAllEnvs();
});

describe("a host's address", () => {
	it("names the session's realm, else the machine's home, and never guesses", () => {
		expect(hostRealm({ MYCELIUM_REALM: " work ", PI_HOME_REALM: "home" })).toBe(
			"work",
		);
		expect(hostRealm({ MYCELIUM_REALM: "", PI_HOME_REALM: "home" })).toBe(
			"home",
		);
		expect(() => hostRealm({})).toThrow("MYCELIUM_REALM");
		expect(() => hostRealm({ MYCELIUM_REALM: "Work/../x" })).toThrow("realm");
	});

	it("selects safe realm-kind addresses", () => {
		expect(hostSocketPath("work", "attended", "/run/user/1000")).toBe(
			"/run/user/1000/pi-host/work-attended.sock",
		);
		expect(() =>
			hostSocketPath("../work", "attended", "/run/user/1000"),
		).toThrow("realm");
		expect(() => hostSocketPath("work", "background", "relative")).toThrow(
			"absolute",
		);
	});

	it("refuses a socket past what a Unix address holds where no shorter name can be made for it", () => {
		// The one short folder this process then has is as long as the socket's.
		vi.stubEnv(SOCKET_NAMES_ENV, undefined);
		vi.stubEnv("AGENTS_RUNTIME_DIR", LONG);

		expect(() => hostSocketPath("work", "background", LONG)).toThrow(
			/^Host socket path exceeds the portable Unix socket limit: its path is \d+ bytes, and no name of 103 or fewer could be made for it: \S+ would name it in \d+ bytes$/,
		);
	});

	it.skipIf(process.env[SOCKET_ROOT] === undefined)(
		"takes one where a shorter name can be made, and a folder others write gives none",
		async () => {
			const names = await mkdtemp(
				join(process.env[SOCKET_ROOT] ?? tmpdir(), "an-"),
			);
			vi.stubEnv("AGENTS_RUNTIME_DIR", LONG);
			try {
				vi.stubEnv(SOCKET_NAMES_ENV, join(names, "own"));
				expect(hostSocketPath("work", "background", LONG)).toBe(
					`${LONG}/pi-host/work-background.sock`,
				);

				const shared = join(names, "shared");
				await mkdir(shared);
				await chmod(shared, 0o777);
				vi.stubEnv(SOCKET_NAMES_ENV, shared);
				expect(() => hostSocketPath("work", "background", LONG)).toThrow(
					`${shared} may be written by other accounts`,
				);
			} finally {
				await rm(names, { recursive: true, force: true });
			}
		},
	);
});
