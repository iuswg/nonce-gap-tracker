# nonce-gap-tracker

Reads JSONL transactions, indexes nonces per address, and reports missing or duplicated nonces for one account. Built with Rust's standard library only.

```jsonl
{"address":"0xabc","nonce":0,"hash":"0x01"}
{"address":"0xabc","nonce":2,"hash":"0x02"}
```

```sh
cargo run -- txs.jsonl --address 0xabc
```

The command exits 0 when the sequence is clean, 1 when gaps or duplicates are present, and 2 on input errors.
