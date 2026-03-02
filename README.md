# ArbitrageHunter 🎯

<div align="center">

[![Rust](https://img.shields.io/badge/Rust-1.85+-dea584?style=flat&logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

**Crypto arbitrage opportunity detector**

</div>

## Overview

ArbitrageHunter scans multiple cryptocurrency exchanges in real-time to detect arbitrage opportunities. Buy low on one exchange, sell high on another.

## Features

| Feature | Description |
|---------|-------------|
| ⚡ **Real-time** | Live price monitoring |
| 📊 **Multi-Exchange** | Binance, Coinbase, Kraken |
| 🎯 **Opportunity Detection** | Auto-calc profit potential |
| 💰 **Profit Calculator** | Calculate exact profits |

## Quick Start

```bash
# Scan for opportunities
arbitragehunter scan --pairs BTCUSDT,ETHUSDT --min-profit 0.1

# Show prices
arbitragehunter prices --pair BTCUSDT

# Calculate arbitrage
arbitragehunter calc --buy binance --sell kraken --pair BTCUSDT --amount 1000
```

## Usage

### Scan Mode
```bash
arbitragehunter scan -p BTCUSDT,ETHUSDT -m 0.5 -i 10
```
- `-p, --pairs` - Trading pairs to check
- `-m, --min-profit` - Minimum profit threshold (%)
- `-i, --interval` - Update interval (seconds)

### Prices Mode
```bash
arbitragehunter prices -p ETHUSDT
```

### Calc Mode
```bash
arbitragehunter calc -b binance -s coinbase -p BTCUSDT -a 5000
```

## Supported Exchanges

- Binance
- Coinbase
- Kraken

## Supported Pairs

- BTCUSDT, ETHUSDT, SOLUSDT, BNBUSDT

## Architecture

```
arbitragehunter/
├── src/
│   └── main.rs       # All-in-one CLI
├── Cargo.toml
└── README.md
```

## License

MIT License - see [LICENSE](LICENSE)

---

<div align="center">

Built with 🔥 by [Anvil](https://github.com/buildermaleon)

</div>
