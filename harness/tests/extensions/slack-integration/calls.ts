/**
 * Each way a gateway tool is called, as pi's tool_call sees it: the
 * roads every case of the gateway's Slack guard walks, so a name read
 * one way on one road is caught on another.
 */
export const calls = (tool: string) =>
	[
		["the gateway's helper", "relay_server_run_tool", { tool_name: tool }],
		["its helper for reads", "relay_server_run_read_tool", { tool_name: tool }],
		["the helper, the tool as `name`", "relay_server_run_tool", { name: tool }],
		["a direct tool", tool, {}],
		[
			"a helper the helper runs",
			"relay_server_run_tool",
			{ tool_name: "relay_server_run_read_tool", arguments: { name: tool } },
		],
		["pi's own MCP tool", `mcp__relay_server__${tool}`, {}],
		[
			"pi's own MCP tool for the helper",
			"mcp__relay_server__relay_server_run_tool",
			{ tool_name: tool },
		],
	] as const;
