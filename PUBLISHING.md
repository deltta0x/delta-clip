# Publishing to GitHub

This checkout is configured for https://github.com/deltta0x/delta-clip.
The repository must be public for the app's release updates to work.

## Create the repository

1. Sign in to GitHub as **deltta0x**.
2. Open https://github.com/new and create a public repository named **delta-clip**.
   Leave the README, license and .gitignore options unchecked because this project already contains them.
3. From this folder, run:

   ```powershell
   git remote add origin https://github.com/deltta0x/delta-clip.git
   git push -u origin main
   ```

If an origin already exists, inspect it with `git remote -v` and use
`git remote set-url origin https://github.com/deltta0x/delta-clip.git` if needed.

## Publish version 1.7.11

After the main branch is on GitHub, push the matching version tag:

```powershell
git tag v1.7.11
git push origin v1.7.11
```

The build workflow creates a GitHub Release with DELTA-CLIP-Setup.exe.
Check the Actions and Releases tabs on GitHub for its status. The original
installer can be kept separately as a backup. Avoid attaching two installers
with names ending in Setup.exe to the same release.

## Build locally

Install Rust, the x86_64 Windows GNU toolchain and NSIS. The project's
.cargo/config.toml selects x86_64-pc-windows-gnu by default.

```powershell
rustup target add x86_64-pc-windows-gnu
cargo build --release --locked
makensis installer.nsi
```

See README.md for the Linux/WSL build instructions and RELEASING.md for
future version releases.
