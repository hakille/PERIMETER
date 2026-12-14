# sdk-web examples

Zero-dependency Node examples, runnable from a clean clone with no
install and no network. All data is fictional, clocks are fixed.

```sh
node sdk-web/examples/01-parse-and-decide.mjs  # parse + scene-mode decide + allow
node sdk-web/examples/02-receipt.mjs           # build/sign/verify receipt + tamper case
node sdk-web/examples/03-ble-and-gatt.mjs      # 10-byte BLE codec + GATT framing/chunking
```

Each exits 0 and prints human-readable output. Example 2's tamper case
prints an explicit `FAILED (expected)` line — that failure is the
demonstration; the script itself exits non-zero only if a tampered
receipt ever verified. Examples import the public API only
(`../src/index.js`), and `npm test` in `sdk-web/` runs all three.
