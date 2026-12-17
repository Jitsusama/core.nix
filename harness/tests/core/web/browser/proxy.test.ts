import { describe, expect, it } from "vitest";
import { proxyArguments } from "../../../../lib/core/web/browser/launch.ts";

/**
 * A Chrome started where the network is one proxy alone, as for a read
 * the person's own machine makes for another's, is told the proxy
 * outright; any other is started as before.
 */
describe("the proxy a Chrome is started with", () => {
	it("is the one its process names for it", () => {
		expect(
			proxyArguments({ PI_WEB_PROXY_SERVER: "http://127.0.0.1:3128" }),
		).toEqual(["--proxy-server=http://127.0.0.1:3128"]);
	});

	it("is none where its process names none, whatever else names a proxy", () => {
		expect(proxyArguments({ HTTPS_PROXY: "http://127.0.0.1:3128" })).toEqual(
			[],
		);
		expect(proxyArguments({ PI_WEB_PROXY_SERVER: " " })).toEqual([]);
	});
});
