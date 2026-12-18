# call-transcripts, screen-text, noise-cancelled and meaning, built
# from this directory's crate with its tests run as it builds, linked to
# OpenVINO's C API and GenAI's, and PipeWire's. It takes what counts as
# a call from modules/calls' crate, its shape from the terminal kit
# (../terminal-kit), how its receptor is said from receptor-say and
# OpenVINO's calls from dictation's own crate (service), so the
# source holds them all, from modules, and the
# build runs in this one. OpenVINO and its tokenizers are
# nixpkgs', from the cache, and GenAI is patched here (openvino-genai.nix
# says why); the services name the same tokenizers, from passthru.
#
# Dictation itself is service/package.nix, built from that crate alone, so
# a change here moves these four programs and never dictation's service.
# The other way it still holds: a change under service moves this package
# too, and a switch restarts these four's services with dictation's.
{
  callPackage,
  lib,
  oniguruma,
  openvino,
  openvino-tokenizers,
  pipewire,
  pkg-config,
  rustPlatform,
}:
let
  openvino-genai = callPackage ./openvino-genai.nix { };
  parakeet = callPackage ./parakeet.nix { };
  service = callPackage ./service/package.nix { };
  src = import ../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [
      ./service/Cargo.toml
      ../calls/Cargo.toml
      ../daemon-serve/Cargo.toml
      ../receptor-say/Cargo.toml
      ../terminal-kit/Cargo.toml
    ];
  };
in
rustPlatform.buildRustPackage {
  pname = "dictation";
  version = "0.1.0";
  inherit src;
  sourceRoot = "${src.name}/dictation";
  cargoLock.lockFile = ./Cargo.lock;
  # PipeWire's bindings are generated from its headers as they build.
  nativeBuildInputs = [
    pkg-config
    rustPlatform.bindgenHook
  ];
  # onig_sys links nixpkgs's Oniguruma, since nixpkgs's cargo hook refuses
  # a crate's vendored copy of a C library.
  buildInputs = [
    oniguruma
    openvino
    openvino-genai
    pipewire
  ];
  # What compiles the models names the folder they're kept in
  # (service/src/cache.rs), so a change to one program in this crate keeps
  # the others' compiled models, the summarizer's among them, rather than
  # paying their NPU compile again. It's read from dictation's package,
  # which says it for that file, and only its words are taken, so nothing
  # of that package is built for this one.
  env.DICTATION_COMPILED_WITH = service.compiledWith;
  # The tests split Parakeet's own vocabulary into words, since one written
  # by hand once spaced words otherwise and hid that no take was split.
  # It's named on the package, not in its check phase, so `nix develop` on
  # the package reads it too.
  env.PARAKEET_VOCAB = parakeet.vocab;
  passthru = { inherit openvino openvino-genai openvino-tokenizers; };
  meta = {
    description = "Call transcripts, screenshot text, meaning and noise-cancelled microphones";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux;
  };
}
