let
    pkgs = import (import ./.tack).nixpkgs {};
in
pkgs.mkShell {
    packages = [
        pkgs.cargo
        pkgs.rust-analyzer
        pkgs.aoc-cli
        ];
}