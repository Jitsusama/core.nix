/** The realm a host serves and where its socket lies, whatever folder that is. */
import { describe, expect, it } from "vitest";
import { hostRealm, hostSocketPath } from "../../../host/service/address.ts";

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

	it("selects safe realm-kind addresses, in a runtime folder of any length", () => {
		expect(hostSocketPath("work", "attended", "/run/user/1000")).toBe(
			"/run/user/1000/pi-host/work-attended.sock",
		);
		expect(() =>
			hostSocketPath("../work", "attended", "/run/user/1000"),
		).toThrow("realm");
		expect(() => hostSocketPath("work", "background", "relative")).toThrow(
			"absolute",
		);
		// Past what a Unix address holds, which the socket's short name is
		// for (lib/internal/socket-name.ts): its path is never refused.
		const long = `/${"x".repeat(104)}`;
		expect(hostSocketPath("work", "background", long)).toBe(
			`${long}/pi-host/work-background.sock`,
		);
	});
});
