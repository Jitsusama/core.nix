# Tools

The programs the dev shell gives whoever is changing core.nix, and
rules-here, which bash runs from the checkout it reads so it holds that
checkout's rules, each in a folder of its own with its tests beside it.
None is part of a machine but merge-net, whose daemon `modules/merge-net`
runs for an account that changes core, and none is a test: the checks that
prove each are in its folder's `checks.nix`. [AGENTS.md][agents] says when
to use each.

| Folder            | Holds                                                         |
| ----------------- | ------------------------------------------------------------- |
| `changed-checks/` | the checks a change touched, found by comparing derivations   |
| `merge-net/`      | the net under main: each merge's VM tests, run after it lands |
| `red-here/`       | each changed line undone, to find the tests that can't fail   |
| `rules-here/`     | every rule that's a script over the tree, run in a minute     |
| `run-subtests/`   | a VM test's named subtests, run on its driver in seconds      |
| `share-built/`    | what this store built of a main or a pack, handed on, bounded; a follower that hands on as each main's record lands, and the reader of its rows |
| `shell-preview/`  | the shell from the working copy, in a nested niri window      |
| `shots-changed/`  | which of a VM test's pictures changed, and how, between runs  |

A program goes here only if it serves the work of changing this
repository. Something a machine runs is a module, and a script a
check runs lives beside the check.

[agents]: ../AGENTS.md
