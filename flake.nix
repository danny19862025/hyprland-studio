{
  description = "Hyprland Studio — universal one-click Hyprland ricing & multi-distro setup studio";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };

        hyprland-studio = pkgs.rustPlatform.buildRustPackage {
          pname = "hyprland-studio";
          version = "0.1.0";
          src = ./.;

          cargoLock.lockFile = ./Cargo.lock;

          nativeBuildInputs = with pkgs; [
            pkg-config
            wrapGAppsHook4
          ];

          buildInputs = with pkgs; [
            gtk4
            libadwaita
          ];

          postInstall = ''
            install -Dm644 assets/hyprland-studio.svg \
              $out/share/icons/hicolor/scalable/apps/hyprland-studio.svg
            install -Dm644 assets/hyprland-studio.desktop \
              $out/share/applications/hyprland-studio.desktop
          '';

          meta = with pkgs.lib; {
            description = "Universal one-click Hyprland ricing & multi-distro setup studio";
            homepage = "https://github.com/danny19862025/hyprland-studio";
            license = licenses.mit;
            mainProgram = "hyprland-studio";
            platforms = platforms.linux;
          };
        };
      in
      {
        packages.default = hyprland-studio;

        apps.default = {
          type = "app";
          program = "${hyprland-studio}/bin/hyprland-studio";
        };

        devShells.default = pkgs.mkShell {
          inputsFrom = [ hyprland-studio ];
          packages = with pkgs; [ cargo rustc ];
        };
      }
    ) // {
      nixosModules.default = { pkgs, ... }: {
        environment.systemPackages = [ self.packages.${pkgs.system}.default ];
      };
    };
}
