# dictation and dictation-chord, built from this directory's crate with its
# tests run as it builds, linked to OpenVINO's C API and GenAI's. It takes
# its shape from the terminal kit (../../terminal-kit), so the source is
# cut from the modules folder holding both, and the build runs in this one.
# OpenVINO and its tokenizers are nixpkgs', from the cache, and GenAI is
# patched beside the crate above (../openvino-genai.nix says why); the
# service names the same tokenizers, from passthru.
#
# It is a package of its own so dictation's service names a store path that
# moves only when what it runs does. Built in the crate above, it moved
# with every change to call-transcripts, screen-text, meaning or
# noise-cancelled, and each switch that carried one restarted the service,
# which loads its models as it starts: on 18 December 2026 one loaded
# 1.3 GiB in 14 s with 615 MiB free, the day's largest burst of direct
# reclaim, for a change to how a crate's source is cut. The check
# dictation-starts-again-for-its-own-alone holds the source to this crate and
# the kit.
{
  callPackage,
  lib,
  openvino,
  openvino-tokenizers,
  rustPlatform,
}:
let
  openvino-genai = callPackage ../openvino-genai.nix { };
  src = import ../../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [ ../../terminal-kit/Cargo.toml ];
  };
  # What compiles the models names the folder they're kept in
  # (src/cache.rs), so a rebuild of this crate, or of the one above, keeps
  # Whisper's and the summarizer's compiled models rather than paying
  # their NPU compile again. The crate above compiles cache.rs too, and
  # its package reads this from here, so the two never name different
  # folders.
  compiledWith = "${openvino} ${openvino-genai}";
in
rustPlatform.buildRustPackage {
  pname = "dictation-service";
  version = "0.1.0";
  inherit src;
  sourceRoot = "${src.name}/dictation/service";
  cargoLock.lockFile = ./Cargo.lock;
  buildInputs = [
    openvino
    openvino-genai
  ];
  env.DICTATION_COMPILED_WITH = compiledWith;
  passthru = {
    inherit
      compiledWith
      openvino
      openvino-genai
      openvino-tokenizers
      ;
  };
  meta = {
    description = "Dictation: what's said, typed into the focused window";
    license = lib.licenses.mit;
    mainProgram = "dictation";
    platforms = lib.platforms.linux;
  };
}
