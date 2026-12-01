{
  description = "Advent of Code";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs, ... }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      # One directory with all Rust tools plus the std sources, for IDEs that need fixed paths.
      # IDEs run these binaries outside the dev shell, so cargo and rustc carry the linker on their own PATH.
      # lib-src is a copy, not a symlink: RustRover copies the std sources and does not follow a symlink there.
      packages = forAllSystems (pkgs: {
        toolchain = pkgs.symlinkJoin {
          name = "rust-toolchain";
          paths = with pkgs; [
            rustc
            cargo
            rustfmt
            clippy
          ];
          nativeBuildInputs = [ pkgs.makeWrapper ];
          postBuild = ''
            cp -r --no-preserve=mode ${pkgs.rustPlatform.rustLibSrc} $out/lib-src
            for bin in cargo rustc; do
              wrapProgram $out/bin/$bin --prefix PATH : ${pkgs.stdenv.cc}/bin
            done
          '';
        };
      });

      devShells = forAllSystems (
        pkgs:
        let
          toolchain = self.packages.${pkgs.stdenv.hostPlatform.system}.toolchain;
        in
        {
          default = pkgs.mkShell {
            packages = [
              toolchain
              pkgs.rust-analyzer
            ];

            RUST_SRC_PATH = "${toolchain}/lib-src";

            # RustRover points at .toolchain/bin and .toolchain/lib-src.
            shellHook = ''
              if [ -f flake.nix ]; then
                ln -sfn ${toolchain} .toolchain
              fi
            '';
          };
        }
      );
    };
}
