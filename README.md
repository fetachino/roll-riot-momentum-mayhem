# ROLL RIOT: Momentum Mayhem

**A colorful 3D momentum-arcade game for modern desktop browsers.**

ROLL RIOT is a Rust + Bevy game about building speed, steering a rolling ball, jumping across floating courses, and replaying levels for faster times and higher scores.

## Current playable state

The current build contains:

- A rolling ball with momentum-based keyboard movement
- Steering, braking, jumping, and visible angular rotation
- Avian 3D rigid-body collisions
- A prototype floating course
- A smooth follow camera
- A live title, HUD, pause, collectible, checkpoint, boost, and finish flow
- Five selectable course configurations: Skyway, Boostline, Precision, Aerial, and Mayhem
- Native and WebAssembly build paths

This is an active vertical-slice build. It is not yet the complete five-level public release.

## Play locally

### Native desktop

```powershell
cargo run
```

### Browser development

```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve --address 127.0.0.1 --port 4173
```

Open `http://127.0.0.1:4173/`.

### Release WASM build

```powershell
trunk build --release
```

The deployable browser files are written to `dist/`.

## Controls

| Action | Keys |
|---|---|
| Start run / confirm | `Enter` |
| Select course | `1`–`5` |
| Accelerate / steer | `W`, `A`, `S`, `D` or arrow keys |
| Brake | `Space` |
| Jump | `E` |
| Pause / resume | `Esc` |
| Restart after finishing | `R` |

## Development setup

- Rust 1.97.1
- Bevy 0.20.1
- Avian 3D 0.8.0
- Trunk 0.22.2
- Visual Studio 2022 Build Tools with the C++ workload on Windows

## Verification

```powershell
cargo fmt --all -- --check
cargo test --workspace
trunk build --release
```

The project has deterministic unit tests for its first movement calculations and Bevy state setup.

## Repository documentation

- [Project specification](SPEC.md)
- [Capability map](CAPABILITY_MAP.md)
- [Implementation plan](tasks/plan.md)
- [Implementation tasks](tasks/todo.md)

## Known limitations

- This is a vertical slice. Five course configurations are playable, but they are tuning layouts rather than finished levels.
- Collectibles, checkpoints, scoring, title, pause and results UI exist; audio, authored art, particles and landing/pickup feedback do not.
- `GameSettings` exists in the data model, but there is no settings UI yet.
- Gameplay has been exercised on the development machine only. Real screenshots and the public browser deployment are not yet verified.

## License

The repository is licensed under the Apache License 2.0. See [LICENSE](LICENSE).
