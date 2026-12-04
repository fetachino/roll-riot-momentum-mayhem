# Implementation Plan: ROLL RIOT - Momentum Mayhem

## Overview

Implement ROLL RIOT in Rust and Bevy, beginning with native and WASM foundation work, then a complete playable vertical slice, then a first world of meaningful levels, presentation polish, browser deployment, and public repository release. The selected Bevy baseline is 0.20.1 with Rust 1.97.1 or newer; compatibility will be verified before source is written.

## Architecture Decisions

- Pin Bevy to `=0.20.1` and Rust to a tested stable toolchain supporting it.
- Use Bevy ECS plugins for game state, movement, camera, levels, collectibles, checkpoints, scoring, UI, effects, audio, and settings.
- Use fixed-step systems for physics simulation and render-frame systems only for camera/UI/VFX presentation.
- Prefer a 3D Bevy implementation with either Avian or Rapier only after confirming Bevy 0.20 compatibility.
- Build one tutorial level completely before creating additional level content.
- Keep the public build deployable through a standard `Trunk.toml` and GitHub Actions workflow.
- Use original procedural meshes/materials or properly documented/licensed assets.

## Task List

### Phase 1: Foundation
- [ ] Task 1: Establish GitHub repository and workspace structure.
- [ ] Task 2: Pin Rust/Bevy/WASM dependencies and verify native compilation.
- [ ] Task 3: Add game-state shell, settings model, and minimal app/test bootstrap.

### Checkpoint: Foundation
- [ ] Native build and tests pass.
- [ ] WASM target/toolchain can compile or the exact blocker is recorded.
- [ ] Repository status and remote are clean and documented.

### Phase 2: Core Movement
- [ ] Task 4: Implement roll, steering, braking, jump, air-control, and slope inputs.
- [ ] Task 5: Add ball rotation and frame-rate-independent momentum tuning.
- [ ] Task 6: Add boost, checkpoint, fall recovery, and collision response.
- [ ] Task 7: Implement camera follow, look-ahead, and constrained camera feedback.

### Checkpoint: Core Movement
- [ ] Movement tests pass in a deterministic headless Bevy app.
- [ ] Native movement smoke test is playable.
- [ ] No known tunnelling or frame-rate-dependent motion defects.

### Phase 3: Vertical Slice
- [ ] Task 8: Build the first tutorial course and readable start/goal route.
- [ ] Task 9: Add collectibles, checkpoints, finish trigger, hazards, and respawn.
- [ ] Task 10: Add timer, speed, score, completion summary, pause, restart, and level selection UI.
- [ ] Task 11: Add camera, landing, pickup, checkpoint, boost, and completion feedback.

### Checkpoint: Vertical Slice
- [ ] The first level is completable from start to finish in a real browser.
- [ ] Replay, pause, restart, and completion flows work.
- [ ] Level has no placeholder menu or debug-only presentation.

### Phase 4: World Content
- [ ] Task 12: Build speed/ramp course.
- [ ] Task 13: Build precision course.
- [ ] Task 14: Build aerial/trick course.
- [ ] Task 15: Build final combined course.

### Checkpoint: World Content
- [ ] Each level introduces a distinct gameplay idea.
- [ ] All five levels are completable and have scoped collectible/checkpoint/finish requirements.
- [ ] Course composition passes manual gameplay review.

### Phase 5: Presentation and Audio
- [ ] Task 16: Produce the art direction document and coherent platform/ball/color/material system.
- [ ] Task 17: Apply lighting, sky, fog, distant islands, particles, and restrained motion effects.
- [ ] Task 18: Add original/licensed rolling, landing, jump, boost, pickup, menu, and completion sounds.
- [ ] Task 19: Polish UI, settings persistence, controls, and responsive fullscreen behavior.

### Checkpoint: Presentation
- [ ] Visual assets share a single identifiable style.
- [ ] Asset manifest and licenses are complete.
- [ ] Browser smoke test has no application-breaking console errors.

### Phase 6: Browser and Repository Release
- [ ] Task 20: Produce and optimize the release WASM build.
- [ ] Task 21: Add GitHub Actions native/WASM/quality checks.
- [ ] Task 22: Capture real screenshots and gameplay evidence; prepare recording plan where unavailable.
- [ ] Task 23: Finish README, controls, architecture, build/deploy, testing, limitations, and license.
- [ ] Task 24: Deploy and verify the public browser build.

### Checkpoint: Complete
- [ ] Native tests/builds pass.
- [ ] Release WASM build and public URL are verified.
- [ ] Repository documentation and licensing are complete.
- [ ] Known limitations are explicit; no unverified success claims remain.

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Bevy 0.20 physics APIs differ from older examples | High | Pin 0.20.1 and verify against migration/docs and the installed skill |
| Rust toolchain is unavailable in the environment | High | Install rustup/toolchain or document the exact blocker |
| Browser audio or input restrictions | Medium | Add user-gesture activation and browser-specific smoke checks |
| WASM bundle size or asset loading is slow | Medium | Profile first, optimize mesh/texture/audio assets, and publish measured evidence |
| Public GitHub Pages setup or DNS is blocked | High | Use release artifacts plus detailed fallback/deployment instructions; do not claim deployment success |
| Real gameplay feel is difficult to judge manually | Medium | Use deterministic tests plus focused browser playtests and explicit playtest notes |

## Open Questions

- Confirmed Bevy 0.20.1 compatibility remains to be proven in the actual Rust toolchain.
- Final licensed asset sources must be selected during the art/presentation phase.
- Public Pages deployment will proceed only if repository settings/permissions permit it.
