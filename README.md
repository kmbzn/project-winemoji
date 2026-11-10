# 🍷 project-winemoji 😂

<p align="center">
  <img src="img/logo.webp" width="256" alt="Main Logo" />
</p>

## Winemoji: Universal tool for resolving emoji rendering errors in Wine environments

🍷😂 **Winemoji**는 리눅스의 Wine 환경에서 카카오톡 등 윈도우 앱의 이모지 폰트 깨짐(tofu) 문제를 해결하는 **자동화 폰트 빌더**입니다. 사용자가 선택한 폰트에 이모지를 병합하고 Wine GDI에서 표시되도록 패치해 줍니다.

***Winemoji** is an **automated font builder** project designed to solve the problem of emoji fonts breaking (tofu) when using Windows apps like KakaoTalk in a Wine environment on Linux.*

<p align="center">
  <img src="img/tofu.webp" alt="Tofu issue" width="45%" />
  <img src="img/chat.webp" alt="Resolved Emojis" width="45%" />
</p>

## 지원 이모지 목록

한국인의 일상 대화에서 자주 사용되는 이모지를 직접 골랐습니다.

| 😀 | 😃 | 😄 | 😁 | 😆 | 😅 | 😂 | 🤣 | 😊 | 🙂 |
| -- | -- | -- | -- | -- | -- | -- | -- | -- | -- |
| 😉 | 😍 | 🥰 | 😘 | 😗 | 😙 | 😚 | 😋 | 😛 | 😝 |
| 😜 | 🤪 | 🤗 | 🤭 | 🤫 | 🤔 | 🫡 | 🤩 | 🥳 | 😎 |
| 😏 | 😌 | 😴 | 😪 | 🤤 | 😐 | 😑 | 😶 | 🙄 | 😬 |
| 🥺 | 😢 | 😭 | 😥 | 😓 | 😔 | 😞 | 😟 | 😕 | 🙁 |
| 😤 | 😠 | 😡 | 🤬 | 😱 | 😨 | 😰 | 😳 | 🥵 | 🥶 |
| 🤯 | 😵 | 🤢 | 🤮 | 🤧 | 😷 | 🤒 | 🤕 | 🥴 | 😇 |
| 👍 | 👎 | 👏 | 🙌 | 🙏 | 👌 | 🤞 | 🤟 | 🤘 | 🤙 |
| 👋 | 💪 | 🤝 | 🫶 | ❤️ | 🧡 | 💛 | 💚 | 💙 | 💜 |
| 💖 | 💗 | 💓 | 💕 | 💞 | 💔 | 💯 | 🔥 | 🎉 | 🎂 |

등등 964개의 이모지 지원.

## 1. 폰트만 바로 사용하기

빌더를 직접 실행하지 않아도, 폰트만 적용할 수 있도록 저작권 이슈로부터 자유로운 한글 폰트 10종에 이모지를 미리 적용하여 `fonts/` 폴더에 담아두었습니다. (폰트 목록은 추후 업데이트를 통해 변경될 수 있음)

### 제공되는 폰트 목록

| 분류 | 폰트 이름 | 다운로드 링크 |
| :--- | :--- | :--- |
| **나눔 폰트** | 나눔고딕 | [`NanumGothic-winemoji.ttf`](fonts/NanumGothic-winemoji.ttf) |
| | 나눔명조 | [`NanumMyeongjo-winemoji.ttf`](fonts/NanumMyeongjo-winemoji.ttf) |
| | 나눔바른고딕 | [`NanumBarunGothic-winemoji.ttf`](fonts/NanumBarunGothic-winemoji.ttf) |
| **고딕 계열** | 프리텐다드 | [`Pretendard-Regular-winemoji.ttf`](fonts/Pretendard-Regular-winemoji.ttf) |
| | IBM Plex Sans KR | [`IBMPlexSansKR-winemoji.ttf`](fonts/IBMPlexSansKR-winemoji.ttf) |
| **배민 폰트** | 주아 | [`Jua-winemoji.ttf`](fonts/Jua-winemoji.ttf) |
| | 도현 | [`DoHyeon-winemoji.ttf`](fonts/DoHyeon-winemoji.ttf) |
| **개성있는 폰트** | 해바라기 | [`Sunflower-winemoji.ttf`](fonts/Sunflower-winemoji.ttf) |
| | 고운돋움 | [`GowunDodum-winemoji.ttf`](fonts/GowunDodum-winemoji.ttf) |
| | 검은고딕 | [`BlackHanSans-winemoji.ttf`](fonts/BlackHanSans-winemoji.ttf) |

### 설치 방법

1. 저장소의 `fonts/` 폴더에서 원하는 폰트를 다운로드합니다.

2. 리눅스 시스템의 폰트 폴더로 복사하고 폰트 캐시를 갱신합니다.

```bash
mkdir -p ~/.local/share/fonts
cp fonts/Pretendard-Regular-winemoji.ttf ~/.local/share/fonts/
fc-cache -fv
```

## 2. Builder (직접 폰트 커스텀하기)

