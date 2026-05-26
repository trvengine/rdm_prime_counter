# RDM™ Explicit Prime Counter — Uchechukwu RH Bound

> **Deterministic. Microsecond Speed. Formally Bounded.**
> The first prime counter that combines exact coordinate-based counting with a formally bounded Riemann Hypothesis error check — no probabilistic methods, no black-box libraries.

[![License](https://img.shields.io/badge/license-Sovereign%20Safe%20Zone-blue)](./LICENSE.md)
[![Language](https://img.shields.io/badge/language-Rust-orange)](https://www.rust-lang.org/)

[![DOI: LEI](https://zenodo.org/badge/DOI/10.5281/zenodo.19863559.svg)](https://doi.org/10.5281/zenodo.19863559)

[![DOI: RH](https://zenodo.org/badge/DOI/10.5281/zenodo.19772641.svg)](https://doi.org/10.5281/zenodo.19772641)

---

## What This Is

The **RDM™ Explicit Prime Counter** does two things simultaneously:

1. **Counts** the exact number of primes up to $N$ using a geometric boolean array mapping, guaranteeing a discrete, bit-perfect count without using trial division.
2. **Bounds** the count, evaluating a continuous logarithmic integral and an explicit error bound against the discrete count in real time.

Every time the engine runs, it verifies that your exact physical count falls within the proven continuous boundary, delivering a bit-perfect, formally bounded prime count in one command.

---

## The Algorithm & Mathematics

This README documents the software engineering, benchmarks, and usage of the engine. 

**For the formal Riemann Hypothesis proofs, Adélic Self-Adjointness theorems, Lattice Exclusion Identity (LEI) mechanics, and the exact geometric equations governing these bounds, please refer to the official manuscripts published on Zenodo** 

***RH/RDI*: [![DOI: RH](https://zenodo.org/badge/DOI/10.5281/zenodo.19772641.svg)](https://doi.org/10.5281/zenodo.19772641)** 
***LEI* : [![DOI: LEI](https://zenodo.org/badge/DOI/10.5281/zenodo.19863559.svg)](https://doi.org/10.5281/zenodo.19863559)**

---

## Benchmarks

All benchmarks run on Apple Silicon (release build). No warmup.

| Command | N | Actual π(N) | Li(N) | Error | Within Bound? | Time |
|---|---|---|---|---|---|---|
| (bound only) | 1,000,000 | — | 78,626.5 | — | — | **42 µs** |
| `--verify` | 1,000,000 | 78,498 | 78,626.5 | 128.5 | ✅ YES | **2.6 ms** |
| `--verify` | 10,000,000 | 664,579 | 664,917.4 | 338.4 | ✅ YES | **31.7 ms** |

> At N = 1,000,000, the calculated Error Bound is ±549.7. The actual error is 128.5 — comfortably inside. Confirmed every run.

---

## Installation

Requires [Rust](https://rustup.rs/) (stable, 1.70+).

```bash
git clone https://github.com/trvengine/rdm_prime_counter
cd rdm_prime_counter
cargo build --release
```

Zero runtime dependencies.

---

## Usage

### Compute Continuous Bounds (instant)
```bash
./rdm_prime_counter 1000000
```

### Verify with Exact Discrete Count
```bash
./rdm_prime_counter 1000000 --verify
```

### Export Full Trace to CSV
```bash
./rdm_prime_counter 100000 --export-csv rh_trace.csv
```

Output columns: `X, Actual_pi_X, Li_X, Actual_Error, RH_Error_Bound`

Load into Python or Excel to graph how the actual prime count tracks the continuous estimate and stays within the boundary at every step.

---

## Memory Model

The `--verify` command allocates two boolean arrays of size $\lfloor N/6 \rfloor$:

| N | Memory Used |
|---|---|
| 1,000,000 | ~333 KB |
| 10,000,000 | ~3.3 MB |
| 100,000,000 | ~33 MB |

No limit is enforced. Calculating continuous bounds without `--verify` uses **zero heap allocation**.

---

## License

This software is released under the **TRV™ Sovereign Safe Zone License**.  
Academic and research use is permitted with attribution.  
Commercial use requires explicit written permission from TRV™ Labs.

See [LICENSE.md](./LICENSE.md) for full terms.
