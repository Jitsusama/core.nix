''
  merge-net runs each VM test a head of main changed since the last it passed, four at once,
  as bulk where nix-offload there takes it, sends again only what no builder took, never runs
  one again where it passed, reverts the merge it finds broke a test that failed twice and
  holds switching until the revert is on main, runs a held test first at a new head and lifts
  the hold the moment it passes, quarantines one that failed then passed, or whose revert
  won't apply with its breaker as owner, listing it by the subtests that failed, a listed
  test's new ones in an entry of their own under their own owner, reverts
  nothing for one quarantined at the round's head or main's newest, nor for a run failing
  only in subtests main lists, but searches one failing in another, starts nothing while
  the machine is held, says
  which changes run their VM tests before merging, a file a test names passing on what it
  names unless it builds a crate, a Rust file changed only in comments left out, and which
  moved read from a run that passed at a clean head
  rather than evaluated again, and lets a head merge whose same change
  passed before a rebase that moved none of its files and no Rust crate its crates are in, read
  or are read by, and takes a net quiet 20 minutes, running nothing, every thread on a lock,
  as hung, and asks whether a landing is still wanted with the checkout given back
''
