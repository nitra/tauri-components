# Changelog

## [2.0.0] - 2026-12-12

### Changed

- ACP-чат використовує спільний llm.toml, каскад агентів і рівні small, medium та large. Дозволи ACP обробляє спільна політика; Git-каталоги потребують інтеграції Metatask.

## [1.0.1] - 2026-12-10

### Fixed

- Виправлено публікацію пакета після видалення застарілого updater API.

## [1.0.0] - 2026-12-10

### Removed

- Видалено `useUpdater`; застосунки використовують `useChangelogUpdater` з адресою історії змін.

## [0.18.1] - 2026-10-03

### Changed

- release: @7n/tauri-components@0.18.0

### Fixed

- `bin.tauri-app-release` у `package.json` без префікса `./` — інакше `npm publish` вважає шлях невалідним і прибирає bin з опублікованого пакета.

## [0.18.0] - 2026-10-03

### Added

- Набір для релізу Tauri-застосунку з автооновленням: `useChangelogUpdater({ changelogUrl })` і `UpdateDialog` (діалог оновлення показує зміни з CHANGELOG між поточною й новою версією), `isDevBuild`/`displayVersion`, експорт `@7n/tauri-components/changelog` (розбір Keep a Changelog) і CLI `tauri-app-release` (`dmg` — підписаний нотаризований DMG + архів оновлення, `publish` — `latest.json` і `changelog.json` у artifact, `changelog` — зріз CHANGELOG для CI).

## [0.17.0] - 2026-08-05

### Added

- A2UI v1.0 Vue renderer (nitra.core): A2uiSurface + catalog validation helpers

## [0.16.2] - 2026-07-24

### Fixed

- CI Lint Text: генеровані артефакти прибрані з-під лінтерів (npm/reports/** — v8r/cspell, COVERAGE.md — markdownlint); npm/types переформатовано оксфмтом

## [0.16.1] - 2026-07-24

### Fixed

- Лінт-борг CI (Lint JS падав з незапамʼятних часів): oxlint require-await/no-await-expression-member/jsdoc у тестах acp-kit/dispatch, unicorn-правила eslint в acp-agent.js/acp-kit.js; knip — ігнор згенерованих npm/types/** і динамічних плагінів @7n/rules-*

## [0.16.0] - 2026-07-24

### Changed

- T10 (Ф5, спека llm-cascade): npm-пакет стає чисто фронтендним — useAcpAgent() більше не приймає agents-пресети ({command, args, env}); kind-и/тіри/лейбли UI-пікер бере з нової tauri-команди acp_list_tiers (Rust-пресети llm-lib), спавн — {kind, tier}. Новий експорт listAcpTiers; CODEX_ACP_AGENT_PRESET і core/acp-agent-presets.js видалено (нуль model-знання в пакеті). Плагін: acp_spawn_agent приймає {kind, tier} замість {command, args, env} (T9: транспорт уже на session-API крейта llm-lib).

## [0.15.0] - 2026-07-21

### Changed

- Storybook доведено до канону (rules-lang-js 0.12.0): динамічний viteFinal (VueMacros-стійкий, `empty-vite.config.js`-обхід), msw-storybook-addon + mswLoader, canonical `scripts.storybook`, devDeps governance (msw@2.11.3/msw-storybook-addon@2.0.5 пін у npm/, build-тулінг у корені), CI (setup-playwright-chromium + lint-storybook.yml). Кастомний Material Symbols iconSet/iconMapFn (sym_o_/r_/s_) збережено — легітимна локальна особливість пакета.

## [0.14.0] - 2026-07-21

### Added

- AgentDialog: інкрементальний стрімінг відповіді (текст/tool-call з'являються по мірі надходження session/update-чанків, а не лише після завершення всього ходу). AuditDialog: коректно показує нативні ACP permission-request поряд з MCP tool-call approval в одному списку.

## [0.13.11] - 2026-07-21

### Changed

- hk.pkl gen-types тепер реально генерує декларації для всього npm/src (раніше npm/npm/src/**/*.js через дублювання dir-префікса в glob ніколи не матчився — типи для components/vue/testing взагалі не генерувались); exports у package.json отримали types-умову для ./vue, ./components, ./testing (раніше лише "." мав types)

