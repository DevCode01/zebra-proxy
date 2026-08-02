# Zebra Proxy

**Rust** · **v0.1.0**

_Word-count CLI: lines, words and bytes from a file or stdin_

---

## Features

- Counts lines, words and bytes (wc-style)
- Reads from a file argument or stdin
- Zero external dependencies

## Installation

```bash
git clone https://github.com/DevCode01/zebra-proxy.git
cd zebra-proxy
```

## Usage

```bash
cargo run -- README.md
# or via stdin:
printf 'hello world\n' | cargo run
```

## Development

```bash
cargo build
cargo test
```

## License

MIT
