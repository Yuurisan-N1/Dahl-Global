<div align="center">

<img width="100%" alt="header" src="https://capsule-render.vercel.app/api?type=waving&height=210&text=Dahl%20Global%20Bot&fontAlign=50&fontAlignY=36&fontSize=56&desc=Auto%20Signup%20%7C%20Token%20Grant%20%7C%20API%20Key%20%7C%20Batch%20Create&descAlign=50&descAlignY=58"/>

<img alt="typing" src="https://readme-typing-svg.demolab.com?font=Inter&size=18&duration=3000&pause=650&center=true&vCenter=true&width=900&lines=Auto+Signup+%7C+Turnstile+Solver;Token+Grant+%7C+API+Key+Creation;Chat+Verification+%7C+apikey.txt;Batch+Create+%7C+Probe+%7C+Proxy+Support"/>

<p>
  <img alt="rust" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white"/>
  <img alt="platform" src="https://img.shields.io/badge/Platform-Dahl%20Global-111111"/>
  <img alt="build" src="https://github.com/Yuurisan-N1/Dahl-Global/actions/workflows/build.yml/badge.svg"/>
  <img alt="proxy" src="https://img.shields.io/badge/Proxy-Supported-111111"/>
  <img alt="author" src="https://img.shields.io/badge/by-Yuurisandesu-111111"/>
</p>

<p>
  <b>Dahl Global Bot</b> is an account automation client for Dahl Global.<br/>
  It signs up a fresh account through the Turnstile solver, funds the new API key with the full token grant, verifies the key with a live chat request, and appends it to <code>apikey.txt</code>. Use create mode to register any number of accounts in one run, and run mode to keep every stored account funded and verified on a schedule.<br/>
  Built and distributed by <b>Yuurisandesu</b>.
</p>

</div>

---

## Table of Contents

