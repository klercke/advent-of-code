{
  description = "Advent of Code solutions";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    crane.url = "github:ipetkov/crane";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    git-hooks-nix = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      imports = [ inputs.git-hooks-nix.flakeModule ];

      systems = [
        "x86_64-linux"
      ];

      perSystem =
        {
          config,
          system,
          pkgs,
          ...
        }:
        let
          toolchainFor = p: p.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          craneLib = (inputs.crane.mkLib pkgs).overrideToolchain toolchainFor;

          commonArgs = {
            src = craneLib.cleanCargoSource ./2026;
            strictDeps = true;
          };

          cargoArtifacts = craneLib.buildDepsOnly commonArgs;
        in
        {
          _module.args.pkgs = import inputs.nixpkgs {
            inherit system;
            overlays = [ inputs.rust-overlay.overlays.default ];
          };

          checks.clippy = craneLib.cargoClippy (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--all-targets -- --deny warnings";
            }
          );

          pre-commit.settings = {
            package = pkgs.prek;
            hooks = {
              rustfmt = {
                enable = true;
                packageOverrides = {
                  cargo = toolchainFor pkgs;
                  rustfmt = toolchainFor pkgs;
                };
                settings.manifest-path = "./2026/Cargo.toml";
              };
              nixfmt.enable = true;
              statix.enable = true;
              deadnix.enable = true;
              taplo.enable = true;
              typos = {
                enable = true;
                excludes = [
                  "^2021/"
                  "^2023/"
                ];
              };
              actionlint.enable = true;
              zizmor.enable = true;
              convco.enable = true;
            };
          };

          devShells.default = craneLib.devShell {
            packages = [
              pkgs.aoc-cli
              pkgs.just
              pkgs.cargo-nextest
              pkgs.hyperfine
              pkgs.prek
            ]
            ++ config.pre-commit.settings.enabledPackages;
            shellHook = config.pre-commit.installationScript;
          };

          formatter = pkgs.nixfmt;
        };
    };
}
