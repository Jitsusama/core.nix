#compdef NAME
# zsh's completion for NAME, which `NAME completion zsh` writes, or
# NAME's build where it is its own leaf and has no such word. It holds
# no word of NAME's own: on Tab it gives NAME the line's words up to the
# one being typed, and offers each line NAME answers, a word, a tab and
# what it means, in help's order. No word is run as code: each goes to
# zsh's own completing function, which quotes it as it's put on the line.

_NAME() {
  local -a typed offered
  local line word meaning
  integer meant=0
  # Each word as it would reach NAME, its quoting taken off. The last is
  # the one being typed, empty where the cursor stands after a space.
  typed=("${(@Q)words[2,CURRENT]}")
  for line in "${(@f)$(NAME __complete -- "${typed[@]}" 2>/dev/null)}"; do
    word=${line%%$'\t'*}
    [[ -n $word ]] || continue
    meaning=
    [[ $line == *$'\t'* ]] && meaning=${line#*$'\t'}
    [[ -n $meaning ]] && meant=1
    # A colon parts a word from its meaning for _describe, and a
    # backslash before one keeps it in the word, so each within the word
    # is escaped, the backslash first.
    word=${word//\\/\\\\}
    offered+=("${word//:/\\:}:$meaning")
  done
  (( ${#offered} )) || return 1
  # _describe lists a word it's given bare after every one given with a
  # meaning, so one that has none among others that do keeps its colon,
  # and its place. Where none has one, as an option's values, each goes
  # bare, so none is listed beside an empty meaning.
  (( meant )) || offered=("${offered[@]%:}")
  _describe -V -t words word offered
}

_NAME "$@"