- [Requirements](#requirements)
- [Installation](#installation)
- [Configuration](#configuration)
- [Running the Bot](#running-the-bot)
- [Run Modes](#run-modes)
- [Features](#features)
- [File Structure](#file-structure)
- [Disclaimer](#disclaimer)

---

## Requirements

- Git
- A supported platform: Linux x86_64, Windows x86_64, or macOS Apple Silicon

No compiler or runtime is needed to run the prebuilt binary.

---

## Installation

**Clone the repository:**

```bash
git clone https://github.com/Yuurisan-N1/Dahl-Global.git
cd Dahl-Global
```

**Download the binary for your platform from the latest release:**

https://github.com/Yuurisan-N1/Dahl-Global/releases/latest

| File | Platform | Link |
|---|---|---|
| `dahl-bot-linux-x86_64` | Linux x86_64 | [Download](https://github.com/Yuurisan-N1/Dahl-Global/releases/latest/download/dahl-bot-linux-x86_64) |
| `dahl-bot-macos-aarch64` | macOS Apple Silicon | [Download](https://github.com/Yuurisan-N1/Dahl-Global/releases/latest/download/dahl-bot-macos-aarch64) |
| `dahl-bot-windows-x86_64.exe` | Windows x86_64 | [Download](https://github.com/Yuurisan-N1/Dahl-Global/releases/latest/download/dahl-bot-windows-x86_64.exe) |

Place the downloaded binary in the same folder as `proxy.txt`, `config.json`, and `solver/solver.yaml`.

**Linux / macOS, mark executable:**

```bash
chmod +x dahl-bot-linux-x86_64
```

---

## Configuration

### 1. Proxy (proxy.txt)

Fill `proxy.txt` with proxies, one per line, before the first run:

```
http://user:pass@host:port
socks5://user:pass@host:port
```

> The signup endpoint rate limits a bare address, so an empty `proxy.txt` will stall a batch create run. Fill this file before running `create` for more than one account.

### 2. Bot Settings (config.json)

`sleep_seconds` controls how many seconds the bot waits between cycles. The value is clamped between 60 and 86400 seconds. The default is 3600 (one hour). If `config.json` is missing it is created automatically.

### 3. Solver (solver/solver.yaml)

`solver/solver.yaml` holds the Turnstile solver endpoint used during signup. The default URL is already set:

```yaml
solver:
  url: https://solver.wtaniago.cv
```

---

## Running the Bot

Make `run.sh` executable first (Linux / macOS):

```bash
chmod +x run.sh
```

Then choose a mode:

```bash
./run.sh create <n>     # mint n accounts, fund, verify, append every key to apikey.txt, then sleep and repeat
./run.sh run            # refresh every stored account and its key on a schedule
./run.sh bg <n>         # create in background, logs to dahl-bot.log
./run.sh screen         # run in a detached screen session
./run.sh stop           # stop the background or screen session
./run.sh probe          # check the signup gate, the solver, and a stored key
./run.sh selftest       # offline checks, no network
./run.sh check          # read every input file and report the counts
```

For background mode, tail the log anytime:

```bash
tail -f dahl-bot.log
```

For screen mode, attach anytime:

```bash
screen -r dahl-bot
```

Press `Ctrl+C` once to stop the bot cleanly when running in foreground.

### Manual run

```bash
# Linux / macOS
./dahl-bot-linux-x86_64 create 10

# Windows
.\dahl-bot-windows-x86_64.exe create 10
```

---

## Run Modes

| Mode | Command | Description |
|---|---|---|
| create | `./run.sh create <n>` | Mint n accounts, fund, verify, append every key to apikey.txt, then sleep and repeat |
| enroll | `./run.sh enroll <n>` | Older name for create |
| run | `./run.sh run` | Refresh every stored account and its key on a schedule |
| bg | `./run.sh bg <n>` | Same as create but in background with log file |
| screen | `./run.sh screen` | Same as run in a detached screen session |
| probe | `./run.sh probe` | Check the signup gate, the solver, and a stored key |
| selftest | `./run.sh selftest` | Offline checks, no network |
| check | `./run.sh check` | Read every input file and report the counts |
| stop | `./run.sh stop` | Stop background or screen session |
| build | `./run.sh build` | Build from source (requires full Rust toolchain) |

A single `create` or `enroll` call accepts a count of up to 500 accounts. An account that fails for a reason other than a rate limit is retried in place with a thirty second countdown; a rate limited attempt starts fresh on a new account instead.

---

## Features

### Account Signup
A fresh account is registered with a randomly generated username under the `dhl` prefix. The signup request includes a Turnstile token solved automatically through the solver endpoint in `solver/solver.yaml`.

### Token Grant
Immediately after signup the new API key is funded with the full token grant. The granted balance is checked against the key's reported state before the account is accepted.

### Chat Verification
Before the key is saved, the bot sends a live chat request through three rotating models until one answers, confirming the key actually works end to end rather than just existing on paper.

### API Key Collection
Once verified, the key is appended to `apikey.txt` in masked log form, and the full account record, including the username, the device fingerprint, the key, the key id, the user id, and the creation time, is saved to `session.json`.

### Batch Create
Running `create <n>` mints up to 500 accounts one after another, each going through signup, funding, and verification before its key is written. After a full batch the bot sleeps and starts a new batch automatically.

### Account Refresh
Running `run` reads every account already stored in `session.json`, re-establishes its session, tops up the key if its balance has run out, and re-verifies it with a chat request, keeping every stored key usable over time.

### Probe Mode
Probe checks the public model list, reads whether the signup gate currently requires a human check, and verifies the first stored key if one exists, without creating any new account.

### Proxy Support
Proxies are loaded from `proxy.txt` and assigned to accounts by position. An empty proxy list is accepted but will cause a batch create run to stall under the signup endpoint's rate limit.

### Auto Countdown
Between accounts within a batch and between full cycles, the bot shows a live countdown before continuing.

---

## File Structure

```text
Dahl-Global/
├── .github/
│   └── workflows/
│       └── build.yml                    # CI (not triggered, three gitignored source files break the build)
├── assets/
│   ├── icon.ico                         # Windows binary icon
│   └── icon.png                         # App icon
├── solver/
│   └── solver.yaml                      # Turnstile solver endpoint URL
├── src/
│   ├── cli/
│   │   ├── create.rs                    # Create mode: batch account mint loop with retry and countdown
│   │   ├── dispatch.rs                  # CLI command router: create, enroll, run, probe, selftest, check
│   │   ├── mod.rs
│   │   ├── probe.rs                     # Probe mode: signup gate, solver, and stored key check
│   │   └── selftest.rs                  # Offline self-test checks
│   ├── gauge/
│   │   ├── boot.rs                      # Public model list reachability check
│   │   ├── mod.rs
│   │   └── probe.rs                     # Chat verification: rotates models until one answers
│   ├── hatch/
│   │   ├── begin.rs                     # Signup and sign-in request builders
│   │   ├── jar/
│   │   │   ├── imprint.rs               # Browser device fingerprint generator
│   │   │   ├── mod.rs
│   │   │   └── session.rs               # session.json row model, read, and append
│   │   └── mod.rs                       # Username generator
│   ├── job/
│   │   ├── mod.rs
│   │   ├── onboard.rs                   # Per-account pipeline: signup, fund, verify, save
│   │   └── run_loop.rs                  # Refresh loop: re-login, top up, re-verify every stored account
│   ├── ledger/
│   │   ├── grant.rs                     # Token grant allocation and key state check
│   │   └── mod.rs
│   ├── net/
│   │   ├── client.rs                    # HTTP client with cookie jar (distributed separately)
│   │   ├── endpoint.rs                  # API endpoint path constants
│   │   ├── gate.rs                      # Turnstile solver gateway client (distributed separately)
│   │   ├── mod.rs
│   │   └── proxy.rs                     # Proxy loader, picker, and masked display
│   ├── support/
│   │   ├── banner.rs                    # ASCII banner and terminal title
│   │   ├── cfg/
│   │   │   ├── loader.rs                # Setup loader: config, proxy list, and key list
│   │   │   ├── mod.rs
│   │   │   └── schema.rs                # Config schema, sleep setting, and validation
│   │   ├── consts/
│   │   │   ├── app.rs                   # File names, grant size, chat models, and retry constants
│   │   │   ├── mod.rs
│   │   │   └── net.rs                   # Base URLs and headers (distributed separately)
│   │   ├── error.rs                     # Error types and result alias
│   │   ├── log/
│   │   │   ├── format.rs                # Colored log helpers, countdown, and key masking
│   │   │   ├── init.rs                  # Signal handler setup
│   │   │   └── mod.rs
│   │   └── mod.rs
│   └── main.rs                          # Entry point and mode dispatch
├── .gitignore
├── build.rs                             # Build script: embeds icon into Windows binary
├── Cargo.lock
├── Cargo.toml                           # Project manifest and dependencies
├── config.json                          # Sleep duration setting
├── HOWTO.txt                            # Quick start guide
├── LICENSE                              # License file
├── Makefile                             # make targets: build, release, run, start, clean, size
├── proxy.txt                            # Proxy list, fill before the first batch run
├── README.md                            # This file
├── run.sh                               # Run helper: create, enroll, run, bg, screen, probe, selftest, check, stop, build
├── apikey.txt                           # Collected API keys, one per line (auto-generated)
└── session.json                         # Account username, fingerprint, key, and device cache (auto-generated)
```

---

## Disclaimer

This tool is built for educational and technical exploration purposes. Use it wisely and at your own responsibility.

---

<div align="center">
<img width="100%" alt="footer" src="https://capsule-render.vercel.app/api?type=waving&height=120&section=footer"/>
</div>