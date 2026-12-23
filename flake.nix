{
  description = "quizmd: the toolchain that compiles its Typst and LaTeX exports";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      devShells = forAll (pkgs: {
        # `nix develop`, or `nix develop -c scripts/compile-papers.sh`.
        default = pkgs.mkShell {
          packages = [
            # mitex reads the LaTeX math of a quiz; from nixpkgs, so that
            # compiling needs no network.
            (pkgs.typst.withPackages (p: [ p.mitex ]))
            # What `export --to latex` uses beyond the small scheme.
            (pkgs.texliveSmall.withPackages (p: [ p.ulem ]))
          ];
        };
      });
    };
}
