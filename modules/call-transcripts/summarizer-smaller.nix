# Gemma 4 E4B, the small one of Google's Gemma 4 family (Apache 2.0),
# as OpenVINO exported it with its weights in int4, the same files in
# kind as the larger model's (summarizer.nix): 6.2 GB on disk against
# its 14.6. call-transcripts picks a call's quotes with it unless a
# machine names another model (nixos.nix), and beside a larger one
# that a machine names, for the calls that one has no memory for or
# fails (modules/dictation/src/bin/call-transcripts/summarizer.rs).
#
# Read on 15 December 2026 on one public meeting of 51 minutes, with
# the larger model and Gemma 4 12B beside it, on a processor: each gave
# 26 quotes, every one found in the transcript. This one's picks held
# fewer of the lines where something was settled (the price, who the
# product is for, who does what next), 11 of them the larger model's
# own, and one rambling line; the 12B was no closer (9 of 26), took
# twice as long and is 7.6 GB. Loaded, it took 7.1 GiB of the memory
# free. On the XPS 14's GPU that evening it summed one of Joel's
# calls up in 82 seconds, loaded in 33 of them compiling first, with
# memory's least free 508 MiB and his programs stalled 233 millionths
# of a second. How good its picks are on his calls is not yet read.
{ fetchurl, linkFarm }:
let
  revision = "c157bc8d31bae5041874d4378667bc19ae0ee5c6";
  file = name: hash: {
    inherit name;
    path = fetchurl {
      url = "https://huggingface.co/OpenVINO/gemma-4-E4B-it-int4-ov/resolve/${revision}/${name}";
      inherit hash;
    };
  };
in
linkFarm "gemma-4-E4B-it-int4-ov" [
  (file "openvino_language_model.xml" "sha256-dUt1crvsh5r7MJhCPd8CHrvykvRbdcs/4QrIfJDZgR0=")
  (file "openvino_language_model.bin" "sha256-rWJUCXOo1T6FPmi/s/a/bZF4k9FhK5xnsmEtjW5VBn0=")
  (file "openvino_text_embeddings_model.xml" "sha256-A/+j5UZlPjRDlKBGiEVsf8MDaRnQNArQf/LgRjyNelQ=")
  (file "openvino_text_embeddings_model.bin" "sha256-9LoQfUA/WOQZDQv+85bJ5O2mdiAh5PQpwQpTu0+HruI=")
  (file "openvino_text_embeddings_per_layer_model.xml" "sha256-MQ46QtdvcmFFhx/tn/jtjBvG/4Xjuo0gWjNRt6ml7ns=")
  (file "openvino_text_embeddings_per_layer_model.bin" "sha256-5mZpH6JxyLbiaqbv8z8wMBSMC/5D06FRS5uZeppZTF4=")
  (file "openvino_vision_embeddings_model.xml" "sha256-QSCCGCXTG7aQwt3rTjnJYaShsKOVFgoya7rwPmfMPBc=")
  (file "openvino_vision_embeddings_model.bin" "sha256-bHYJ2YTbdcOUYfdLQYzz6sZbkNqGeKCLxOFY4vRSTD0=")
  (file "openvino_tokenizer.xml" "sha256-/dJPNt0WBP1kZYbt7h2u5PYpFtrc3y0mdEb5OnB9S0c=")
  (file "openvino_tokenizer.bin" "sha256-csxhOFoULCmh6jcSW516TFd1/oOGpfbbHdEQjqXsE2E=")
  (file "openvino_detokenizer.xml" "sha256-/QqmR+Kszk5UwBEooD+Z5KKED1Lv6KOrVFSqWAPHRas=")
  (file "openvino_detokenizer.bin" "sha256-RhkZvae1RkU+kDBSWIxXjj6U6eghW3zsB8sAy5dFnRM=")
  (file "config.json" "sha256-SGHdbJju6pePl9hx/8UxPq/UVtZjssT3I7X6k3ORTE0=")
  (file "generation_config.json" "sha256-TC0YwHLcVMwu6PSinmNSX1a8l6FKDpPJowdVuntrkBQ=")
  (file "openvino_config.json" "sha256-RR/DYD0Iw6H7ALtC/6tOAPyObmtmIeYL6IPoETcS6mY=")
  (file "preprocessor_config.json" "sha256-EkdtYmuJ4nOpssakk6YxmrAkJ+v802NdkrKVhLJ8ckk=")
  (file "processor_config.json" "sha256-Mr30XSrUzCmggi3dFXoYLedmRPBBmmIo0VFJUlbpgTw=")
  (file "tokenizer_config.json" "sha256-qi9AiREefC8j7jBkFTJnrY1yv2c3i+09icYrIKDJb4g=")
  (file "tokenizer.json" "sha256-zI06DONkZszBJ4v5h99fcdsXGbnKa0EYJk9Fy2J7/g8=")
  (file "chat_template.jinja" "sha256-CiyAc8h4qx2gBL7pM6mYYGU3u7YgFjEDUscoXD8BxbU=")
]
