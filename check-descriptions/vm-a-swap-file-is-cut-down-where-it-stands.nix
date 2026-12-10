''
  on a Btrfs disk, a swap file bigger than asked for is cut down where it stands, the same file,
  and the kernel swaps to it at its new size, also where the new end lands inside an extent,
  while the disk has back what was cut off, less at most that extent; one whose header was
  written for less and whose end was left is swapped to and cut by the next run; one as btrfs
  makes it at the size asked is read as that size and left alone; one in use stays; one asked to be
  smaller than the memory stays and the run fails; and a smaller one grows by one made beside
  it and is swapped to; the program runs with no programs but those its package brings; and a
  machine started with a file bigger than it asks for, by the unit a machine starts, swaps to
  it cut down, the unit staying active so what a switch starts doesn't run it again
''
