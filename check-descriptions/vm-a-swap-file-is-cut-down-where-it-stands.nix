''
  on a Btrfs disk, a swap file bigger than asked for is cut down where it stands, the same file,
  and the kernel swaps to it at its new size while the disk has back what was cut off, less at
  most an extent the new end lands in; one whose header was written for less and whose end was
  left is swapped to and cut by the next run; one in use stays; one asked to be smaller than the
  memory stays and the run fails; and a smaller one grows and is swapped to
''
