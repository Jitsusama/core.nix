''
  on a Btrfs disk, cargo's image is made without copy-on-write at the size asked, attached with
  direct IO and mounted ext4 with a folder each account alone reads; what's built in it is kept
  across a detach and attach, a reload leaves a build working in it, and an image past
  repairing is made again; one made with every byte reserved is copied afresh when attached, so
  the disk stores only what it holds, once and not again, and is left the file it was while
  mounted, while its filesystem uses over a quarter of its size, and for a week after a copy
  that failed
''
