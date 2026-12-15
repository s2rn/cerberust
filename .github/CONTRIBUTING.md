# CONTRIBUTING GUIDE / 기여 가이드

<p align="center"><sub>HOW TO PROPOSE, BUILD, AND SUBMIT A CHANGE TO CERBERUS-CLI</sub></p>

---

## 한국어

cerberus-cli는 작은 프로젝트이지만, 화면이 하나씩 늘어날 때마다 코드의 구조가 그대로 유지되어야 나중에 다른 사람이 읽어도 이해할 수 있습니다. 이 문서는 포크부터 풀 리퀘스트 제출까지의 절차와, 그 과정에서 지켜야 할 규칙을 정리한 것입니다. 규칙 하나하나는 그 자체가 목적이 아니라, 몇 달 뒤에 다시 이 코드를 열어볼 사람(그게 유지관리자 자신일 수도 있습니다)이 맥락을 다시 추측하지 않도록 돕기 위한 장치입니다.

### 시작하기

1. 저장소를 본인 계정으로 포크합니다.
2. 포크한 저장소를 클론하고, 변경 사항을 담을 기능 브랜치를 만듭니다. 브랜치를 나누는 이유는 간단합니다 — `main`이 항상 빌드 가능한 상태를 유지해야, 다른 기여자가 그 시점의 코드를 기준으로 작업을 시작할 수 있기 때문입니다.

   ```bash
   git clone https://github.com/<your-username>/rust-cerberus-cli.git
   cd rust-cerberus-cli
   git checkout -b feature/my-change
   ```

3. 코드를 수정하기 전에, 지금 상태에서 빌드와 테스트가 정상적으로 통과하는지 먼저 확인합니다. 이렇게 하면 나중에 오류가 발생했을 때, 그것이 본인이 만든 변경 때문인지 아니면 원래부터 있던 문제인지 바로 구분할 수 있습니다.

   ```bash
   cargo build --release --locked
   cargo test --locked
   ```

4. 작업을 마쳤으면 변경 사항을 커밋하고, 포크한 저장소로 푸시합니다.

   ```bash
   git add -A
   git commit -m "fix: GeoIP 화면 입력 처리 버그 수정"
   git push origin feature/my-change
   ```

5. 원본 저장소(`s2rn/rust-cerberus-cli`)의 `main` 브랜치를 대상으로 풀 리퀘스트를 열고, 무엇을 왜 바꿨는지 간단히 설명합니다. 재현 가능한 버그라면 재현 절차를, 새 화면이라면 어떤 상황에서 쓰이는지를 적어 주시면 검토가 훨씬 빨라집니다.

### 기여할 수 있는 영역

| 영역 | 예시 |
|---|---|
| 버그 수정 | 잘못된 화면 전환, 패닉, 표시 깨짐, 키 입력이 무시되는 경우 |
| 기능 추가 | 새로운 화면(`Page` variant)이나 스캐너 모듈 |
| 문서 | 이 문서, README, SECURITY.md, 코드 내 설명 보완 |
| 구조 개선 | 모듈 분리, 중복 제거, 네이밍 정리, 죽은 코드 제거 |
| 성능 | 불필요한 할당·의존성 제거, 렌더링 경로 최적화 |

### 코드 작성 규칙

* 커밋하기 전에 `cargo build --release`와 `cargo test`가 경고 없이 통과해야 합니다. 경고를 그대로 남겨 두면, 다음 사람이 새로 생긴 경고와 자신이 만든 경고를 구분할 수 없게 됩니다.
* 변수·함수 이름은 역할이 드러나도록 짓습니다 (`draw_*`는 화면을 그리는 함수, `handle_*_events`는 입력을 처리하는 함수) — 이 프로젝트에서는 이름만 보고도 그 함수가 그리기를 하는지 입력 처리를 하는지 알 수 있어야 합니다.
* 새 화면을 추가할 때는 기존 화면(`src/pages/geoip/`)의 구조 — 그리기(`page.rs`)와 이벤트 처리(`mod.rs`)를 분리하는 방식 — 를 그대로 따릅니다. 구조를 통일해 두면, 한 화면의 동작을 이해한 사람이 다른 화면도 바로 읽을 수 있습니다.
* 더 이상 쓰이지 않는 코드(주석 처리된 블록, 어디서도 호출되지 않는 함수)는 남겨두지 말고 지웁니다. "나중에 다시 쓸 수도 있으니" 남겨둔 코드는 대개 그대로 방치되어 다음 사람을 혼란스럽게 만듭니다.
* 의존성을 새로 추가하기 전에 표준 라이브러리나 이미 사용 중인 크레이트로 해결할 수 있는지 먼저 확인합니다. 의존성 하나가 늘어날 때마다 빌드 시간과 공급망 위험이 함께 늘어납니다.
* API 키, 토큰, 비밀번호, 개인정보 등 민감한 정보는 커밋에 절대 포함하지 않습니다.

### 커밋 메시지

