''
  gcp-image never prints or uses a URL signed for more than one PUT of the build's md5, never
  sends a tarball unlike its build, needs each of the three refusals around the one PUT, makes no
  image from an object other than the build's, nor of a commit off main's first-parent line, keeps
  none whose object moved, never replaces or deletes one already made, logs the landed commit
  under the field it was built with, and asks nothing when built without its prefix or that field
''
