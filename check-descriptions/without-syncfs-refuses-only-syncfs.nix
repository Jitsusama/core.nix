''
  a program without-syncfs runs is answered "Function not implemented" by syncfs through a
  seccomp filter of its own while fsync runs, the filter refuses x32's syncfs too and lets every
  other call and another calling convention's through, and it says how it is used and what it
  could not run
''