아래 접두사를 사용하면, 변경 이력만 훑어봐도 무엇이 바뀌었는지 짐작할 수 있습니다.

| 접두사 | 의미 |
|---|---|
| `fix:` | 버그 수정 |
| `feat:` | 새 기능·화면 추가 |
| `docs:` | 문서만 변경 |
| `refactor:` | 동작은 그대로, 구조만 개선 |
| `perf:` | 성능 개선 |
| `chore:` | 의존성·CI·빌드 설정 변경 |

### 큰 변경을 제안하기 전에

프로젝트 전체 구조에 영향을 주는 변경 — 새 의존성 도입, 모듈 재배치, CI 파이프라인 변경 — 은 먼저 이슈를 열어 논의해 주세요. 머지된 뒤에 방향을 되돌리는 것보다, 코드를 쓰기 전에 방향을 맞추는 쪽이 작성자와 검토자 모두의 시간을 아낄 수 있습니다.

### 보안 문제는 여기서 다루지 않습니다

취약점이나 보안 관련 문제를 발견했다면, 이 문서의 절차 대신 [SECURITY.md](SECURITY.md)에 설명된 비공개 제보 절차를 따라 주세요. 공개 이슈나 풀 리퀘스트에 세부 내용을 올리면, 수정되기 전에 악용될 수 있습니다.

---

## ENGLISH

cerberus-cli is a small project, but every additional screen only stays maintainable if the structure around it stays consistent — otherwise, the next person to open the code (which may well be the maintainer, six months from now) has to re-derive the reasoning behind it from scratch. This document covers the path from fork to merged pull request, and the conventions that keep that path predictable. None of the rules below exist for their own sake; each one is there to save the next reader a guess.

### Getting started

1. Fork the repository into your own account.
2. Clone your fork and create a feature branch for the change. Branching matters for a simple reason: `main` is expected to stay buildable at all times, so that anyone else can start work from whatever is currently there.

   ```bash
   git clone https://github.com/<your-username>/rust-cerberus-cli.git
   cd rust-cerberus-cli
   git checkout -b feature/my-change
   ```

3. Before touching any code, confirm that the build and the test suite already pass on the commit you are starting from. That way, if something breaks later, it is immediately clear whether the regression came from your change or was already present.

   ```bash
   cargo build --release --locked
   cargo test --locked
   ```

4. Commit your work and push the branch to your fork.

   ```bash
   git add -A
   git commit -m "fix: correct input handling on the GeoIP screen"
   git push origin feature/my-change
   ```

5. Open a pull request against `main` on `s2rn/rust-cerberus-cli`, and describe what changed and why. A short reproduction case for a bug fix, or a one-line description of when a new screen would be used, makes review considerably faster.

### Areas open for contribution

| Area | Examples |
|---|---|
| Bug fixes | Incorrect screen transitions, panics, rendering glitches, ignored key input |
| New features | A new `Page` variant, or a new scanner module |
| Documentation | This guide, the README, SECURITY.md, or in-code explanations |
| Structure | Splitting modules, removing duplication, cleaning up naming, deleting dead code |
| Performance | Removing unnecessary allocations or dependencies, tightening the render path |

### Code conventions

* `cargo build --release` and `cargo test` must both pass without warnings before a commit lands. A warning left in place makes it impossible for the next contributor to tell a pre-existing warning apart from one they just introduced.
* Name things by what they do (`draw_*` renders a screen, `handle_*_events` processes input for one) — in this codebase, the name alone should tell you whether a function paints pixels or reads a keypress.
* A new screen follows the layout already established by [`src/pages/geoip/`](../src/pages/geoip): drawing logic in `page.rs`, event handling in `mod.rs`. Keeping that split consistent means that understanding one screen is enough to read any other.
* Delete code that nothing calls, including commented-out blocks. Code kept "just in case" almost never gets revisited — it just sits there and confuses the next reader.
* Before adding a new dependency, check whether the standard library or an already-used crate can do the job. Every additional dependency adds both build time and supply-chain surface area.
* Never commit API keys, tokens, passwords, or personal data, under any circumstances.

### Commit messages

A short prefix lets anyone scanning the history guess what a commit does before opening it.

| Prefix | Meaning |
|---|---|
| `fix:` | Bug fix |
| `feat:` | New feature or screen |
| `docs:` | Documentation only |
| `refactor:` | No behavior change, structure only |
| `perf:` | Performance improvement |
| `chore:` | Dependency, CI, or build configuration change |

### Before proposing a large change

Anything that affects the project's overall shape — a new dependency, moving modules around, changes to the CI pipeline — should be discussed in an issue first. Agreeing on direction before the code is written saves time for both the author and the reviewer, compared to reversing course after a merge.

### Security issues do not belong here

If you have found a vulnerability or another security-relevant issue, please do not use this workflow. Follow the private reporting process described in [SECURITY.md](SECURITY.md) instead — details posted in a public issue or pull request can be exploited before they are fixed.
