{
	inputs = {
		nixpkgs.url      = "github:nixos/nixpkgs";
		flake-utils.url  = "github:numtide/flake-utils";
		prolog-lsp.url   = "github:SKyletoft/prolog-lsp-flake";
	};

	outputs = { self, nixpkgs, flake-utils, prolog-lsp }:
		flake-utils.lib.eachDefaultSystem(system:
			let
				pkgs = import nixpkgs {
					inherit system;
					config.allowUnfree = true; # APL
				};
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
							pkgs.swi-prolog
							pkgs.gnumake
							pkgs.clang
							pkgs.llvmPackages.libclang
						]
						++ rust-packages
						++ haskell-packages;
				};
			}
		);
}
