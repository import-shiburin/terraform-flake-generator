use anyhow::{bail, Context, Result};
use std::path::Path;
use std::process::Command;

pub fn generate(dir: &Path, commit_sha: &str) -> Result<()> {
    let content = format!(
        r#"{{
  description = "Development environment";

  inputs = {{
    nixpkgs.url = "github:NixOS/nixpkgs/{}";
    flake-parts.url = "github:hercules-ci/flake-parts";
  }};

  outputs = inputs:
    inputs.flake-parts.lib.mkFlake {{ inherit inputs; }} {{
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      perSystem = {{ system, ... }}: let
        pkgs = import inputs.nixpkgs {{
          inherit system;
          config.allowUnfree = true;
        }};
      in {{
        devShells.default = pkgs.mkShell {{
          buildInputs = [
            pkgs.terraform
          ];
        }};
      }};
    }};
}}
"#,
        commit_sha
    );

    let path = dir.join("flake.nix");
    std::fs::write(&path, content)
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

pub fn git_add(dir: &Path) -> Result<()> {
    let status = Command::new("git")
        .args(["add", "--intent-to-add", "flake.nix"])
        .current_dir(dir)
        .status()
        .context("failed to run git")?;
    if !status.success() {
        bail!("git add --intent-to-add flake.nix failed ({})", status);
    }
    Ok(())
}
