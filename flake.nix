{
	inputs = {
		nixpkgs.url      = "github:nixos/nixpkgs";
		flake-utils.url  = "github:numtide/flake-utils";
		prolog-lsp.url   = "github:SKyletoft/prolog-lsp-flake";
		# The `swipl` Rust crate (0.3.16) expects SWI-Prolog's pre-10.0 API,
		# where the PL_* predicates return `int`. SWI-Prolog 10 switched those
		# to `bool`, so pin a nixpkgs that still ships SWI-Prolog 9.
		swipl-nixpkgs.url = "github:nixos/nixpkgs/nixos-24.05";
	};

	outputs = { self, nixpkgs, flake-utils, prolog-lsp, swipl-nixpkgs }:
		flake-utils.lib.eachDefaultSystem(system:
			let
				pkgs = import nixpkgs {
					inherit system;
					config.allowUnfree = true; # APL
				};
				swipl-pkgs = import swipl-nixpkgs { inherit system; };
				haskell-packages = [(pkgs.haskell.packages.ghc914.ghc.withPackages(pkgs: with pkgs; [
					QuickCheck
					unordered-containers
					haskell-language-server
				]))] ++ [
					pkgs.fourmolu
				];
				rust-packages = with pkgs; [
					rustc
					cargo
					rust-analyzer
					clippy
					rustfmt
				];
			in {
				devShells.default = pkgs.mkShell {
					nativeBuildInputs =
						[
							prolog-lsp.outputs.packages.${system}.default
							swipl-pkgs.swiProlog
							pkgs.gnumake
							pkgs.clang
							pkgs.llvmPackages.libclang
						]
						++ rust-packages
						++ haskell-packages;

					# bindgen (used by swipl-fli) needs libclang at build time
					LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
				};
			}
		);
}
