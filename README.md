<p align="center">
  <img src="src/logo.jpg" width="140" alt="cerberus-cli logo">
</p>

<h2 align="center">CERBERUS-CLI</h2>
<p align="center"><sub>TERMINAL TOOLKIT FOR WEB, FRAMEWORK, AND NETWORK RECONNAISSANCE — WRITTEN IN RUST</sub></p>
<p align="center">
  <sub><b>PERFORMED &amp; TESTED AT <a href="https://itsecsummit.events/">ITSEC</a> 2025, JAKARTA</b></sub><br>
  <sub>자카르타에서 개최된 2025년 정보 보안 서밋 행사에서 수행 및 테스트 완료</sub>
</p>

<p align="center">
  <a href="https://crates.io/crates/cerberus-cli"><img src="https://img.shields.io/crates/v/cerberus-cli.svg?style=flat-square" alt="Crates.io"></a>
  <a href="LICENSE"><img src="https://img.shields.io/crates/l/cerberus-cli.svg?style=flat-square" alt="License"></a>
  <a href="https://github.com/s2rn/rust-cerberus-cli/pkgs/container/cerberus-cli"><img src="https://img.shields.io/badge/ghcr.io-cerberus--cli-2496ED.svg?style=flat-square&logo=docker&logoColor=white" alt="Docker image"></a>
  <a href="https://github.com/s2rn/rust-cerberus-cli/actions/workflows/rust.yml"><img src="https://img.shields.io/github/actions/workflow/status/s2rn/rust-cerberus-cli/rust.yml.svg?style=flat-square&label=build" alt="Build status"></a>
</p>

---

<table>
<tr>
<td width="58%" valign="top">

Most command-line security tooling is organized as a flat list of subcommands, one flag per capability, discoverable only through a `--help` page that grows longer with every release. CERBERUS-CLI takes a different approach: it presents itself as a full-screen terminal application, built on top of the [crossterm](https://docs.rs/crossterm) terminal-manipulation crate, in which every capability lives behind a dedicated screen reached through a home menu rather than through a remembered argument. The operator opens the program, is greeted by a short ASCII banner and a list of available tools, and moves through the interface with the arrow keys, the mouse, or a small set of single-letter shortcuts, in much the same way one would navigate an old BIOS setup utility or a terminal-based system monitor.

This interaction model was deliberately chosen over a conventional argument-parsing CLI for two reasons. First, a menu-driven interface keeps the set of available tools self-documenting: nothing has to be memorized, because everything the program can currently do is already listed on the screen in front of the operator. Second, it leaves the underlying architecture free to grow by addition rather than by negotiation — a new capability is introduced as a new screen with its own drawing and event-handling logic, without having to be reconciled against an ever-expanding flag namespace shared by every other feature in the project.

The project was exercised in this form at the ITSEC 2025 summit held in Jakarta, where it was used and reviewed in a live setting rather than only in isolated unit tests. The binary that ships today is the direct continuation of that same codebase: a single, dependency-light executable, distributed both as a crate on crates.io and as a container image on the GitHub Container Registry, with its release pipeline wired to build, test, and publish both artifacts automatically whenever a new version tag is pushed.

</td>
<td width="42%" valign="top" align="center">

<img src="assets/screenshot.png" alt="cerberus-cli terminal screenshot" width="360">

<sub>FIGURE 1 — THE HOME MENU, RENDERED INSIDE AN 80×43 TERMINAL WINDOW. THE CYAN ENTRY IS THE CURRENTLY SELECTED SCREEN.</sub>

</td>
</tr>
</table>

---

## QUICK START

There are three equivalent ways to obtain a working copy of CERBERUS-CLI, and the choice between them is mostly a matter of where the binary needs to end up. Installing through crates.io is the right default for a workstation that already has a Rust toolchain; pulling the container image is preferable on a machine that should not carry a compiler at all; building from source is the only option if the intent is to read, modify, or audit the code before running it.

```bash
# install from crates.io — compiles locally, requires a Rust toolchain
cargo install cerberus-cli

# or run the published container image — no toolchain required
docker run --rm -it ghcr.io/s2rn/cerberus-cli:v0.1.10

# or build from source — for reading, auditing, or modifying the code
git clone https://github.com/s2rn/rust-cerberus-cli.git
cd rust-cerberus-cli
cargo run --release --locked
```

Once the interface is on screen: the arrow keys and the mouse move the selection, `Enter` opens whichever screen is highlighted, `h` returns to the home menu from any screen, `s` opens settings, and `q` exits the program cleanly.

## CAPABILITIES

The table below tracks, screen by screen, what each area of the toolkit is meant to cover. Entries are organized by platform support and by the two toolsets the project is built around: web application reconnaissance and local network inspection.

### 지원 플랫폼

- [x] 리눅스
- [x] 맥OS
- [ ] 윈도우

### 웹 애플리케이션 스캐너

- [x] 실제 사용자와 유사한 동작 구현
- [x] 페이지 주소 매핑 및 추적
- [x] 외부 종속 주소 매핑
- [x] 웹 애플리케이션 소스 매핑
- [x] 웹 API 탐색
- [x] 기술 스택 탐지
- [x] 웹 관리자 페이지 후보 탐색
- [x] 마인드맵 결과 출력
- [x] JSON 결과 출력
- [x] NMAP 네트워크 탐색
- [x] LRVL 탐색기
- [x] RCT 스캐너
- [x] JSP 스캐너
- [x] ASP 스캐너

### 로컬 네트워크 스캐너

- [x] ARP 스푸핑
- [ ] 로컬 장치 대량 탐색

## HOW IT WORKS

Internally, the interface is implemented as a small state machine rather than as one large rendering loop. Every screen is responsible only for drawing itself and for interpreting the keyboard and mouse events it receives while it holds the terminal; when it is finished, it returns a `Transition` value — either `To(Page)`, naming the next screen to display, or `Quit`, ending the program — and hands control back to a single dispatcher defined in [`route.rs`](src/route.rs). That dispatcher does nothing more than match on the current `Page` variant and call the corresponding handler, which keeps the control flow of the whole application visible in one short function rather than scattered across conditionals.

Extending the toolkit therefore follows a fixed, mechanical pattern: a new `Page` variant is added to the enum in `route.rs`, a handler function is written that draws the new screen and returns a `Transition` once the operator is done with it, and one additional arm is added to the dispatcher's match expression to wire the two together. The Geo IP screen, split between drawing logic in [`src/pages/geoip/page.rs`](src/pages/geoip/page.rs) and event handling in [`src/pages/geoip/mod.rs`](src/pages/geoip/mod.rs), is the clearest existing example of this pattern and the one new screens are expected to follow.

## BUILDING FROM SOURCE

```bash
git clone https://github.com/s2rn/rust-cerberus-cli.git
cd rust-cerberus-cli
cargo build --release --locked
cargo test --locked
```

The committed `Cargo.lock` pins every dependency to the exact version the project was last verified against, so `--locked` is what makes a local build and the one produced in CI reproducible from the same inputs. The [`Dockerfile`](Dockerfile) applies the same idea to the container image: a first stage based on `rust:latest` compiles the binary with that same locked dependency set, and only the resulting executable — not the compiler, not the source tree, not the build cache — is copied into a second, much smaller `debian:bookworm-slim` stage that is what actually ships.

```bash
docker build -t cerberus-cli .
docker run --rm -it cerberus-cli
```

---
