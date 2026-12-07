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
				]))] ++ (with pkgs; [
					haskell-language-server
					fourmolu
				]);
				rust-packages = with pkgs; [
					rustc
					cargo
					rust-analyzer
					clippy
					rustfmt
				];
				python-packages = [(pkgs.python314.withPackages(p: with p; [
					pillow
				]))];
			in {
				devShells.default = pkgs.mkShell {
					nativeBuildInputs =
						[
							prolog-lsp.outputs.packages.${system}.default
							pkgs.swi-prolog
							pkgs.hyperfine
							pkgs.gnumake
						]
						++ rust-packages
						++ haskell-packages
						++ python-packages;
				};
			}
		);
}
