# ece

Calibration checks often hide inside notebooks and are hard to reproduce from the command line.

```
cargo run --quiet
```

```
ece: 0.175
```

The command exits successfully when the input passes the check.

```
cargo test
```

No third-party crates are used.

What is not built yet is in [ROADMAP.md](ROADMAP.md): CSV or JSONL input, adaptive binning, and confidence intervals.
