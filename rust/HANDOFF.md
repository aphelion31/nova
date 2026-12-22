# Nova Port Handoff

- **Release**: `v1.1.1` (`master`), active `develop` (`NVA-006` upstream `jitsi-meet 792da15..013d64c` sync, `NVA-007` upstream `013d64c..065732e` native video frame processor sync)
- **Plan & Status**: [MAP.md](MAP.md) | **ADRs**: [DECISIONS.md](DECISIONS.md) | **Terms**: [GLOSSARY.md](GLOSSARY.md)
- **Completed**: Full Jitsi Meet rewrite into Nova (`crates/nova-core` UniFFI + `crates/nova-server` Axum/`str0m` SFU/SQLite/Argon2id/JWT/`external_api.js` + `web/` Jitsi-aligned React Router 8 PWA w/ Prejoin/Settings 5s Audio Test, persisted audio processing prefs, per-participant local volume + "Mute for me", CC, YouTube `/live/` Shared Video, File Sharing, Chat Search/Replies, AV Moderation, Follow-Me, Mute Everyone, End Conference, Post-Call Feedback, Visitor mode + PiP-safe `JoinMeetingDialog` + `Raise hand` visitor promotion workflow & iframe API + `mobile/` native SwiftUI & Kotlin Compose apps via UniFFI w/ Android BLE Audio `TYPE_BLE_HEADSET` & `NovaVideoFrameProcessorRegistry` (`nativeVideoEffect`) + Docker/nginx + E2E/benchmark/REA audit + updated brand assets, 8 retina screenshots & demo MP4/GIF).
- **Last Verified**:
  - `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked` (`16/16` unit tests passing: `10` `nova-core`, `6` `nova-server`)
  - `(cd web && bun run typecheck && bun run build)`
  - `./mobile/scripts/generate-bindings.sh` + `(cd mobile/ios && swift build)` (`Build complete!`)
  - `tools/smoke.sh`, 2-peer + Visitor WebRTC SFU `node tools/e2e.mjs` (ICE connected + decoded remote video + chat + polls + files + settings + whiteboard + live E2EE + Visitor `JoinMeetingDialog`/PiP + Raise-hand -> Approve visitor promotion + `/external_api.js` + 8 retina screenshots + 0 errors), `./scripts/build-demo-media.sh`, `tools/bench.sh ../jitsi-meet`, and REA artifact inspection (`docs/REA-AUDIT.md`).
- **Next**: Merge `NVA-007` into `develop` and cut next release when requested.
