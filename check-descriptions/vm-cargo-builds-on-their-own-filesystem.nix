''
  on a Btrfs disk, cargo's image is made without copy-on-write at the size asked, root's alone,
  attached with direct IO and mounted ext4 with a folder each account alone reads; what's built
  in it is kept across a detach and attach, a reload leaves a build working in it, and an image
  past repairing is made again; one made with every byte reserved is copied afresh when
  attached, so the disk stores only what it holds, once and not again, and is left the file it
  was while mounted, while its filesystem uses over a quarter of its size, and for a week after
  a copy that failed; asked to let go, a mounted one is copied where it stands and mounted
  again with what it held, but left mounted under a build, by day when asked as the nightly
  unit asks, and once it holds only what it uses; a verb waits while another works, a folder a
  let-go left unmounted is attached again at any hour, and an image still open under another
  mount is mounted as it was through the loop device it has; the nightly unit starts as written
''