## [0.13.10] - 2026-07-21

### Changed

- chore(deps): n-taze bump — 11 minor/patch (npm), 5 minor/patch (Rust)

## [0.13.9] - 2026-07-20

### Changed

- AgentDialog: дайджест контексту при перемиканні агента більше не називає конкретного попереднього агента ('CODEX · GPT-5.6 LUNA'), а лише узагальнено 'Агент' — прибирає ще одне джерело identity-плутанини на додачу до явної примітки

## [0.13.8] - 2026-07-20

### Fixed

- AgentDialog: дайджест контексту при перемиканні агента тепер явно позначає репліки попереднього агента як чужі — раніше модель могла на ідентифікаційне питання ('що ти за модель') відповісти самоописом попереднього агента, побачивши його 'Я — Codex...' у контексті

## [0.13.7] - 2026-07-20

### Fixed

- acp_spawn_agent тепер чекає на реальний успіх/провал initialize+session/new перед поверненням session key (усуває гонку з acp_prompt, яка проявлялась як незрозуміла 'dropped the reply channel'); request() у acp-kit.js журналить провал спавну сесії як 'failed' замість непійманого throw

## [0.13.6] - 2026-07-20

### Changed

- AgentDialog: перемикання агента mid-conversation тепер зберігає видимий чат-лог і передає новому агенту текстовий дайджест попередньої розмови як контекст, замість повного скидання

## [0.13.5] - 2026-07-20

### Fixed

- acp-kit: помилка невдалого запиту (error) тепер повертається в UI-конверт, а не лише пишеться в journal — RequestView більше не показує порожній 'failed' без пояснення

## [0.13.4] - 2026-07-20

### Fixed

- AgentDialog: зміна агента/tier під час активної розмови перезапускає розмову на новообраному агенті замість мовчазного продовження зі старим

## [0.13.3] - 2026-07-20

### Fixed

- npm-publish CI: прибрано дубльований, зламаний другий release-крок (зайвий checkout скидав `node_modules`, тож `bunx n-rules` резолвився у сторонній однойменний пакет замість локального `@7n/rules` — release/publish уже встигали відпрацювати в першому проході, другий лише псував статус run). Одна канонічна послідовність checkout(persist-credentials: false)→push-auth→release→publish.

## [0.13.2] - 2026-07-20

### Changed

- release: @7n/tauri-components@0.13.1

## [0.13.1] - 2026-07-20

### Fixed

- AgentDialog.vue: ховає q-select tier, коли в обраного агента взагалі нема тірів (напр. pi) — раніше лишався видимим зі stale-значенням попереднього агента

## [0.13.0] - 2026-07-20

### Added

- AgentDialog.vue: мітка агент·модель над кожною відповіддю в чаті — фіксується на request(), не змінюється для наступних respond() у тій самій розмові (перемикання агента/тіру діє лише на нову сесію)

### Fixed

