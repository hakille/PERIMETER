# PERIMETER normative parser test vectors

`parser-vectors.json` is the standalone, implementation-neutral vector
suite for the PERIMETER signal and graduated receipt (PERIMETER-3,
mandatory per-flag `flags_honoured`) JSON parsers (spec-hardening
I-21, issue #10). A third-party implementation (camera vendor, glasses
runtime, another SDK) can run it without reading the reference code.

## Honest state

PERIMETER is pre-adoption: zero adopters, zero pilots, no APK, no
real-radio BLE test. v1 semantics are **scene mode** — a valid signal
blurs every detected face in the scene; per-person protection is a v2+
research roadmap, never a v1 promise. These vectors pin parser
behaviour only; passing them does not make a device "compliant" in any
certified sense (no certification exists).

## Format

```jsonc
{
  "schema": "perimeter-parser-vectors-v1",
  "canonical": "signal v3 length-prefixed; graduated receipt PERIMETER-3 / canonical v4 (pre-graduation receipts and signatures are invalid)",
  "signal_vectors": [
    {
      "id": "duplicate-key-top",
      "rule": "I-04 duplicate keys rejected",
      "input": "{\"version\":\"PERIMETER-1\",...}",   // exact bytes to feed the parser
      "expect": {
        "accept": false,
        "error_class": "invalid-json",   // semantic class, implementation-neutral
        "js_code": "INVALID_JSON",       // sdk-web PerimeterError.code (reference)
        "rust_error": "InvalidJson"      // perimeter-core Error variant (reference)
      }
    }
  ],
  "receipt_vectors": [ /* same shape */ ]
}
```

- `input` is the exact string to feed your parser (UTF-8). Do not
  re-serialize it first — several vectors exist precisely because
  re-serialization hides the defect (duplicate keys, float literals
  like `1798762500.0`, trailing garbage, unescaped control chars).
- `accept: true` means parse **and** structural validation succeed.
  Clock validity is separate (see below). Extra `expect` fields
  (`subject`, `flags`, `allow_count`, `sig_alg`, `public_key`, `clock`,
  `place_key`) pin the normalized result.
- `accept: false` pins the semantic `error_class`. Your implementation
  should reject for that reason; `js_code`/`rust_error` are the exact
  reference codes the two reference runners assert.

## Running against another implementation

For each vector: feed `input` to your signal (or receipt) parser,
compare accept/reject and, on reject, the error class. Report
`passed/total` per section. The reference runners are:

- JS: `node --test sdk-web/test/sdk.test.mjs` (test "Parser vectors…")
- Rust: `cargo test -p perimeter-core --test parser_vectors_and_clock`

Both read this same file — it is the single source of truth, pinned on
both sides. If the two references ever disagree, that is a bug in one
of them, not a vector to edit quietly.

## Versioning

Vectors are normative for canonical **v3**. Signatures made over the
pre-hardening canonical forms (v1/v2 separator strings) are invalid and
no vector will accept them as signed. Adding vectors is backwards
compatible; changing an existing vector's expectation is a spec change
and must move spec + reference code + vectors together.

## Clock tolerance (I-17) — not in these vectors

Parser acceptance does not include clock validity. Honouring devices
and receipt verification apply a normative **±120 s inclusive**
tolerance to the validity window (`issued_at`/`expires_at`): valid iff
`now + 120 >= issued_at` and `now <= expires_at + 120` (±119/±120 s
valid, ±121 s invalid). Tolerance never extends the 1 h maximum signal
lifetime, never widens an `allow` exemption (`until` is exact), and
never applies to signature validity. Receipts declare
`clock: "trusted"|"untrusted"` and `place_key: "verified"|"unverified"`;
absent declarations read as `untrusted`/`unverified` and verifiers must
surface them (warnings), never pass them silently. Boundary tests live
in the two reference runners named above.