**Winemoji Builder**를 사용하면, 사용자가 적용하고자 하는 폰트에 이모지를 손쉽게 병합할 수 있습니다. GUI 프로그램 또는 명령어(CLI)를 통해 이용할 수 있습니다.

> [!WARNING]  
> **라이선스 주의사항 (License Compliance)**  
> Winemoji Builder를 사용하여 폰트를 병합 및 수정할 때는 **반드시 원본 폰트의 라이선스(저작권)를 확인하고 준수하셔야 합니다.**  
> 개인적인 용도로만 수정이 허용되는지, 재배포가 불가능한 상용 폰트인지 등을 확인하시기 바라며, 이로 인해 발생하는 모든 저작권 분쟁의 책임은 사용자 본인에게 있습니다. 가급적 OFL(Open Font License) 계열의 폰트 사용을 권장합니다.

### 2.1. GUI 실행 방법 (창 모드)

```bash
cd builder
./run.sh
```

본 repository를 `git clone`한 후 터미널에서 위 명령어를 실행하면 GUI 창이 열립니다. 'Base Font' 선택 메뉴를 클릭하여 폰트를 선택하세요.

### 2.2. CLI 실행 방법 (명령어 모드)

#### 2.2.1. 명령어 등록(설치) 방법

터미널 어디서나 `winemoji` 명령어를 실행할 수 있도록 설치를 진행합니다.

**간편 설치**

```bash
curl -fsSL https://raw.githubusercontent.com/kmbzn/project-winemoji/main/install.sh | bash
```

**수동 설치**
본 repository를 `git clone`한 후, 프로젝트 폴더 내부에서 아래 명령어를 실행하여 수동으로 설치합니다.

```bash
git clone git@github.com:kmbzn/project-winemoji.git
cd project-winemoji
./winemoji --install
```

> [!NOTE]  
> 위 명령어를 실행하면 `~/.local/share/winemoji` 경로에 프로젝트가 설치되고, 사용자 계정의 `~/.local/bin/winemoji` 경로에 심볼릭 링크가 생성됩니다. 해당 경로가 시스템 환경변수 `PATH`에 등록되어 있는지 확인해 주세요. 등록되어 있지 않다면 `export PATH="$HOME/.local/bin:$PATH"`를 셸 설정 파일(예: `.bashrc`, `.zshrc`)에 추가하세요.

#### 2.2.2. 명령어 사용법

```bash
# 도움말 및 사용 가능 옵션 확인
winemoji --help

# 기본 사용법 (원본 폰트 지정, 결과물은 원본 폰트와 같은 경로에 생성)
winemoji -b /path/to/font.ttf

# 출력 경로 직접 지정
winemoji -b /path/to/font.ttf -o /custom/path/output.ttf

# 다른 이모지 폰트 소스 사용
winemoji -b /path/to/font.ttf -e /path/to/custom_emoji.ttf
```

<p align="center">
  <img src="img/builder_initial.webp" width="60%" alt="Builder Initial" />
</p>

### 2.3. 폰트 병합 진행

하단의 **Build Winemoji** 버튼을 클릭하면 폰트 병합이 진행됩니다. 이모지 선택 목록은 GUI·CLI 빌드에 공통으로 적용되며, 목록을 변경했다면 폰트를 다시 빌드해야 합니다.

<p align="center">
  <img src="img/builder_building.webp" width="60%" alt="Builder Building" />
</p>

### 2.4. 완료

성공적으로 빌드가 완료되면 결과물은 자동으로 기존 폰트가 있는 경로에 저장됩니다. (권한 문제로 저장이 불가한 경우 `~/.local/share/fonts` 에 저장)

<p align="center">
  <img src="img/builder_success.webp" width="60%" alt="Builder Success" />
</p>

## 3. 카카오톡 적용 방법

1. 카카오톡 설정 창(⚙️ → 설정 → 화면 → 기본 → 글씨체)을 엽니다.

2. 글씨체 목록에서 **설치하신 폰트 이름 + Winemoji** (예: `Pretendard Regular Winemoji`)를 선택합니다.

<p align="center">
  <img src="img/settings.webp" width="60%" alt="KakaoTalk Settings" />
</p>

3. 카카오톡을 재시작하면 한글과 흑백 이모지가 정상적으로 출력됩니다.

<p align="center">
  <img src="img/restart.webp" alt="Restart KakaoTalk" />
</p>

## Why not color emojis?

- Wine GDI의 컬러 폰트 지원 한계로 흑백 **Noto Emoji**를 사용합니다.
- 벡터 윤곽으로 크기에 관계없이 선명하게 표시하고, 컬러 데이터 병합에 따른 용량 증가와 호환성 문제를 줄입니다.
- 실제 Windows PC 카카오톡도 흑백 이모지만 지원하고 있습니다.

## 구현 원리

Winemoji Builder는 카카오톡(Wine GDI)에서 발생하는 이모지 렌더링 오류를 다음 방식으로 보완합니다.

