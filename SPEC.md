# Spec: ROLL RIOT - Momentum Mayhem

## Objective

Build a complete, polished, browser-playable 3D arcade physics game in Rust using Bevy. The player controls a rolling ball across colorful floating courses, building and preserving momentum, taking alternate routes, collecting rewards, reaching checkpoints, and completing levels for time and score.

Success means a player can start the game, understand the controls through a well-designed first level, complete and replay meaningful levels, and launch the game in a modern desktop browser from a public GitHub Pages build or another justified free hosting service.

## Assumptions

1. The implementation will remain in the D: workspace at `D:\building game using diff language`.
2. The public repository name is `roll-riot-momentum-mayhem`, owned by `fetachino`.
3. The codebase will be Rust-first with Bevy and WebAssembly; JavaScript is limited to unavoidable browser/build integration.
4. Apache-2.0 is used unless existing repository metadata establishes an appropriate license.
5. The first deliverable is a fully playable vertical slice before additional content is expanded.
6. "Desktop browser" means modern Chromium/Firefox/Safari-family browsers rather than mobile or legacy browsers.

## Tech Stack

- Rust and Cargo
- Bevy, pinned to one toolchain-compatible stable release after official compatibility research
- Avian or Rapier only if it is compatible with the selected Bevy and WASM toolchains
- Trunk or a similarly justified Rust/WASM build tool
- GitHub Actions for build and quality checks
- GitHub Pages for the public browser build, if deployment verification succeeds

Exact dependency versions and the Rust/Bevy minimum supported versions will be recorded in `rust-toolchain.toml` and `Cargo.toml` before implementation.

## Commands

The exact commands will be finalized when the project and pinned toolchain are established. Expected commands:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
cargo run
trunk serve --open
trunk build --release
```

Native and WASM build commands must be documented in the final README and CI.

## Project Structure

```text
assets/
  art/
  audio/
  fonts/
docs/
src/
  main.rs
  app/
  camera/
  collectibles/
  effects/
  levels/
  movement/
  scoring/
  state/
  ui/
tests/
.github/workflows/
index.html
Trunk.toml
Cargo.toml
rust-toolchain.toml
README.md
LICENSE
ASSET_MANIFEST.md
```

The layout may be reduced where smaller modules fit more clearly, but gameplay code will not be concentrated in one source file.

## Code Style

- Follow rustfmt output; do not suppress Clippy without an explicit justification.
- Use Bevy plugins to isolate systems and responsibilities.
- Use strongly typed resources/components/events for state and gameplay transitions.
- Keep deterministic gameplay values in named constants or level definitions.
- Prefer small functions and explicit ECS boundaries over broad global abstractions.

Example style:

```rust
#[derive(Component)]
pub struct PlayerBall;

#[derive(Resource, Default)]
pub struct RunStats {
    pub elapsed_seconds: f32,
    pub collectible_count: u32,
    pub score: u32,
}
```

## Testing Strategy

- Unit-test movement calculations, score calculations, collectible rules, checkpoint rules, and state transitions.
- Integration-test level setup and cleanup where Bevy test patterns allow it reliably.
- Run native debug/release builds and the actual WASM build.
- Use a real browser for smoke tests, resize/fullscreen checks, input checks, asset loading, and one complete level run.
- Capture browser console errors and measured loading/runtime information where available.
- Report implemented, automated-test verified, manually gameplay-tested, browser-verified, and deployment-verified separately.
- Do not describe a feature as tested merely because it compiles.

## Boundaries

- Always: preserve the approved Rust/Bevy architecture, run targeted tests and formatting, inspect diffs, document limitations, and verify browser behavior before claiming browser support.
- Ask first: replacing Bevy, dropping Rust/WASM requirements, changing repository ownership/name, or introducing a paid external service.
- Never: use ripped, unlicensed, unclear-license, or copyrighted game assets; commit secrets; fabricate test, screenshot, video, push, release, or deployment results; turn the game into JavaScript/TypeScript/Three.js/React/Phaser.

## Success Criteria

1. `cargo test --workspace` passes.
2. Native and release WASM builds complete with pinned dependencies.
3. The first level is playable from start to finish with clear movement and readable routing.
4. Movement visibly rotates the ball and supports acceleration, steering, braking, jumping, slopes, boosts, and recovery.
5. Collectibles, checkpoints, scoring, timer, pause/restart, level completion, and level selection work.
6. The UI, level selection, settings, pause, completion flow, and resizing are styled and usable.
7. A coherent sky-course art and audio direction is applied to the playable levels.
8. Browser loading succeeds with no application-breaking console errors.
9. The public repository includes build instructions, controls, architecture notes, asset licenses, tests, limitations, and Apache-2.0 licensing.
10. Any deployed browser build is verified at the public URL; otherwise the README clearly identifies deployment as blocked.

## Open Questions

1. Preferred Bevy/Avian/Rapier versions are unresolved until official compatibility and local toolchain checks are completed.
2. Final number of levels is initially fixed at a playable first world: tutorial, speed, precision, trick, and final course only if each is meaningfully implemented.
3. Online multiplayer is out of scope unless the repository explicitly establishes a future milestone.
4. Narrated gameplay video is only required if a working browser recording workflow is available; otherwise a recording plan will be documented honestly.
