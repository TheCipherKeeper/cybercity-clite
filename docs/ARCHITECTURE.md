# clite — внутренняя архитектура

## Роль в системе

`clite` («container lite») — параметризуемый stub-образ `runtime_kind: lite`
(дефолтный runtime-kind, umbrella
[ADR-0004](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/0004-runtime-kind-vm-container-lite.md)).
Один процесс/контейнер на lite-цель. Живёт **в range-сегменте**
(ненадёжная плоскость) — единственный артефакт системы с таким размещением
([ADR-0001](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/0001-repo-composition.md),
[ADR-0002](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/0002-trust-boundary.md)).

**Делает:** биндит TCP-сокеты по портам дескриптора, отдаёт подключившимся
поддельный баннер (`honeypot.kind`/`fingerprint`), шлёт heartbeat.

**Не делает:** не пишет в Kafka (гости до брокера не достукиваются), не
получает команд от manage напрямую (manage действует через фабрику/гипервизор,
не in-guest — ADR-0002), не мутит инфру, не ведёт scoring. clite пассивен —
наблюдение за ним задача `cybercity-collector`.

## Слои (crates)

```mermaid
flowchart BT
    Core[ccl-core<br/>Descriptor, Config, Lifecycle] --> Node[ccl-node<br/>бинарник clite]
    Core --> Banner[ccl-banner<br/>эмуляция баннеров]
    Banner --> Node
```

- **`ccl-core`** — модель и конфигурация. `Descriptor` (срез runtime-entry
  `engine.json` из data: `id/org_id/name/host/kind/exposure/auth/ports/
  software/honeypot`), enum'ы зеркалят `Literal`'ы data
  (`SvcKind`, `Exposure`, `AuthMethod`, `HoneypotKind`, `HoneypotFingerprint`).
  Валидация: kebab-id, формат портов `tcp/NNNN`|`udp/NNNN`. `Config::load` —
  TOML из path-аргумента + env `CLITE_*`. `Lifecycle` — `watch`-канал
  состояний `Initializing → Active → Stopping`.
- **`ccl-banner`** — чистые функции эмуляции. `banner(desc, port) -> Vec<u8>`
  выбирает эмуляцию по `honeypot.kind` (или `SvcKind`, если honeypot нет) и
  модифицирует по `honeypot.fingerprint`.
- **`ccl-node`** — бинарник `clite`. Грузит конфиг, на каждый `tcp/`-порт
  spawn'ит `TcpListener` на `bind_ip:port`; на `accept` пишет баннер и
  закрывает сокет. Heartbeat-таска — liveness. Graceful shutdown по
  `ctrl_c`.

## Поток данных

clite — пассивная lite-цель: дескриптор доходит до clite, а clite
наблюдается коллектором. В Kafka clite **не** пишет (гости до брокера не
достукиваются, ADR-0002); единственный исходящий «сигнал» — открытый сокет с
баннером + heartbeat.

### Дескриптор → clite

```mermaid
flowchart LR
    Data[cybercity-data<br/>engine.json] -->|артефакт| Manage[cybercity-manage<br/>service-mapping]
    Manage -->|развёртывание и дескриптор| Config[clite<br/>Config::load]
    Config --> Validate[Descriptor::validate]
    Validate --> Bind[прослушивание TCP-портов]
```

1. `cybercity-data` собирает `engine.json` (runtime-entry на сервис:
   `ports`, `software`, `honeypot_profile`, …).
2. `cybercity-manage` деплоит clite per-target и инжектит дескриптор
   (TOML-файл / env `CLITE_*`).
3. `clite` парсит+валидирует дескриптор, биндит TCP-сокеты на `bind_ip:port`.

### clite → наблюдатель (пассивно)

```mermaid
flowchart LR
    Client[сканер или игрок] -->|TCP connect| Clite[clite]
    Clite -->|баннер и закрытие соединения| Client
    Collector[cybercity-collector<br/>out-of-band] -->|banner, socket-reachability, heartbeat| Clite
    Collector -->|подписанный конверт Ed25519| Kafka[Kafka]
    Kafka --> Engine[cybercity-engine]
```

- Подключившийся получает баннер (`honeypot.kind`/`fingerprint`) — единственное,
  что clite «отдаёт».
- `cybercity-collector` наблюдает сокет out-of-band → подписанное событие →
  Kafka → `cybercity-engine`. Канон event envelope — в
  [`cybercity/CONVENTIONS.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/CONVENTIONS.md).
- Движок — регистратор, не симулятор (ADR-0004): всё, что движок знает о
  lite-цели, приходит подписанным наблюдением коллектора, не от clite.

## honeypot

`honeypot` — purpose-флаг из data (ортогонален `runtime_kind`, ADR-0004):
`kind` ∈ {http,ssh,rdp,printer,iot,nas,camera,random}, `fingerprint` ∈
{realistic,default-creds,known-cve,honeypot-banner}. clite исполняет
lite-стаб как наживку: fingerprint/баннер из дескриптора. См. также
[`cybercity/adr/0006-...`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/0006-vulnerability-declarative-overlay-realism.md)
(модель уязвимостей/overlay).

## Реализованное поведение и ограничения

**Реализовано (MVP):**
- Парсинг/валидация дескриптора; enum'ы data; kebab/port-валидация.
- Бинд TCP-сокетов per-port; баннер на accept; graceful shutdown.
- Эмуляция `ssh` (`SSH-2.0-<product>_<version>`) и `http`
  (`HTTP/1.1 200` + `Server`).
- Fingerprint `realistic` (правдоподобный) и `honeypot-banner` (намеренный
  tell: `X-Honeypot`/`CLITE_HONEYPOT`).
- Heartbeat-таска; `Lifecycle`.

**Не реализовано:**
- UDP-порты (MVP биндит только `tcp/`).
- `honeypot.kind` rdp/printer/iot/nas/camera/random возвращают только общий
  идентификационный баннер, без протокольных first-bytes.
- Полноценные протокольные handshake'и (MVP — баннер-only, без чтения
  запроса).
- Fingerprint `default-creds`/`known-cve` — частично/маркер; полноценный
  `vuln_behavior` — следующий шаг (deliverable ADR-0007 §101 → companion
  хаб-ADR + probe-каталог).
- `canary_file` — N/A для lite (fs-зонд относится к container).
- Реальная Docker-сборка/деплой (`Dockerfile` — целевой скелет).

## Связанные документы

- [`docs/DEVELOPMENT.md`](DEVELOPMENT.md) — сборка/тест/линтинг.
- [`AGENTS.md`](../AGENTS.md) — правила работы в репозитории.
- [`cybercity/COMPOSITION.md`](https://github.com/TheCipherKeeper/cybercity/blob/main/COMPOSITION.md) — системный состав и границы.
- [`cybercity/adr/`](https://github.com/TheCipherKeeper/cybercity/blob/main/adr/) — ADR (все в хабе): 0001 состав, 0002 доверительная граница, 0004 runtime_kind, 0007 MVP scope.
