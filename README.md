# ece

Calibration checks often hide inside notebooks and are hard to reproduce from the command line.

```
cargo run --quiet
```

```
ece: 0.175
```

## How it works

The program places each probability in an equal-width confidence bin, compares the bin's mean confidence with its observed accuracy, and weights that gap by the number of samples in the bin. It adds those weighted gaps into the reported expected calibration error.

```
cargo test
```

No third-party crates are used.

Further work is tracked in [ROADMAP.md](ROADMAP.md).
