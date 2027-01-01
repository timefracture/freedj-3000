# MicroDeck engine

This branch is the MicroDeck engine based on FreeDJ v1.0.3. The app builds from this checkout without an external patch. The simulator dashboard and Pi image tooling live in the separate local lab. No test library is required to build the engine.

- Build the player with `cargo build -p opendeck-app --bin opendeck --features renderer-sdl`.
- For the local simulator add `--features microdeck-lab`. This enables stdin control and status feedback. Use the normal player build on hardware.
- Run the focused regression suite with `cargo test -p opendeck-app --lib --features renderer-sdl microdeck`. The Pico profile is in crates/app/src/surface/microdeck.toml.

## Maintenance

Keep main as a mirror of audiodestrukt/freedj-3000. Update it with `git fetch upstream`, then `git switch main`, `git merge --ff-only upstream/main` and `git push origin main`. Integrate upstream on a separate branch from microdeck and test before merging. Preserve copyright and licence notices and update dated change notices in modified inherited files.

For a contribution, start a focused branch with `git switch --no-track -c contrib/short-description upstream/main`. Port only that change and its tests. Push to origin and compare against audiodestrukt/freedj-3000 main. Keep the public branch free of local paths, private libraries, screenshots and generated images.
