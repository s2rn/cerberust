<p align="center">
  <img src="src/logo.jpg" width="140" alt="cerberus-cli logo">
</p>

<h1 align="center">CERBERUS</h1>
<p align="center"><sub>Terminal toolkit for web, framework, and network reconnaissance — written in Rust.</sub></p>

<p align="center">
  <a href="https://crates.io/crates/cerberus-cli">crates.io</a> ·
  <a href="https://github.com/s2rn/rust-cerberus-cli/pkgs/container/cerberus-cli">Docker image</a> ·
  <a href=".github/SECURITY.md">Security policy</a> ·
  <a href="LICENSE">License</a>
</p>

<p align="center">
  <img src="assets/screenshot.png" alt="cerberus-cli terminal screenshot" width="720">
</p>

<p align="center">
  <b>Performed &amp; tested at <a href="https://itsecsummit.events/">ITSEC</a> 2025, Jakarta</b><br>
  <sub>자카르타에서 개최된 2025년 정보 보안 서밋 행사에서 수행 및 테스트 완료</sub>
</p>

---

cerberus-cli is a full-screen terminal application built on [crossterm](https://docs.rs/crossterm): a home menu routes into a dedicated screen per toolset instead of a flag-per-feature CLI, so the whole thing stays usable with just arrow keys, `Enter`, and a couple of letter shortcuts. It's a single static-ish executable with no bundled runtime beyond glibc — `ldd` on the release binary shows only `libc`, `libgcc_s`, and the loader — which is why both the crates.io install and the Docker image stay well under a megabyte.

## Quick start

```bash
# install from crates.io
cargo install cerberus-cli

# or run the container image
docker run --rm -it ghcr.io/s2rn/cerberus-cli:v0.1.10

# or build from source
git clone https://github.com/s2rn/rust-cerberus-cli.git
cd rust-cerberus-cli
cargo run --release --locked
```

Once it's running: arrow keys or your mouse move the selection, `Enter` opens the highlighted screen, `h` jumps back to the home menu from anywhere, `s` opens settings, and `q` quits.

## Capabilities

### 지원 플랫폼 — supported platforms

| Platform | Status |
|---|:---:|
| 리눅스 (Linux) | ✅ |
| 맥OS (macOS) | ✅ |
| 윈도우 (Windows) | ⬜ |

### 웹 애플리케이션 스캐너 — web application scanner

| 기능 | Status |
|---|:---:|
| 실제 사용자와 유사한 동작 구현 | ✅ |
| 페이지 주소 매핑 및 추적 | ✅ |
| 외부 종속 주소 매핑 | ✅ |
| 웹 애플리케이션 소스 매핑 | ✅ |
| 웹 API 탐색 | ✅ |
| 기술 스택 탐지 | ✅ |
| 웹 관리자 페이지 후보 탐색 | ✅ |
| 마인드맵 결과 출력 | ✅ |
| JSON 결과 출력 | ✅ |
| NMAP 네트워크 탐색 | ✅ |
| LRVL 탐색기 | ✅ |
| RCT 스캐너 | ✅ |
| JSP 스캐너 | ✅ |
| ASP 스캐너 | ✅ |

### 로컬 네트워크 스캐너 — local network scanner

| 기능 | Status |
|---|:---:|
| ARP 스푸핑 | ✅ |
| 로컬 장치 대량 탐색 | ⬜ |

## How it works

The TUI is a small state machine rather than one monolithic draw loop — every screen draws itself and hands back a `Transition`, and `route.rs` just matches on it:

| Module | Role |
|---|---|
| [`src/route.rs`](src/route.rs) | The `Page` enum and `Transition` type every screen returns; `run_app` matches on the current page and calls its handler. |
| [`src/pages/home.rs`](src/pages/home.rs), [`home_events.rs`](src/pages/home_events.rs) | The landing menu, its key/mouse handling, and the placeholder screen shown for tools that aren't wired up yet. |
| [`src/pages/settings.rs`](src/pages/settings.rs) and friends | The settings screen, its submenu type, and its own event loop. |
| [`src/pages/geoip/`](src/pages/geoip) | The Geo IP screen, split into drawing (`page.rs`) and event handling (`mod.rs`). |
| [`src/elements/ui_oversize.rs`](src/elements/ui_oversize.rs) | Pins the terminal to an 80×43 window before a screen draws. |

Adding a new screen means adding a `Page` variant, a handler that returns a `Transition`, and one more arm in the `match` inside `route.rs` — the pattern every existing screen already follows.

## Building from source

```bash
git clone https://github.com/s2rn/rust-cerberus-cli.git
cd rust-cerberus-cli

cargo build --release --locked   # binary lands at target/release/cerberus-cli
cargo test --locked
```

[`Dockerfile`](Dockerfile) builds the same binary in two stages: a `rust:latest` stage compiles it, and only the resulting executable is copied into a `debian:bookworm-slim` runtime image, so the shipped container carries no compiler or source tree.

```bash
docker build -t cerberus-cli .
docker run --rm -it cerberus-cli
```

## Contributing & security

Found a bug or want to add a screen? [CONTRIBUTING.md](.github/CONTRIBUTING.md) covers the fork/branch/PR flow and the code conventions this repo follows.

Found a vulnerability? Please don't open a public issue for it — [SECURITY.md](.github/SECURITY.md) explains how to report it privately through GitHub.

## License

[MIT](LICENSE).
