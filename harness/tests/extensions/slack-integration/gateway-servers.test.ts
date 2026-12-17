/**
 * The guard over a gateway's Slack writes names no server: a gateway
 * set up under any name is held as the first was, by how its tools'
 * names are made. A helper's ends in `run_tool` or `run_read_tool`,
 * and pi's own MCP tool's begins `mcp__`, a server's name and `__`.
 */

import { describe, expect, it } from "vitest";
import { gatewaySlackWrite } from "../../../extensions/slack-integration/gateway-writes.ts";

describe("a gateway's Slack writes, whatever its server is named", () => {
	it.each(["relay_server", "tern", "holm_two"])(
		"holds a server named %s by its helper and by pi's MCP road alike",
		(server) => {
			const write = { tool_name: "slack_post_message" };
			expect(gatewaySlackWrite(`${server}_run_tool`, write), "helper").toBe(
				"slack_post_message",
			);
			expect(
				gatewaySlackWrite(`${server}_run_read_tool`, write),
				"its helper for reads",
			).toBe("slack_post_message");
			expect(
				gatewaySlackWrite(`mcp__${server}__slack_post_message`, {}),
				"its tool on pi's MCP road",
			).toBe("slack_post_message");
			expect(
				gatewaySlackWrite(`mcp__${server}__run_tool`, {
					name: `mcp__${server}__slack_post_message`,
				}),
				"its helper on pi's MCP road",
			).toBe("slack_post_message");
			expect(
				gatewaySlackWrite(`mcp__${server}__slack_read_channel`, {}),
				"a read",
			).toBeUndefined();
		},
	);

	it("reads a tool whose name only ends as a helper's does by what it names", () => {
		expect(
			gatewaySlackWrite("dry_run_tool", { name: "slack_post_message" }),
			"it names a Slack write",
		).toBe("slack_post_message");
		expect(
			gatewaySlackWrite("dry_run_tool", { name: "observe_query" }),
			"it names no Slack tool",
		).toBeUndefined();
		expect(
			gatewaySlackWrite("rerun_tool", { name: "slack_post_message" }),
			"no stroke before the helper's words",
		).toBeUndefined();
	});

	it.each(["slack_workflow_run_tool", "slack_canvas_run_read_tool"])(
		"holds a Slack tool named %s as the write it is, not as a helper",
		(tool) => {
			expect(gatewaySlackWrite(tool, {}), "a direct tool").toBe(tool);
			expect(
				gatewaySlackWrite(`mcp__relay_server__${tool}`, { text: "hi" }),
				"on pi's MCP road",
			).toBe(tool);
			expect(
				gatewaySlackWrite("relay_server_run_tool", { tool_name: tool }),
				"under a helper",
			).toBe(tool);
		},
	);

	it("takes `mcp__` for a prefix only where a server's name follows", () => {
		expect(
			gatewaySlackWrite("mcp____slack_post_message", {}),
			"no server named",
		).toBeUndefined();
		expect(
			gatewaySlackWrite("mcp__relay_server_slack_post_message", {}),
			"nothing parts a server from a tool",
		).toBeUndefined();
	});
});
