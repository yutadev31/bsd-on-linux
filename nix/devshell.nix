{ pkgs, ... }:
let
  rustToolchain = pkgs.rust-bin.stable.latest.default.override {
    extensions = [
      "rust-src"
      "rust-analyzer"
    ];
  };
in
pkgs.mkShell {
  packages = with pkgs; [
    nixd
    nixfmt
    typos-lsp

    rustToolchain
    tombi
  ];
}
