.pragma library
// Whether what a session wants of Joel only shows him something, said once for the shell: who
// needs him (Sessions.qml's needing), which look a want is and whether opening it answers
// (LookWants.js), and whether his words to its session are an answer or a talk
// (SessionRow.js's asks) all read it here. The agents daemon says the same in Rust
// (modules/agents/src/joels.rs's only_shows), and both are held to one table of cases
// (modules/agents/tests/only-shows.json), so neither can part from the other unseen: said
// apart in each reader, one of them kept the old reading and his words to such a session went
// as an answer to a want nothing served (core.nix#8977's round).

// The one answer a look asking nothing back offers (the harness's look-want.ts SEEN).
const SEEN = "seen";

// Whether a want only shows Joel something: a look, which a session on a machine whose looks
// no launcher reads raises as an approval so it reaches his at all (look-want.ts), offering
// no choice but that it was seen and taking no words of his. It is a thing to read, which For
// You lists among his looks, so it marks no session as needing him (WCJQSG's reading,
// 2026-12-08, of Joel's word that the top level is for what's important).
function only(wants) {
    const choices = wants?.ask?.choices;
    return wants?.kind === "approval" && Array.isArray(choices) && choices.length === 1
        && choices[0]?.value === SEEN && wants.ask.allowOther !== true;
}
