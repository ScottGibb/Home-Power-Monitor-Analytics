{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {
    self,
    nixpkgs,
    rust-overlay,
    flake-utils,
  }:
    # Nixpkgs 26.11 dropped x86_64-darwin.
    flake-utils.lib.eachSystem ["x86_64-linux" "aarch64-linux" "aarch64-darwin"] (
      system: let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [rust-overlay.overlays.default];
        };

        mkLintCheck = name: tool: command:
          pkgs.runCommand name
          {
            src = self;
            nativeBuildInputs = [tool];
          }
          ''
            cd "$src"
            ${command}
            touch "$out"
          '';
      in {
        formatter = pkgs.alejandra;

        checks = {
          formatting = mkLintCheck "alejandra-check" pkgs.alejandra "alejandra --check .";
          deadnix = mkLintCheck "deadnix-check" pkgs.deadnix "deadnix --fail .";
          statix = mkLintCheck "statix-check" pkgs.statix "statix check .";
        };

        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs;
            [
              (rust-bin.stable."1.97.1".default.override {
                extensions = [
                  "clippy"
                  "rust-analyzer"
                  "rust-src"
                  "rustfmt"
                ];
              })
              pkg-config
              cmake
              openssl.dev
              libusb1.dev
              alejandra
              deadnix
              statix
              sqlx-cli
              # cargo-cross has to be installed outside Nix because it is not in Nixpkgs.
              fish
            ]
            ++ lib.optionals stdenv.isDarwin [
              libiconv
            ];
          env = {
            DATABASE_URL = "postgres://admin:admin@127.0.0.1:5432/db";
            SQLX_OFFLINE = "true";
          };

          PKG_CONFIG_PATH = with pkgs;
            lib.makeSearchPathOutput "dev" "lib/pkgconfig" [
              openssl.dev
              libusb1.dev
            ];

          shellHook = ''
            echo "🦀 Rust + SQLx Development Environment Loaded"
            echo "💡 Run 'SQLX_OFFLINE=false cargo sqlx prepare' when updating .sql files!"
          '';
        };
      }
    );
}