- useAcpAgent(): перемикання agent у picker більше не лишає modelTier зі значенням попереднього агента (напр. cursor's AVG="Grok 4.5" після переключення на pi, де тірів взагалі нема) — тепер watch(agentKind) перерезолвлює modelTier під новий агент

## [0.12.0] - 2026-07-20

### Added

- Storybook (Vue3 + Vite) для компонентів `npm/src/components/` — конфіг у
`npm/.storybook/`, по одному `*.stories.js` на компонент (`BaseDialog`,
`DialogActions`, `StatePill`, `RequestView`, `AgentDialog`, `AuditDialog`), і
named vitest-проєкт `"storybook"` (`@storybook/addon-vitest`, browser mode,
Playwright Chromium) поряд з canonical `"unit"`-проєктом у `npm/vitest.config.mjs`
— вмикає окремий вимір покриття `Vue (Storybook)` через `@7n/test coverage`.

### Changed

- docs(changelog): додано change-файл для поточних змін у npm workspace
- chore(lint): дозаповнено cspell-словник, авто-fix markdownlint у docs/

## [0.11.2] - 2026-07-19

### Changed

- feat(storybook): Vue Storybook setup for npm components (#5)

## [0.11.1] - 2026-07-18

### Changed

- rules

## [0.11.0] - 2026-07-17

### Removed

- useAgent()/createAgentKit (omlx/runAgent chat-completion шлях) видалено — `useAcpAgent()`/`createAcpAgentKit` (ACP: спавн codex/claude/cursor/pi) тепер єдиний агентний шлях. Разом з ним прибрано `core/llm.js`, `core/agent-handler.js`, `core/omlx-models.js`, `core/resolve-omlx-base-url.js`, `vue/use-omlx.js` та Rust-команду `omlx_config` (tauri-plugin-agent)

## [0.10.1] - 2026-07-16

### Changed

- chore(lint): дозаповнено cspell-словник, авто-fix markdownlint у docs/

## [0.10.0] - 2026-07-16

### Added

- core/acp-agent-presets.js — CODEX_ACP_AGENT_PRESET: спільний для всіх застосунків-споживачів пресет запуску codex через ACP (npx @agentclientprotocol/codex-acp — гола назва "codex-acp" не опублікована), MIN/AVG/MAX тіри за схемою назв релізів codex (gpt-5.6-luna/terra/sol) через CODEX_CONFIG. Експортовано з npm/src/index.js.

## [0.9.0] - 2026-07-15

### Added

- core/acp-agent.js — ACP-сесії (spawn/prompt/cancel), стрім session/update у форму runAgent(), перший крок міграції з прямих omlx-викликів на Agent Client Protocol
- core/acp-kit.js — ACP-версія createAgentKit: класифікація/dispatch домен-каталогу через MCP tools/call (acp://mcp-tool-call), дзеркалення нативних ACP permission-request у той самий pendingApproval-контракт, що і approve()/AuditDialog вже розуміють. Одна активна сесія за раз.
- vue/use-acp-agent.js — Vue-composабл useAcpAgent(): резолвинг дефолтного агента через ACP_DEFAULT_AGENT (per-машина), MIN/AVG/MAX модель-тіри на пресет (per-агент), запуск domain MCP-моста при loadEnv(). Паралельний до useAgent(), старий шлях не чіпали.

## [0.8.0] - 2026-07-05

### Added

- useUpdater() у @7n/tauri-components/vue — спільна перевірка/встановлення оновлень через tauri-plugin-updater з Quasar-діалогом, винесена з mlmail/myshare/myllm/task (усі чотири мали ідентичну копію).

## [0.7.0] - 2026-07-02

### Added

- Фолбек на myllm-проксі: loadEnv() у useOmlx пробує `:8088/health` (timeout 400ms, кеш 12с) і, коли проксі живий, веде трафік через нього замість прямого `:8000` — runtime-only override, localStorage і кастомні baseUrl не чіпаються. Нові core-експорти: resolveOmlxBaseUrl / resolveOmlxBaseUrlCached / isDirectOmlxUrl / DIRECT_OMLX_BASE_URL / PROXY_OMLX_BASE_URL.

## [0.6.0] - 2026-06-22

### Changed

- Додано пропс promptHint до AgentDialog.vue

## [0.5.0] - 2026-06-19

### Added

- testing subpath (mountQuasar/mountWithQuasar vitest helpers); omlx model listing (listOmlxModels/resolveModel) + a model dropdown in AgentDialog populated from the server

## [0.4.1] - 2026-06-19

### Fixed

- useOmlx no longer crashes when localStorage is unavailable (component tests / SSR) — guarded reads/writes

## [0.4.0] - 2026-06-19

### Added

- createDispatch preserves a backend error.kind on the io envelope; useAgent accepts a transport override (route some tools to JS/OPFS handlers)

## [0.3.0] - 2026-06-16

### Changed

- Винесено логіку відображення статусу в StatePill компонент

## [0.2.0] - 2026-06-16

### Changed

- journal/omlx commands now invoked as plugin:agent|* — apps must register tauri-plugin-agent and grant agent:default

## [0.1.1] - 2026-06-16

### Fixed

- npm provenance: add repository metadata so publish passes sigstore validation

## [0.1.0] - 2026-06-16

### Added

- LLM agent engine (createAgentKit, scoped tool surface) + Vue/Quasar UI (AgentDialog, AuditDialog) for Tauri apps
