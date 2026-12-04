# Capability Map: ROLL RIOT - Momentum Mayhem

| Module id | Responsibility | Depends on |
|---|---|---|
| foundation | Rust/Bevy/WASM project setup, game states, shared settings, and repository tooling | - |
| core-movement | Momentum ball physics, input, rotation, jumping, braking, boosts, tricks, and recovery | foundation |
| vertical-slice | One complete tutorial level with course geometry, collectibles, checkpoints, scoring, goal, camera, and UI flow | core-movement |
| world-content | Additional meaningful levels, alternate routes, moving hazards, and first-world visual composition | vertical-slice |
| presentation-audio | Coherent art direction, licensed/original assets, particles, feedback, audio, and final UI polish | world-content |
| browser-release | Native/WASM builds, asset loading, browser setup, performance, deployment, and verification | presentation-audio |
| repository-release | README, licensing, screenshots/video where available, CI, known limitations, and public release | browser-release |

Build order: foundation -> core-movement -> vertical-slice -> world-content -> presentation-audio -> browser-release -> repository-release