- **Low Surrogate 매핑 (`U+DC00` ~ `U+DFFF`)**: Wine GDI는 Plane 1 이상의 이모지를 제대로 그리지 못하고 두 개의 Surrogate 문자로 분리하여 출력합니다. Winemoji는 원본 이모지를 Low Surrogate 영역에 매핑하여 이모지 깨짐 현상을 해결합니다.
- **충돌 방지**: Surrogate 영역의 공간은 1,024개로 제한되어 있어, 겹치는 이모지 중 한국 사용자들이 자주 쓰는 이모지를 선택합니다.
  - 선택은 `builder/assets/emoji-selections.csv`에 저장하며, 목록에 없거나 지정한 이모지 폰트에 해당 선택이 없으면 기존 우선순위를 사용합니다.
  - 파일은 헤더 없는 1열 CSV로, 코드포인트에서 `0x10000`을 뺀 16비트 오프셋을 4자리 16진수로 기록합니다. 예를 들어 `F404`는 `U+1F404`이며, 대상 Low Surrogate는 `0xDC00 + (offset & 0x3FF)`로 계산합니다.
- **국기 및 Ligature 지원**
  - `GSUB`, `GDEF` 등 폰트 테이블은 가능한 한 유지합니다. **국기·ZWJ 조합의 실제 표시는 Wine과 앱의 조합 처리 지원 여부에 달려 있습니다.**
  - 국기 조합용 알파벳(Regional Indicators)은 가로세로 비율을 유지한 채 60% 크기로 스케일링하고, 폰트 사이에 빈 공간이 생기지 않도록 Kerning을 적용했습니다.
- **High Surrogate 공백 제거**
  - High Surrogate 문자들의 렌더링을 막기 위해, **Advance Width가 0인 투명 glyph**를 생성하여 덮어씌웁니다. 이로써 이모지 앞에 띄어쓰기 한 칸이 벌어지는 현상이 해결됩니다.
- **Auto-Scaling 및 Fallback 시스템**
  - 베이스 폰트의 해상도(UPEM)에 맞춰 이모지의 윤곽과 부품 배치 위치를 함께 스케일링합니다. 이는 Wine의 조합 문자열 지원과 별개의 처리입니다.
  - 정적 CFF OTF는 TrueType 윤곽으로 변환하여 병합합니다. CFF2·가변 CFF 입력은 지원하지 않습니다.
  - 선호 패밀리 이름까지 Winemoji로 구분하고, 빌드별 임시 폴더에서 검증한 결과만 최종 경로로 교체합니다.
  - 병합 중 오류가 발생하면 이모지의 `GSUB`, `GDEF`를 제거하고 재시도합니다. 이 경우 조합 이모지 지원이 제한될 수 있습니다.

## Technical Implementation Details

Winemoji Builder resolves emoji rendering errors in Wine environments (such as KakaoTalk Wine GDI) through the following mechanisms

- **Forced Low Surrogate Mapping (`U+DC00` ~ `U+DFFF`)**: Wine GDI fails to render emojis in Plane 1 and higher, splitting them into two surrogate characters. Winemoji maps the original emojis to the Low Surrogate area to resolve this display bug.
- **Conflict Prevention**: To prevent glyph conflicts due to the space limit of the Surrogate area (1,024 slots), higher weights are assigned to frequently used face expressions and hand gestures to prioritize key emojis.
- **Flags and Ligature Support**
  - Preserves `GSUB` and `GDEF` where possible. Flag and ZWJ sequences still depend on Wine and app shaping support; merge fallback may remove emoji shaping tables.
  - Regional indicator letters used for flags are scaled down to 60% while maintaining aspect ratio, and kerning is applied to eliminate spacing gaps.
- **High Surrogate Remnant Removal**
  - To prevent rendering ghost remnants from High Surrogate characters, a transparent glyph with 0 advance width is generated to override them, fixing the issue of unexpected blank spaces appearing next to emojis.
- **Auto-Scaling & Fallback System**
  - Detects the base font resolution (UPEM) and automatically scales all vector coordinates of the emoji font to match.
  - If an error occurs due to `fontTools` limitations during font merging, the system automatically isolates the problematic table and falls back gracefully.

## Environment & Specifications

| Component | Version / Specification |
| :--- | :--- |
| **Project Version** | `1.0` |
| **OS** | `Ubuntu 24.04 LTS` |
| **Desktop** | `GNOME 46.0` |
| **Wine** | `Wine 11.0` |
| **Python** | `Python 3.12.3` |

## License

This project (Winemoji Builder source code and script tools) is distributed under the **MIT License**.

- **Winemoji Builder & Modifications**: Copyright (c) 2026 by [KeyBaseZone](https://kmbzn.com). Licensed under the **MIT License**.

However, the fonts processed, merged, or bundled by this project are subject to their respective original licenses

- **Noto Emoji**: Copyright (c) Google Inc. Licensed under the **SIL Open Font License 1.1**.
- **Disclaimer**: We only provide a tool for modifying font files. We do not claim any ownership or copyright over the original base fonts or emoji fonts used in this project. All original fonts remain the property of their respective creators and are subject to their original licenses.
