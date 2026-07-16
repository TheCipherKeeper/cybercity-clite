# CyberCity — clite

[![Part of CyberCity](https://img.shields.io/badge/CyberCity-composition-blueviolet)](https://github.com/TheCipherKeeper/cybercity)
[![License: MIT](https://img.shields.io/badge/code-MIT-green)](LICENSE)
[![Docs: CC BY 4.0](https://img.shields.io/badge/docs-CC%20BY%204.0-lightgrey)](LICENSE-DOCS)

`clite` («container lite») — параметризуемый автономный образ lite-цели CyberCity.
Реализация `runtime_kind: lite` (дефолтный runtime-kind, см. umbrella
[ADR-0004](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/0004-runtime-kind-vm-container-lite.md)).
Один процесс/контейнер на lite-цель, параметризуется дескриптором сервиса из
[`cybercity-data`](https://github.com/TheCipherKeeper/cybercity-data),
выставляет **реальный сокет** (чтобы `nmap` что-то видел) + **поддельный
баннер** по `honeypot.kind`/`fingerprint`. Пассивно наблюдается коллектором
out-of-band (`banner`/`socket-reachability` + `heartbeat`); сам в Kafka не
пишет — гости до брокера не достукиваются
([ADR-0002](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/0002-trust-boundary.md)).

`clite` — единственный артефакт системы, живущий **в range-сегменте**
(ненадёжная плоскость); поэтому отдельный репо на Rust, разделяющий стек с
[`cybercity-collector`](https://github.com/TheCipherKeeper/cybercity-collector)
([ADR-0001](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/0001-repo-composition.md)).

**Статус: MVP — баннер-only.** Реализованы парсинг/валидация дескриптора, бинд
TCP-сокетов, эмуляция баннера для `ssh`/`http` + fingerprint
`realistic`/`honeypot-banner`, heartbeat, graceful shutdown. Остальные
`honeypot.kind`, полноценные handshake'и и `vuln_behavior` не входят в текущую реализацию (см.
[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)).

## Quick start

```bash
cargo run --bin clite -- config/example.toml
# в другом терминале:
curl -i http://127.0.0.1:8080/   # → HTTP/1.1 200 OK + Server: nginx/nginx 1.25.3
```

Контейнерная форма запускается после копирования `.env.example` в `.env`:

```bash
docker compose up --build
```

Конфиг — TOML (путь первым аргументом) + env-overrideы `CLITE_*`
(`CLITE_TARGET_ID`, `CLITE_BIND_IP`). Дескриптор инжектится `cybercity-manage`
при деплое per-target.

## Документация

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — внутренняя архитектура + поток данных.
- [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) — сборка/тест/линтинг.
- [`AGENTS.md`](AGENTS.md) — правила для AI-агентов и контрибьюторов.

Контрибьютинг — см. [`AGENTS.md`](AGENTS.md) и [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).

Канон состава, контрактов и доверительной границы — в хабе
[`cybercity/COMPOSITION.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/COMPOSITION.md).
Архитектурные решения (ADR) — только в хабе
[`cybercity/adr/`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/)
(ADR-0005); в этом репозитории `docs/adr/` не ведётся.

## Лицензия

- Код: [MIT](LICENSE)
- Документация: [CC BY 4.0](LICENSE-DOCS)
