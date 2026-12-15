<p align="center">
  <img src="src/logo.jpg" width="140" alt="cerberus-cli logo">
</p>

<h1 align="center">CERBERUS</h1>
<p align="center"><sub>Terminal toolkit for web, framework, and network reconnaissance — written in Rust.</sub></p>

<p align="center">
  <a href="https://crates.io/crates/cerberus-cli"><img src="https://img.shields.io/crates/v/cerberus-cli.svg" alt="Crates.io"></a>
  <a href="LICENSE"><img src="https://img.shields.io/crates/l/cerberus-cli.svg" alt="License"></a>
  <a href="https://github.com/s2rn/rust-cerberus-cli/pkgs/container/cerberus-cli"><img src="https://img.shields.io/badge/ghcr.io-cerberus--cli-2496ED?logo=docker&logoColor=white" alt="Docker image"></a>
  <a href="https://github.com/s2rn/rust-cerberus-cli/actions/workflows/rust.yml"><img src="https://github.com/s2rn/rust-cerberus-cli/actions/workflows/rust.yml/badge.svg" alt="Rust CI"></a>
</p>

<p align="center">
  <img src="assets/screenshot.png" alt="cerberus-cli terminal screenshot" width="720">
</p>

<p align="center">
  <b>Performed &amp; tested at <a href="https://itsecsummit.events/">ITSEC</a> 2025, Jakarta</b><br>
  <sub>자카르타에서 개최된 2025년 정보 보안 서밋 행사에서 수행 및 테스트 완료</sub>
</p>

---

cerberus-cli is a full-screen terminal application built on [crossterm](https://docs.rs/crossterm) — arrow keys and `Enter` move between screens instead of flags per feature. The release binary links against glibc only and stays under a megabyte.

## QUICK START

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

Arrow keys or mouse to move, `Enter` to open a screen, `h` back to home, `s` for settings, `q` to quit.

## CAPABILITIES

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

Each screen draws itself and hands back a `Transition` to [`route.rs`](src/route.rs), which decides what runs next. Adding a screen means adding a `Page` variant and one match arm — see [`src/pages/geoip/`](src/pages/geoip) for the pattern every screen follows.

## BUILDING FROM SOURCE

```bash
git clone https://github.com/s2rn/rust-cerberus-cli.git
cd rust-cerberus-cli
cargo build --release --locked
cargo test --locked
```

```bash
docker build -t cerberus-cli .
docker run --rm -it cerberus-cli
```

## CONTRIBUTING & SECURITY

Bug or a new screen: [CONTRIBUTING.md](.github/CONTRIBUTING.md).
Found a vulnerability: [SECURITY.md](.github/SECURITY.md) — please don't open a public issue for it.

## LICENSE

[MIT](LICENSE).
