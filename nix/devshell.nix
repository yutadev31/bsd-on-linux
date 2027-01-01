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

    qemu
    libisoburn
    openssh
    binutils
    llvmPackages.clang-unwrapped
    llvmPackages.lld

    python3
    pyright
    black
  ];

  FREEBSD_CC = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";
  FREEBSD_LD = "${pkgs.llvmPackages.lld}/bin/ld.lld";
}
