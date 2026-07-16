# clite — Руководство разработчика

## Быстрый старт

```bash
cd /path/to/cybercity-clite

# Сборка
cargo build
cargo build --release

# Запуск (конфиг из примера)
cargo run --bin clite -- config/example.toml

# Проверка баннера (в другом терминале)
curl -i http://127.0.0.1:8080/   # → HTTP/1.1 200 OK + Server: nginx/nginx 1.25.3
```

`config/example.toml` биндит `127.0.0.1:8080/8443` (high-порты — для локального
деплоя без root). В реальном деплое manage инжектит дескриптор с реалистичными
портами цели (80/443/22/…).

## Структура проекта

```mermaid
flowchart TD
    Workspace[Cargo workspace] --> Core[ccl-core: модель и конфигурация]
    Workspace --> Banner[ccl-banner: баннеры]
    Workspace --> Node[ccl-node: бинарник clite]
    Config[config/example.toml] --> Node
    Core --> Banner
    Core --> Node
    Banner --> Node
```

## Конфигурация

Конфиг — TOML, грузится из пути первого аргумента CLI (по умолчанию
`config/example.toml`). Переопределения через env с префиксом `CLITE_`:

| Поле | Env |
|---|---|
| `target_id` | `CLITE_TARGET_ID` |
| `bind_ip` | `CLITE_BIND_IP` |

`[descriptor]` — срез runtime-entry `engine.json`: `id, org_id, name, host,
kind, exposure, auth, ports[]`, опционально `software` и `honeypot`.
Формат портов — `tcp/NNNN`|`udp/NNNN` (MVP биндит только `tcp/`).

## Работа над clite

### Добавление/доработка баннерной эмуляции

1. Определить эмуляцию в `crates/ccl-banner/src/lib.rs` (новый `EmulationKind`
   или поведение внутри `http_banner`/`ssh_banner`/`generic_banner`).
2. `emulation_kind` маппит `honeypot.kind`/`SvcKind` → эмуляция.
3. Fingerprint-модификаторы — в функциях эмуляции.
4. Добавить inline-тесты (см. «Тестирование»).
5. Явно описать границу реализованного поведения в `docs/ARCHITECTURE.md`.

### Расширение модели дескриптора

1. Поля/enum'ы в `crates/ccl-core/src/lib.rs` (зеркало `Literal`'ов data).
2. Валидация в `Descriptor::validate`.
3. Тесты на good/bad-кейсы.

## Тестирование

Тесты — **inline** `#[cfg(test)]` модули внутри исходников.

```bash
cargo test                          # весь workspace
cargo test -- --nocapture           # подробный вывод
cargo test -p ccl-core              # конкретный crate
cargo test -p ccl-banner
```

Покрыто: парсинг/валидация дескриптора (good; bad port-формат, unknown field,
не-kebab id, пустые ports, defaults), `tcp_ports` фильтрует udp, lifecycle;
баннеры ssh/http, fingerprint realistic vs honeypot-banner, общий баннер,
defaults без software.

## Линтинг и проверки

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Стиль коммитов

Conventional Commits (см.
[`cybercity/CONVENTIONS.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/CONVENTIONS.md)):

```text
feat: add rdp first-bytes emulation
fix: reject malformed port in descriptor
docs: update ARCHITECTURE.md with vuln_behavior TODO
refactor: extract ssh banner formatting
```

Summary line — английский допустим; тело коммита — на русском. Коммиты/пуши/PR
— после явного запроса человека.

## Процесс ADR

Все ADR живут **только в хабе** `cybercity/adr/` (см. hub
[`adr/0005-adr-centralized-in-hub.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/0005-adr-centralized-in-hub.md));
в этом репозитории `docs/adr/` не ведётся. Если изменение затрагивает
архитектурное решение:

1. Написать или обновить ADR в хабе `cybercity/adr/` (индекс —
   [`adr/README.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/README.md)).
2. Сослаться на него из `docs/ARCHITECTURE.md`.
3. Старые ADR помечать `Superseded`, а не удалять.

## Troubleshooting

### `cargo run` падает на чтении конфига

Убедитесь, что путь существует и TOML валиден:

```bash
cargo run --bin clite -- config/local.toml
```

`Config::load` требует непустые `target_id` и `bind_ip` (или env
`CLITE_TARGET_ID`/`CLITE_BIND_IP`) и валидный дескриптор.

### Порт не биндится

MVP биндит только `tcp/`-порты; `udp/` не поддерживается. Порты <1024 требуют root;
для локального деплоя используйте high-порты (8080/8443). Проверьте, что порт
не занят.

## Связанные документы

- [`AGENTS.md`](../AGENTS.md) — правила для AI-агентов.
- [`docs/ARCHITECTURE.md`](ARCHITECTURE.md) — внутренняя архитектура + поток данных.
- [`cybercity/adr/`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/) — архитектурные решения (все ADR в хабе).
