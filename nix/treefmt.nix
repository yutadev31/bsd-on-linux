{ pkgs, ... }:
{
  projectRootFile = "flake.nix";
  programs.nixfmt.enable = true;
  programs.rustfmt = {
    enable = true;
    package = pkgs.rust-bin.stable.latest.rustfmt;
    edition = "2024";
  };
}
