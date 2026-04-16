# ⚡ VeloKV

> A lightweight, async key-value store built in Rust — think Redis, but as a learning project that's actually going somewhere.

![Status](https://img.shields.io/badge/status-work%20in%20progress-yellow)
![Language](https://img.shields.io/badge/language-Rust-orange)
![Runtime](https://img.shields.io/badge/async-Tokio-blue)
![License](https://img.shields.io/badge/license-MIT-green)

---

## What is this?

VeloKV is a TCP-based, in-memory key-value store I'm building from scratch in Rust.  
The goal is to understand how tools like Redis actually work under the hood — concurrency, network I/O, persistence, protocol design — by building one myself rather than just reading about it.

It's not production-ready. It's not trying to replace Redis. It's a project I'm genuinely enjoying working on.

---

## Current State

> **Honest summary:** the core server loop works and can handle concurrent clients. Only `SET` is wired up end-to-end right now — `GET` and `DELETE` exist in the logic layer but aren't yet reachable through the protocol parser. That's the very next thing on my list.

### ✅ What works today

- **Async TCP server** — built on [Tokio](https://tokio.rs/), accepts multiple connections concurrently
- **Thread-safe in-memory store** — backed by [`DashMap`](https://docs.rs/dashmap), no `Mutex` bottleneck
- **`SET` command** — clients can store key-value pairs over a raw TCP connection
- **Concurrent client handling** — each connection gets its own `tokio::spawn` task
- **Command abstraction** — `Get`, `Set`, `Delete` are modelled as a proper `Command` enum with a central dispatch method on `Server`

### 🔧 Partially implemented

- **`GET` and `DELETE`** — the handler logic is written and works correctly, but the protocol parser doesn't route to them yet. This is literally the next commit.

### 📋 Planned (not started)

- [ ] Full protocol parser covering `GET`, `DELETE`, and eventually more commands
- [ ] TTL / key expiration
- [ ] Persistence to disk (planned to use `serde_json` — dependency already in `Cargo.toml`)
- [ ] A proper wire protocol (considering RESP compatibility for Redis client interop)
- [ ] Basic authentication
- [ ] Benchmarks comparing throughput against Redis under similar conditions
- [ ] Tests — both unit and integration

---

## Architecture (so far)

```
Client (TCP)
    │
    ▼
TcpListener (Tokio)
    │  accept()
    ▼
tokio::spawn ──► handle_connection()
                      │
                      │  parses raw text commands
                      ▼
                 Server::handle_command(Command)
                      │
                      ▼
                 DashMap<String, String>  (shared via Arc)
```

The `Server` struct wraps the `DashMap` behind an `Arc` so it can be cheaply cloned across tasks without copying data. `DashMap` handles the internal sharding, so we get concurrent reads/writes without a global lock.

---

## Getting Started

You'll need Rust installed (`rustup` is the easiest way).

```bash
git clone https://github.com/yourusername/async-kv-store
cd async-kv-store
cargo run
```

The server starts on `127.0.0.1:6379`. Connect with `netcat`:

```bash
nc 127.0.0.1 6379
SET mykey hello
# → Stored successfully
```

> Note: only `SET` works from the client side right now. `GET` and `DELETE` will return an "Unknown command" response until the parser is updated.

---

## Milestones

| # | Goal | Status |
|---|------|--------|
| 1 | Async TCP server that accepts connections | ✅ Done |
| 2 | Thread-safe in-memory store with `DashMap` | ✅ Done |
| 3 | `SET`, `GET`, `DELETE` fully wired through the protocol | 🔧 In progress |
| 4 | Persistance to disk between restarts | 📋 Planned |
| 5 | TTL support | 📋 Planned |
| 6 | RESP protocol compatibility | 📋 Planned |
| 7 | Benchmarks | 📋 Planned |

---

## Why Rust?

A few reasons:

- I wanted to actually feel the ownership model rather than just read about it
- The `async`/`await` story in Rust is genuinely interesting — Tokio's model is different enough from Node or Go to be worth exploring
- It forces you to think carefully about where data lives and who owns it, which turns out to be really relevant when you're building something that's supposed to handle many clients at once

The `Arc<DashMap<...>>` pattern in this project is a good example — once I understood why that combination works (cheap cloning of the pointer, concurrent access without a mutex), something clicked about how shared state in async Rust actually feels natural once you've accepted its rules.

---

## What I've learned so far

- How Tokio's task model works and why `tokio::spawn` requires `'static + Send`
- The difference between `Mutex<HashMap>` and `DashMap` in pratice (DashMap shards internally, so readers don't block each other)
- How `AsyncBufReadExt` and `split()` on a `TcpStream` let you handle reads and writes independently without fighting the borrow checker
- Why `serde` is listed as a dependency already even though persistence isn't done yet — I stubbed it in so the future commit is smaller

---

## Contributing

It's a personal project for now, but if you spot something obviously wrong or have thoughts on the protocol design — open an issue, I'm happy to talk through it.

---

## License

MIT
