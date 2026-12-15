# SECURITY POLICY / 보안 정책

<p align="center"><sub>HOW VULNERABILITIES IN CERBERUS-CLI ARE REPORTED AND HANDLED</sub></p>

---

## 한국어

cerberus-cli는 터미널에서 직접 실행되며 네트워크 입력값(IP 주소, 호스트 이름 등)을 다루는 도구이기 때문에, 보안 문제를 일반적인 버그보다 더 신중하게 다룹니다. 취약점이 패치되기 전에 악용되는 것을 막기 위해, 발견한 문제는 공개 이슈·토론·풀 리퀘스트에 올리지 말고 아래 절차에 따라 비공개로 제보해 주세요.

### 지원 버전

보안 수정은 가장 최근 배포된 `0.1.x` 버전에만 제공됩니다. 그 이전 버전은 더 이상 패치되지 않으니, 항상 최신 버전(`cargo install cerberus-cli` 또는 최신 `ghcr.io/s2rn/cerberus-cli` 태그)을 사용해 주세요. 오래된 버전을 계속 운영 환경에 두는 것 자체가 가장 흔한 보안 위험 중 하나입니다.

### 취약점 제보 방법

이 저장소는 GitHub의 비공개 취약점 신고 기능을 사용합니다. 공개 채널 대신 이 경로를 쓰는 이유는, 신고 내용이 유지관리자에게만 전달되고 패치가 준비되기 전까지는 외부에 노출되지 않기 때문입니다.

1. 저장소의 **Security** 탭을 엽니다.
2. **Report a vulnerability** 버튼을 클릭합니다.
3. 아래 항목을 포함해 작성합니다.

   | 항목 | 설명 |
   |---|---|
   | 요약 | 어떤 문제인지 한두 문장으로 |
   | 재현 절차 | 문제를 재현할 수 있는 최소한의 단계·입력값 |
   | 영향 범위 | 어떤 플랫폼·버전·기능에 영향을 주는지 |
   | 가능한 수정 방안 | 알고 있다면 함께 공유 (필수 아님) |

재현 절차가 구체적일수록 검증과 수정이 빨라집니다. "어떤 경우에 이상하게 동작한다"보다 "이 입력을 넣으면 이런 결과가 나온다"는 식의 보고가 훨씬 도움이 됩니다.

### 처리 절차

1. **접수** — 신고가 도착하면 확인했다는 응답을 드립니다.
2. **검증** — 보고된 내용을 재현하고, 영향을 받는 버전과 플랫폼의 범위를 확인합니다.
3. **수정** — 패치를 준비하고, 필요하면 새 버전을 crates.io와 Docker 이미지로 함께 배포합니다. 이 단계가 끝나기 전까지는 세부 내용을 외부에 공유하지 않습니다.
4. **공개** — 수정이 배포된 뒤, 적절한 시점에 변경 이력에 보안 수정 사항을 기록합니다. 이렇게 조정된 순서로 공개하는 것을 "책임 있는 공개(coordinated disclosure)"라고 부르며, 패치가 퍼지기 전에 악용 가능한 정보가 먼저 알려지는 상황을 막기 위한 것입니다.

### 기여자를 위한 보안 모범 사례

* 커밋에 API 키, 토큰, 비밀번호, 개인정보를 포함하지 않습니다.
* 사용자 입력(IP, 호스트 이름 등)을 다루는 코드는 그 값을 신뢰하지 않고 검증합니다.
* 의존성을 추가하거나 올릴 때는 `cargo audit` 등으로 알려진 취약점이 없는지 확인합니다.
* 필요한 권한만 요청합니다 — 예를 들어 CI 워크플로우의 `permissions`는 그 작업에 실제로 필요한 범위로 제한합니다.

---

## ENGLISH

Because cerberus-cli runs directly in the terminal and handles network-facing input (IP addresses, hostnames, and the like), security issues are treated with more care than an ordinary bug. To keep a vulnerability from being exploited before it can be fixed, please do not describe it in a public issue, discussion, or pull request — report it privately through the process below instead.

### Supported versions

Security fixes are provided for the most recently published `0.1.x` release only. Earlier versions do not receive patches, so staying on the latest release (via `cargo install cerberus-cli` or the newest `ghcr.io/s2rn/cerberus-cli` tag) is itself one of the simplest security practices available here — running an outdated build in production is, in practice, one of the most common sources of avoidable risk.

### Reporting a vulnerability

This repository uses GitHub's private vulnerability reporting feature rather than a public channel, specifically so that a report reaches the maintainer and nobody else until a fix is ready.

1. Open the repository's **Security** tab.
2. Click **Report a vulnerability**.
3. Include the following in the report:

   | Field | Description |
   |---|---|
   | Summary | What the problem is, in a sentence or two |
   | Reproduction steps | The minimal steps or inputs needed to reproduce it |
   | Impact | Which platforms, versions, or features are affected |
   | Suggested fix | If known — not required |

The more concrete the reproduction steps, the faster a report can be verified and fixed. "It behaves oddly under some conditions" is much harder to act on than "this exact input produces this exact result."

### Handling process

1. **Acknowledgement** — a report is confirmed as received.
2. **Verification** — the issue is reproduced, and the affected versions and platforms are confirmed.
3. **Fix** — a patch is prepared and, where needed, released as a new version on both crates.io and the container image. Details are not shared externally until this step is complete.
4. **Disclosure** — once the fix has shipped, the change history records the security fix at an appropriate time. Releasing in this order is known as coordinated disclosure, and exists specifically to prevent exploitable details from circulating before a patch is available to apply.

### Security practices for contributors

* Never commit API keys, tokens, passwords, or personal data.
* Treat any code that handles user-supplied input (IP addresses, hostnames) as untrusted, and validate it accordingly.
* Check new or updated dependencies for known vulnerabilities, for example with `cargo audit`.
* Request only the permissions a task actually needs — for instance, a CI workflow's `permissions` block should be scoped to what that specific job requires, nothing wider.
