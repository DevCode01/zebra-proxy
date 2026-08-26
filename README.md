# Zebra Proxy

**Rust** · **v0.1.0**

_Word-count CLI: lines, words and bytes from a file or stdin_

---

## Features

- Counts lines, words and bytes (wc-style)
- Reads from a file argument or stdin
- Pure standard library, no external crates

## Installation

```bash
git clone https://github.com/DevCode01/zebra-proxy.git
cd zebra-proxy
cargo build --release
```

## Usage

```bash
cargo run -- README.md
# or via stdin:
printf 'hello world\n' | cargo run
```

## How it works

Reads the whole input into memory (from the file argument or stdin), then
splits it into lines and whitespace-delimited words. The three counts are
printed right-aligned in the classic `wc` format, with the source labeled as
the filename or `(stdin)`.

## Options

- `file` - path to the file to count (reads stdin if omitted)

## Example

```bash
$ cargo run -- README.md
      62      302     1912 README.md
```

## License

MIT
