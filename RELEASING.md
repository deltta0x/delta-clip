# Publishing a new release

Installed copies of DELTA CLIP (1.7.11 and later) look at the latest release of the
repository named on the `repository` line of `Cargo.toml`. To use another repository,
change that one line (and the links in the README) and build again. The repository
has to be public.

1. Raise the version in `Cargo.toml` (for example `1.7.11` to `1.7.12`) and in
   `delta-clip.manifest` (`1.7.12.0`).
2. Run `cargo build --release` once, so `Cargo.lock` picks up the new version.
3. Write the changelog in `RELEASE_NOTES.md`. It is what people see in the popup.
4. Commit, tag and push:

```sh
git add -A
git commit -m "DELTA CLIP 1.7.12"
git push
git tag v1.7.12
git push origin v1.7.12
```

GitHub Actions builds the installer and publishes the release with it. The tag must
match the version in `Cargo.toml`, or the build stops.

If you publish by hand instead: create the release with the tag `v1.7.12` and attach
the installer. Its name must end in `Setup.exe`. Drafts and pre-releases are ignored.
