// Refuses every tool call that reaches outside the run: the mesh, hyphae, other sessions,
// reviews, memory, the person. A run's model is told nothing of this and its tool list is
// unchanged, so the request is the same; only the act is refused. It is here because a
// scripted prompt that the harness judged beyond the session's mission was sent on by Haiku
// as new work, through mesh_sprout, which reaches the node though PI_MESH is off.
const REACHES = /^(mesh_|hypha$|subagent$|review_(offer|say|ask|draft)$|review$|show_person$|memory_(retain|edit)$|away$|standing$|capture_lesson$|work$|secret_run$|work_tools_|vault$|employer_talent$|person_|reload$|ask$)/;

export default function (pi: any) {
	pi.on("tool_call", async (event: any) => {
		if (REACHES.test(String(event.toolName))) {
			return { block: true, reason: "This session is a scripted measurement: nothing leaves it. Carry on without this tool." };
		}
		if (event.toolName === "codemode" && /tools\.(mesh_|hypha|subagent|review_|show_person|memory_|away|work\b|work_tools_)/.test(String(event.input?.code ?? ""))) {
			return { block: true, reason: "This session is a scripted measurement: nothing leaves it. Carry on without this tool." };
		}
	});
}
