{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    utils = {
      url = "github:vivAnicc/nix-utils";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, utils }:
    utils.lib.mkFlake (system:
      let
        pkgs = import nixpkgs {inherit system;};
        name = "matrix-rs";
      in {
        packages.${system} = {
          default = self.packages.${system}.${name};

          ${name} = pkgs.rustPlatform.buildRustPackage {
            pname = name;
            version = "0.0.1";

            src = ./.;

            # cargoHash = pkgs.lib.fakeHash;
            cargoLock.lockFile = ./Cargo.lock;
          };
        };

        devShells.${system}.default = with pkgs; mkShell {
          buildInputs = [ cargo rustc rustfmt rustPackages.clippy ];
          RUST_SRC_PATH = rustPlatform.rustLibSrc;
        };
      }
    );
}
