<p align="center">
<img style="height:100%; width: 512px;" src="src/logo.jpg"/></br>
<span style="font-size:32px;">C E R B E R U S</span>
</p>

<p align="center">
<img src="assets/screenshot.png" alt="cerberus-cli terminal screenshot" width="720"/>
</p>

<p align="center">
PERFORMED & TESTED IN <a href="https://itsecsummit.events/" target="_blank">ITSEC</a> 2025 EVENT JAKARTA
</p>

<p align="center">
자카르타에서 개최된 2025년 정보 보안 서밋 행사에서 수행 및 테스트 완료
</p>

---

## Quick start

```bash
# install from crates.io
cargo install cerberus-cli

# or run the container image
docker run --rm -it ghcr.io/s2rn/cerberus-cli:v0.1.10

# or build from source
git clone https://github.com/s2rn/rust-cerberus-cli.git
cd rust-cerberus-cli
cargo run --release
```

---

### 지원 플랫폼

* [x] 리눅스
* [x] 맥OS
* [ ] 윈도우

### 웹 애플리케이션 스캐너

* [x] 실제 사용자와 유사한 동작 구현
* [x] 페이지 주소 매핑 및 추적
* [x] 외부 종속 주소 매핑
* [x] 웹 애플리케이션 소스 매핑
* [x] 웹 API 탐색
* [x] 기술 스택 탐지
* [x] 웹 관리자 페이지 후보 탐색
* [x] 마인드맵 결과 출력
* [x] JSON 결과 출력
* [x] NMAP 네트워크 탐색
* [x] LRVL 탐색기
* [x] RCT 스캐너
* [x] JSP 스캐너
* [x] ASP 스캐너

### 로컬 네트워크 스캐너

* [x] ARP 스푸핑
* [ ] 로컬 장치 대량 탐색
---
