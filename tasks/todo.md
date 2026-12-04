# ROLL RIOT Implementation Tasks

- [x] **Task 1: Establish GitHub repository and workspace structure**
  - Acceptance: Repository is initialized in the D: workspace, has the target remote if permitted, and contains no unrelated source changes.
  - Verification: `git status --short --branch` and `git remote -v`.
  - Dependencies: None.
  - Estimated scope: Small.

- [x] **Task 2: Pin Rust/Bevy/WASM dependencies and verify native compilation**
  - Acceptance: Rust, Bevy 0.20.1, Trunk, wasm target, and compatible physics dependencies are pinned and build.
  - Verification: `rustc --version`, `cargo test --workspace`, and native/WASM build commands.
  - Dependencies: Task 1.
  - Estimated scope: Medium.

- [x] **Task 3: Add game-state shell, settings model, and minimal app/test bootstrap**
  - Acceptance: App starts in title state, transitions to playing/pause, and settings have defined defaults.
  - Verification: Focused Bevy headless state tests and native startup.
  - Dependencies: Task 2.
  - Estimated scope: Medium.

- [x] **Checkpoint: Foundation**
  - [x] Native build and tests pass.
  - [ ] WASM target/toolchain can compile or the blocker is recorded.
  - [x] Repository status and remote are clean and documented.

- [x] **Task 4: Implement roll, steering, braking, jump, air-control, and slope inputs**
  - Acceptance: Input creates reproducible acceleration and braking in fixed-step tests.
  - Verification: Headless movement tests and a native control test.
  - Dependencies: Foundation checkpoint.
  - Estimated scope: Medium.

- [x] **Task 5: Add ball rotation and frame-rate-independent momentum tuning**
  - Acceptance: Transform rotates with surface motion and fixed-step movement matches across frame rates.
  - Verification: Unit tests for speed/braking and a 30/144 FPS probe or equivalent browser test.
  - Dependencies: Task 4.
  - Estimated scope: Medium.

- [ ] **Task 6: Add boost, checkpoint, fall recovery, and collision response**
  - Acceptance: Boosts add bounded velocity, checkpoints update respawn state, falls recover safely, and collisions do not tunnel at game speed.
  - Verification: Focused headless tests and a native/browser obstacle run.
  - Dependencies: Tasks 4-5.
  - Estimated scope: Medium.

- [x] **Task 7: Implement camera follow, look-ahead, and constrained camera feedback**
  - Acceptance: Camera tracks the ball smoothly, looks ahead with speed, and never causes unstable platform readability.
  - Verification: Native/browser visual smoke test.
  - Dependencies: Task 4.
  - Estimated scope: Medium.

- [ ] **Checkpoint: Core Movement**
  - [ ] Movement tests pass in a deterministic headless Bevy app.
  - [ ] Native movement smoke test is playable.
  - [ ] No known tunnelling or frame-rate-dependent motion defects.

- [ ] **Task 8: Build the first tutorial course and readable start/goal route**
  - Acceptance: A designed level teaches motion, braking/jumping/boosts progressively and has a clear goal.
  - Verification: Manual browser completion and route review.
  - Dependencies: Core movement checkpoint.
  - Estimated scope: Medium.

- [ ] **Task 9: Add collectibles, checkpoints, finish trigger, hazards, and respawn**
  - Acceptance: Each system activates once or deterministically, tracks state, and survives restart/replay.
  - Verification: Automated state tests plus browser interaction test.
  - Dependencies: Task 8.
  - Estimated scope: Medium.

- [ ] **Task 10: Add timer, speed, score, completion summary, pause, restart, and level selection UI**
  - Acceptance: State transitions and summaries are correct and visible at common desktop resolutions.
  - Verification: Headless state/score tests and browser UI smoke test.
  - Dependencies: Tasks 8-9.
  - Estimated scope: Large but limited to 5 files.

- [ ] **Task 11: Add camera, landing, pickup, checkpoint, boost, and completion feedback**
  - Acceptance: Important actions have restrained visual and audio feedback with no distracting camera behavior.
  - Verification: Browser interaction smoke test and console review.
  - Dependencies: Tasks 7-10.
  - Estimated scope: Medium.

- [ ] **Checkpoint: Vertical Slice**
  - [ ] First level is completable start-to-finish in a real browser.
  - [ ] Replay, pause, restart, and completion flows work.
  - [ ] Presentation has no placeholder menu or debug-only elements.

- [ ] **Task 12: Build speed/ramp course**
- [ ] **Task 13: Build precision course**
- [ ] **Task 14: Build aerial/trick course**
- [ ] **Task 15: Build final combined course**
  - Each course acceptance: distinct gameplay premise, clear route, optional risk/reward route, checkpoint/collectibles/finish, and replayability.
  - Verification: Automated setup checks and manual browser completion.
  - Dependencies: Vertical slice checkpoint.

- [ ] **Checkpoint: World Content**
  - [ ] Five levels are meaningfully distinct and completable.
  - [ ] Every level passes collectible/checkpoint/finish checks.
  - [ ] Course composition passes manual gameplay review.

- [ ] **Task 16: Produce art direction and shared visual/asset system**
- [ ] **Task 17: Apply sky, lighting, fog, islands, particles, and motion effects**
- [ ] **Task 18: Add rolling, jump, landing, boost, pickup, menu, checkpoint, and completion audio**
- [ ] **Task 19: Polish UI, settings persistence, controls, resize, and fullscreen behavior**
  - Acceptance for Tasks 16-19: A coherent licensed asset set and polished presentation cover every major action.
  - Verification: Real browser visual/audio/sizing smoke test and asset manifest/license review.
  - Dependencies: World content checkpoint.

- [ ] **Checkpoint: Presentation**
  - [ ] Visual assets share one style.
  - [ ] Asset manifest and licenses are complete.
  - [ ] Browser smoke test has no application-breaking console errors.

- [ ] **Task 20: Produce and optimize the release WASM build**
- [ ] **Task 21: Add GitHub Actions native/WASM/quality checks**
- [ ] **Task 22: Capture real screenshots/gameplay evidence and recording plan**
- [ ] **Task 23: Finish README, controls, architecture, build/deploy, tests, limitations, and license**
- [ ] **Task 24: Deploy and verify the public browser build**
  - Acceptance for Tasks 20-24: WASM and native builds are reproducible, CI is active, public docs are complete, and the deployed URL works or the limitation is explicit.
  - Verification: Release build, CI run, HTTP/browser check of public URL, and repository review.
  - Dependencies: Presentation checkpoint.

- [ ] **Checkpoint: Complete**
  - [ ] Native tests/builds pass.
  - [ ] Release WASM build and public URL are verified.
  - [ ] Repository documentation and licensing are complete.
  - [ ] No unverified success claims remain.
