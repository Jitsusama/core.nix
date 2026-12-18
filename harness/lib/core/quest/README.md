# Core's Hypha Workflow

The parts of the hypha workflow that core kept and the harness's
`lib/quest` doesn't: the stage machine, runtime state, the package
configuration's `quest` section, the verb registry, the lifecycle
mutations, the rows the lookups render, and the verbs. They read
and write hyphae through the harness's `lib/quest` and
`lib/internal/quest`, which are the only copies of the hypha
store's types, parsing and I/O.

What a session reads calls a quest a hypha. `said.ts` is the one
table of the mycelium's words for what the workflow keeps under an
older name: the tool's name, its actions, a hypha's kinds, growth and
tag. A record and the code keep the older words until each reader of
them takes the new.

## Folders

- `verbs/`: the hypha tool's alias, reclassify, reorder and
  structural verbs, with the params and results they share.
  `extensions/quest-workflow/verbs` re-exports them beside the
  verbs only pi runs: create, load, show, the queries and the
  session story.
