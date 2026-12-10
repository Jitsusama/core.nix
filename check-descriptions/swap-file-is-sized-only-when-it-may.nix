''
  a swap file is made the size asked for as the machine starts: a smaller one grown by one made
  beside it and put in its place, where the disk has room for both, a bigger one cut down where
  it stands, its header first, one as long as asked whose header says another size given its
  header again, and one in use, holding a hibernation by the kernel's mark or the firmware's
  variable, or already that size by both left untouched, the header read where the kernel
  reads it, at the end of a page of that kernel's size, whatever mark a hibernation read back
  left before it; a size that ends inside a page is the pages under it; what a start cut short
  left beside the file is cleared by any run and the disk synced before its room is read; a
  size under the memory's cuts nothing and ends 78, in use or not, and one that can't be made,
  has no room, in use or not, is a link, has a header's page that can't be read, or whose list
  of what's swapped to can't be read ends 1, saying what was left: the old file, one that
  swaps at the new size with its end uncut, or none where there was none
''
