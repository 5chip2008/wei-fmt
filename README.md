# wei-fmt

Tiny wei-to-ether formatter for scripts and cron jobs. It never touches floats: wei is parsed as an integer, split at 10^18, and printed with trailing zeroes trimmed.

## Behavior

- Input is one unsigned wei value, digits only.
- Whitespace around the argument is ignored.
- Output is an exact decimal ether string, no unit suffix.
- Whole ether amounts print without a decimal point.
- Fractional parts are zero-padded to 18 places, then right-trimmed.
- Values above `u128::MAX` fail instead of wrapping.
- Non-digit characters and empty input exit with status 2.

Examples:

```sh
weifmt 1234500000000000000
# 1.2345

weifmt 1
# 0.000000000000000001

weifmt 5000000000000000000
# 5
```

## Cron use

Pipe values from a log or accounting job:

```sh
0 3 * * * /usr/local/bin/weifmt "$(cat /var/lib/job/pending.wei)" >> /var/log/ether.log
```

Keep the command simple: one argument, one line of output, no files touched.

## Build and test

```sh
cargo build --release
cargo test
```

The binary is `weifmt`; the crate has no dependencies and no build script.

Known caveat: `u128` covers realistic Ethereum amounts but not arbitrary precision. Use a string-based tool if you need to format values beyond `340282366920938463463374607431768211455` wei.
