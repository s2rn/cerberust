<p align="center">
  <img src="src/logo.jpg" width="140" alt="CERBERUS-CLI logo">
</p>

<h2 align="center">CERBERUS-CLI</h2>
<p align="center">
  <sub>TERMINAL TOOLKIT FOR WEB, FRAMEWORK, AND NETWORK RECONNAISSANCE — WRITTEN IN RUST</sub><br>
  <sub>웹, 프레임워크, 네트워크 정찰을 위한 터미널 툴킷 — Rust로 작성</sub>
</p>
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

<img align="right" src="assets/screenshot.png" width="360" alt="CERBERUS-CLI terminal screenshot" title="FIGURE 1 — THE HOME MENU">

<sub>그림 1 — 80×43 터미널 창에 표시된 홈 메뉴입니다. 청록색 항목이 현재 선택된 화면입니다.<br>FIGURE 1 — THE HOME MENU, RENDERED INSIDE AN 80×43 TERMINAL WINDOW. THE CYAN ENTRY IS THE CURRENTLY SELECTED SCREEN.</sub>

대부분의 커맨드라인 보안 도구는 하위 명령어를 평평하게 나열하고 기능마다 플래그를 하나씩 두는 방식으로 구성되어 있어서, 릴리스가 거듭될수록 길어지는 `--help` 페이지로만 기능을 확인할 수 있습니다. CERBERUS-CLI는 다른 접근 방식을 택했습니다. [crossterm](https://docs.rs/crossterm) 터미널 제어 크레이트 위에 구축된 전체 화면 터미널 애플리케이션으로, 모든 기능이 외워 둔 인자가 아니라 홈 메뉴를 통해 진입하는 전용 화면 뒤에 놓여 있습니다. 사용자가 프로그램을 열면 짧은 ASCII 배너와 사용 가능한 도구 목록이 나타나고, 방향키, 마우스, 또는 몇 가지 한 글자 단축키로 화면을 이동합니다. 오래된 BIOS 설정 유틸리티나 터미널 기반 시스템 모니터를 조작하는 것과 매우 비슷한 방식입니다.

Most command-line security tooling is organized as a flat list of subcommands, one flag per capability, discoverable only through a `--help` page that grows longer with every release. CERBERUS-CLI takes a different approach: it presents itself as a full-screen terminal application, built on top of the [crossterm](https://docs.rs/crossterm) terminal-manipulation crate, in which every capability lives behind a dedicated screen reached through a home menu rather than through a remembered argument. The operator opens the program, is greeted by a short ASCII banner and a list of available tools, and moves through the interface with the arrow keys, the mouse, or a small set of single-letter shortcuts, in much the same way one would navigate an old BIOS setup utility or a terminal-based system monitor.

이러한 상호작용 방식은 일반적인 인자 파싱 CLI 대신 두 가지 이유로 의도적으로 선택되었습니다. 첫째, 메뉴 기반 인터페이스는 사용 가능한 도구 목록이 스스로 문서 역할을 하도록 만듭니다. 프로그램이 현재 할 수 있는 모든 일이 사용자 앞의 화면에 이미 나열되어 있으므로 외워 둘 것이 없습니다. 둘째, 내부 구조가 협의가 아니라 추가를 통해 확장될 수 있습니다. 새 기능은 자체 그리기 및 이벤트 처리 로직을 가진 새 화면으로 도입되며, 프로젝트의 다른 모든 기능이 공유하는 끝없이 늘어나는 플래그 네임스페이스와 조율할 필요가 없습니다.

This interaction model was deliberately chosen over a conventional argument-parsing CLI for two reasons. First, a menu-driven interface keeps the set of available tools self-documenting: nothing has to be memorized, because everything the program can currently do is already listed on the screen in front of the operator. Second, it leaves the underlying architecture free to grow by addition rather than by negotiation — a new capability is introduced as a new screen with its own drawing and event-handling logic, without having to be reconciled against an ever-expanding flag namespace shared by every other feature in the project.

이 프로젝트는 자카르타에서 열린 ITSEC 2025 서밋에서 이 형태 그대로 운영되었으며, 독립된 단위 테스트에서만이 아니라 실제 현장에서 사용되고 검토되었습니다. 현재 배포되는 바이너리는 바로 그 코드베이스의 직접적인 연속입니다. 의존성이 가벼운 단일 실행 파일이며, crates.io의 크레이트와 GitHub Container Registry의 컨테이너 이미지로 함께 배포되고, 새 버전 태그가 푸시될 때마다 릴리스 파이프라인이 두 결과물을 자동으로 빌드, 테스트, 게시합니다.

The project was exercised in this form at the ITSEC 2025 summit held in Jakarta, where it was used and reviewed in a live setting rather than only in isolated unit tests. The binary that ships today is the direct continuation of that same codebase: a single, dependency-light executable, distributed both as a crate on crates.io and as a container image on the GitHub Container Registry, with its release pipeline wired to build, test, and publish both artifacts automatically whenever a new version tag is pushed.

---

## 빠른 시작 / QUICK START

CERBERUS-CLI를 설치하는 방법은 동등한 세 가지가 있으며, 어느 쪽을 고를지는 대부분 바이너리가 최종적으로 어디에 놓여야 하는지에 달려 있습니다. 이미 Rust 툴체인이 있는 워크스테이션에서는 crates.io를 통한 설치가 기본 선택으로 적합하고, 컴파일러를 아예 두지 않아야 하는 머신에서는 컨테이너 이미지를 가져오는 편이 낫습니다. 실행하기 전에 코드를 읽고, 수정하고, 감사하려는 경우에는 소스에서 직접 빌드하는 것이 유일한 방법입니다.

There are three equivalent ways to obtain a working copy of CERBERUS-CLI, and the choice between them is mostly a matter of where the binary needs to end up. Installing through crates.io is the right default for a workstation that already has a Rust toolchain; pulling the container image is preferable on a machine that should not carry a compiler at all; building from source is the only option if the intent is to read, modify, or audit the code before running it.

```bash
# crates.io에서 설치 — 로컬에서 컴파일하며 Rust 툴체인이 필요합니다
# Install from crates.io — compiles locally, requires a Rust toolchain
cargo install cerberus-cli

# 또는 게시된 컨테이너 이미지를 실행 — 툴체인이 필요 없습니다
# Or run the published container image — no toolchain required
docker run --rm -it ghcr.io/s2rn/cerberus-cli:v0.1.10

# 또는 소스에서 빌드 — 코드를 읽거나, 감사하거나, 수정할 때 사용합니다
# Or build from source — for reading, auditing, or modifying the code
git clone https://github.com/s2rn/rust-cerberus-cli.git
cd rust-cerberus-cli
cargo run --release --locked
```

인터페이스가 화면에 나타나면 방향키와 마우스로 선택 항목을 옮기고, `Enter`로 강조된 화면을 열며, `h`로 어느 화면에서든 홈 메뉴로 돌아가고, `s`로 설정을 열고, `q`로 프로그램을 정상적으로 종료합니다.

Once the interface is on screen: the arrow keys and the mouse move the selection, `Enter` opens whichever screen is highlighted, `h` returns to the home menu from any screen, `s` opens settings, and `q` exits the program cleanly.

## 기능 / CAPABILITIES

아래 체크리스트는 화면별로 툴킷의 각 영역이 무엇을 다루도록 되어 있는지 추적합니다. 항목은 플랫폼 지원 여부와, 프로젝트의 두 축인 웹 애플리케이션 정찰 및 로컬 네트워크 점검 도구 세트로 구분됩니다.

The checklists below track, screen by screen, what each area of the toolkit is meant to cover. Entries are organized by platform support and by the two toolsets the project is built around: web application reconnaissance and local network inspection.

### 지원 플랫폼 / Supported platforms

- [x] 리눅스 / Linux
- [x] 맥OS / macOS
- [ ] 윈도우 / Windows

### 웹 애플리케이션 스캐너 / Web application scanner

- [x] 실제 사용자와 유사한 동작 구현 / Realistic user-like behavior
- [x] 페이지 주소 매핑 및 추적 / Page URL mapping and tracking
- [x] 외부 종속 주소 매핑 / External dependency URL mapping
- [x] 웹 애플리케이션 소스 매핑 / Web application source mapping
- [x] 웹 API 탐색 / Web API discovery
- [x] 기술 스택 탐지 / Technology stack detection
- [x] 웹 관리자 페이지 후보 탐색 / Admin panel candidate discovery
- [x] 마인드맵 결과 출력 / Mind map output
- [x] JSON 결과 출력 / JSON output
- [x] Nmap 네트워크 탐색 / Nmap network discovery
- [x] LRVL 탐색기 / LRVL explorer
- [x] RCT 스캐너 / RCT scanner
- [x] JSP 스캐너 / JSP scanner
- [x] ASP 스캐너 / ASP scanner

### 로컬 네트워크 스캐너 / Local network scanner

- [x] ARP 스푸핑 / ARP spoofing
- [ ] 로컬 장치 대량 탐색 / Bulk local device discovery

## 동작 원리 / HOW IT WORKS

내부적으로 이 인터페이스는 하나의 거대한 렌더링 루프가 아니라 작은 상태 머신으로 구현되어 있습니다. 각 화면은 터미널을 점유하는 동안 자신을 그리고, 받은 키보드와 마우스 이벤트를 해석하는 일만 담당합니다. 작업이 끝나면 표시할 다음 화면을 지정하는 `To(Page)` 또는 프로그램을 종료하는 `Quit` 중 하나인 `Transition` 값을 반환하고, [`route.rs`](src/route.rs)에 정의된 단일 디스패처에 제어권을 넘깁니다. 디스패처는 현재 `Page` variant를 매칭해 해당 핸들러를 호출하는 일만 하므로, 애플리케이션 전체의 제어 흐름이 여러 조건문에 흩어지지 않고 하나의 짧은 함수 안에서 드러납니다.

Internally, the interface is implemented as a small state machine rather than as one large rendering loop. Every screen is responsible only for drawing itself and for interpreting the keyboard and mouse events it receives while it holds the terminal; when it is finished, it returns a `Transition` value — either `To(Page)`, naming the next screen to display, or `Quit`, ending the program — and hands control back to a single dispatcher defined in [`route.rs`](src/route.rs). That dispatcher does nothing more than match on the current `Page` variant and call the corresponding handler, which keeps the control flow of the whole application visible in one short function rather than scattered across conditionals.

따라서 툴킷을 확장하는 방식은 고정된 기계적 패턴을 따릅니다. `route.rs`의 enum에 새 `Page` variant를 추가하고, 새 화면을 그리며 사용자가 작업을 마치면 `Transition`을 반환하는 핸들러 함수를 작성한 뒤, 디스패처의 match 식에 arm을 하나 더해 둘을 연결합니다. 그리기 로직은 [`src/pages/geoip/page.rs`](src/pages/geoip/page.rs), 이벤트 처리는 [`src/pages/geoip/mod.rs`](src/pages/geoip/mod.rs)로 나뉜 GeoIP 화면이 이 패턴의 가장 분명한 기존 예시이며, 새 화면이 따라야 할 기준입니다.

Extending the toolkit therefore follows a fixed, mechanical pattern: a new `Page` variant is added to the enum in `route.rs`, a handler function is written that draws the new screen and returns a `Transition` once the operator is done with it, and one additional arm is added to the dispatcher's match expression to wire the two together. The GeoIP screen, split between drawing logic in [`src/pages/geoip/page.rs`](src/pages/geoip/page.rs) and event handling in [`src/pages/geoip/mod.rs`](src/pages/geoip/mod.rs), is the clearest existing example of this pattern and the one new screens are expected to follow.

## 소스에서 빌드하기 / BUILDING FROM SOURCE

```bash
git clone https://github.com/s2rn/rust-cerberus-cli.git
cd rust-cerberus-cli
cargo build --release --locked
cargo test --locked
```

커밋된 `Cargo.lock`은 모든 의존성을 프로젝트가 마지막으로 검증된 정확한 버전에 고정하므로, `--locked`를 사용하면 로컬 빌드와 CI에서 생성된 빌드를 동일한 입력으로부터 재현할 수 있습니다. [`Dockerfile`](Dockerfile)은 같은 아이디어를 컨테이너 이미지에 적용합니다. `rust:latest` 기반의 첫 번째 단계에서 동일하게 고정된 의존성 집합으로 바이너리를 컴파일하고, 컴파일러도 소스 트리도 빌드 캐시도 아닌 결과 실행 파일만 훨씬 작은 두 번째 `debian:bookworm-slim` 단계로 복사하며, 실제로 배포되는 것은 이 두 번째 단계입니다.

The committed `Cargo.lock` pins every dependency to the exact version the project was last verified against, so `--locked` is what makes a local build and the one produced in CI reproducible from the same inputs. The [`Dockerfile`](Dockerfile) applies the same idea to the container image: a first stage based on `rust:latest` compiles the binary with that same locked dependency set, and only the resulting executable — not the compiler, not the source tree, not the build cache — is copied into a second, much smaller `debian:bookworm-slim` stage that is what actually ships.

```bash
docker build -t cerberus-cli .
docker run --rm -it cerberus-cli
```

---
