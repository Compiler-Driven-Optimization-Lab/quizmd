{
  description = "quizmd: the command, and the toolchain that compiles its Typst and LaTeX exports";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      # `nix run`, `nix build`, or `nix profile install`: the command.
      packages = forAll (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "quizmd";
          version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "quizmd-cli" ];
          # The tests run in CI; some of them want the Go reference's fixtures laid out as in the repository.
          doCheck = false;
          meta = {
            description = "Quizzes written as text: check, format and export them";
            mainProgram = "quizmd";
          };
        };
      });

      devShells = forAll (pkgs: {
        # `nix develop path:.`, or `nix develop path:. -c scripts/compile-papers.sh`.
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
