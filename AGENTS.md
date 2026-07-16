# AGENTS.md — правила для AI-агентов и контрибьюторов CyberCity clite

## Авторитет

Общие полномочия, запреты, рабочий и Git-циклы заданы закреплённой методологией
[`TheCipherKeeper/addm`](https://github.com/TheCipherKeeper/addm) на коммите из
`.methodology.yml`. Локальные правила ниже уточняют только устройство `clite`.

## Иерархия документов (от старшего к младшему)

**Над репозиторием** — хаб `cybercity` держит системные документы:

- [`cybercity/COMPOSITION.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/COMPOSITION.md) — канон состава, контрактов, доверительной границы.
- [`cybercity/CONVENTIONS.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/CONVENTIONS.md) — кросс-репо конвенции (язык, скелет репо, ADR-формат, event envelope).
- [`cybercity/adr/`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/) — сквозные ADR (почему 7 репо, доверительная граница, runtime_kind, MVP scope).

**Внутри репозитория:**

1. `AGENTS.md` (этот файл) — операционные правила работы в репозитории.
2. `README.md` — краткое описание и quick start.
3. `docs/` — внутренняя документация (`ARCHITECTURE.md`, `DEVELOPMENT.md`).
4. Код, тесты, конфиги — реализация принятых решений.

Если документы противоречат друг другу, побеждает старший. Любое расхождение —
повод создать новый ADR в хабе (см. ниже «Где живут ADR»).

## Ключевые принципы

- **Range-side ненадёжный артефакт.** `clite` — единственный артефакт системы,
  живущий в range-сегменте (ненадёжная плоскость); он и есть наблюдаемая
  `lite`-цель. Отдельный репо на Rust держит доверительную границу чистой
  (ADR-0002) и даёт образу свой релизный цикл.
- **Пассивный, наблюдаемый — не источник событий.** `clite` выставляет сокет +
  баннер и живёт; в Kafka ничего не пишет (гости до брокера не
  достукиваются, ADR-0002). Наблюдение — задача `cybercity-collector`
  (out-of-band net-зонды: `banner`/`socket-reachability` + `heartbeat`).
  Движок — регистратор, не симулятор (ADR-0004): всё, что движок знает о цели,
  приходит подписанным наблюдением коллектора, не от clite.
- **Параметризуется дескриптором из data.** Дескриптор (порты, software,
  honeypot-профиль) — срез runtime-entry `engine.json` из `cybercity-data`;
  `cybercity-manage` инжектит его per-target при деплое. clite не владеет
  контентом города.
- **`honeypot` — purpose-флаг, ортогонален `runtime_kind`.** Назначение-наживка
  — топологическое свойство в data; clite просто исполняет lite-стаб как наживку
  (fingerprint/баннер из дескриптора). Не отдельный режим (ADR-0004).
- **Стек Rust разделяем с collector.** Возможны общие крейты (event envelope,
  подпись) — пока clite автономен; выделение общих крейт — будущая работа.
- Результат определяют воспроизводимые проверки, а не заявление исполнителя.

## Правила для AI-агентов

### Что агенту МОЖНО

- Писать Rust-код в `crates/` (баннерная эмуляция, lifecycle, конфиг).
- Редактировать `Cargo.toml` зависимости с обоснованием.
- Запускать `cargo build`, `cargo run --bin clite`, `cargo test`,
  `cargo fmt --check`, `cargo clippy -- -D warnings`.
- Обновлять `README.md`, `AGENTS.md`, `docs/` при изменении структуры.

### Чего агенту НЕЛЬЗЯ

- Создавать ADR внутри этого репозитория: все ADR живут только в хабе
  `cybercity/adr/` (см. ADR-0005 и
  [`cybercity/adr/README.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/README.md)).
  Новое архитектурное решение фиксируется в хабе, а не в `docs/`.
- Редактировать ADR хаба без явного указания или создания нового ADR.
- Добавлять зависимости без обоснования в ADR хаба или комментарии.
- Фабриковать реализованное поведение: честно помечать, что есть stub/TODO
  (баннер-only handshake, `vuln_behavior`, UDP-порты, не-ssh/http эмуляции),
  а что — цель.
- Трогать `Cargo.lock`, `config/` и `.gitignore` без явного одобрения.
- Коммитить `target/` и локальные конфигурации с секретами.

## Структура репозитория

```mermaid
flowchart TD
    R[cybercity-clite] --> C[crates]
    C --> Core[ccl-core]
    C --> Banner[ccl-banner]
    C --> Node[ccl-node]
    R --> Config[config/example.toml]
    R --> Docs[docs]
```

Crate-имена `ccl-*` (cyber city lite); бинарник — `clite`; env-префикс —
`CLITE_`.

## Рабочий цикл

1. Прочитать соответствующий ADR (в хабе `cybercity/adr/`) и текущий код.
2. Внести изменения.
3. Запустить `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test --locked`, `cargo build --release --locked --bin clite` и
   закреплённый verifier методологии.
4. Продолжить Git-цикл по методологии и условиям поставленной задачи.

## Где живут ADR

Все архитектурные решения (ADR) живут **только в хабе** `cybercity/adr/` —
сквозные по всем репозиториям. В этом репозитории `docs/adr/` не ведётся
(см. hub
[`adr/0005-adr-centralized-in-hub.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/0005-adr-centralized-in-hub.md)).
Индекс решений —
[`cybercity/adr/README.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/README.md).
Формат ADR — в
[`cybercity/CONVENTIONS.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/CONVENTIONS.md).

## Язык документации

Вся документация и ADR ведутся на русском языке. README может содержать
английские бейджи и ссылки, но основной текст — русский. Английский допустим
только для: бейджей, идентификаторов кода, имён crate'ов, значений поля
`Status:` ADR (`Accepted` / `Superseded` / `Amended`).
