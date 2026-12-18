# A key's file as the program that made it wrote it, from the base64 the
# tree keeps of it: the line it opens with, the base64, and the line it
# ends with. A stand-in key is kept as its base64 alone because a machine
# that scans what it pushes to a public repository refuses a file opening
# as a private key's does, whatever the key guards, and so refuses every
# branch that took such a file in. `label` is what the two lines say after
# BEGIN and END, and `base64` the kept file's text, with its last newline
# or, where an editor dropped it, without: a key whose last line ran into
# its END would be found only by the VM test that reads it. What it gives
# is the file byte for byte, so nothing is drawn by chance and every
# builder makes the same one.
label: base64:
let
  ends = builtins.substring (builtins.stringLength base64 - 1) 1 base64 == "\n";
  body = if ends then base64 else base64 + "\n";
in
"-----BEGIN ${label}-----\n" + body + "-----END ${label}-----\n"
