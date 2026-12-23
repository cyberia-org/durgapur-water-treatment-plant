# COCOMO II.2000 & COCOMO 81 Engineering Report — Durgapur Water Treatment Plant (`cyberia-org/durgapur-water-treatment-plant`)

- **Repository**: `https://github.com/cyberia-org/durgapur-water-treatment-plant`
- **Live Site**: `https://cyberia-org.github.io/durgapur-water-treatment-plant/`
- **Stack**: Pure Rust + WebAssembly (`wasm-bindgen`), Responsive HTML5/CSS3, Self-Hosted Google Maps Satellite Aerial Imagery
- **Cost Rate**: `$11,250 / Person-Month` (`85 INR = 1 USD`, `152 Hours / PM`)

## Executive Summary

| Executive Metric | Code & Configs Only (`830 SLOC`) | All Tracked Text (`861 SLOC`) |
| :--- | ---: | ---: |
| **Codebase Size** | **830 SLOC** (10 files) | **861 SLOC** (13 files) |
| **COCOMO II.2000 — Nominal** | `2.40 PM` · `4.84 mo` · **$26,947** (`22,90,493 INR`) | `2.49 PM` · `4.91 mo` · **$28,056** (`23,84,744 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | `1.13 PM` · `3.82 mo` · **$12,727** (`10,81,800 INR`) | `1.18 PM` · `3.87 mo` · **$13,251** (`11,26,315 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | `0.51 PM` · `2.96 mo` · **$5,724** (`4,86,501 INR`) | `0.53 PM` · `3.00 mo` · **$5,959** (`5,06,520 INR`) |

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | SLOC |
| :--- | ---: | ---: |
| Web Frontend (`web/index.html`, `web/styles.css`, `web/app.js`) | 3 | **531** |
| Rust (`crates/wtp-core`, `crates/wtp-wasm`) | 2 | **221** |
| Manifests & CI/CD (`Cargo.toml`, `crates/*/Cargo.toml`, `.github/workflows/*`) | 5 | **78** |
| Markdown & Metadata (`README.md`, `.gitignore`, `LICENSE`) | 3 | **31** |
| **Code, Configs & Build Subtotal** | **10** | **830** |
| **All Tracked Text Total** | **13** | **861** |

## 2. COCOMO II.2000 & COCOMO 81 Estimates — Code & Configs (`K = 0.830 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.830 | 1.97 | 300.0 | 3.24 | 0.61 | **$22,202** | **18,87,186** |
| Basic COCOMO 81 — Semi-Detached | 0.830 | 2.43 | 370.1 | 3.41 | 0.71 | **$27,393** | **23,28,414** |
| COCOMO II.2000 — Nominal | 0.830 | 2.40 | 364.1 | 4.84 | 0.49 | **$26,947** | **22,90,493** |
| COCOMO II.2000 — Classical Calibrated | 0.830 | 1.13 | 172.0 | 3.82 | 0.30 | **$12,727** | **10,81,800** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.830** | **0.51** | **77.3** | **2.96** | **0.17** | **$5,724** | **4,86,501** |

## 3. COCOMO II.2000 & COCOMO 81 Estimates — All Tracked Text (`K = 0.861 KSLOC`)

| Model | KSLOC | Effort (PM) | Hours (`@152h`) | Schedule (mo) | Team | Cost (USD) | Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.861 | 2.05 | 311.8 | 3.28 | 0.62 | **$23,074** | **19,61,264** |
| Basic COCOMO 81 — Semi-Detached | 0.861 | 2.54 | 385.6 | 3.46 | 0.73 | **$28,542** | **24,26,030** |
| COCOMO II.2000 — Nominal | 0.861 | 2.49 | 379.1 | 4.91 | 0.51 | **$28,056** | **23,84,744** |
| COCOMO II.2000 — Classical Calibrated | 0.861 | 1.18 | 179.0 | 3.87 | 0.30 | **$13,251** | **11,26,315** |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.861** | **0.53** | **80.5** | **3.00** | **0.18** | **$5,959** | **5,06,520** |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **2** attributed AI session(s) and enriched via `gh` for `cyberia-org/durgapur-water-treatment-plant`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/durgapur-water-treatment-plant`](https://github.com/cyberia-org/durgapur-water-treatment-plant) (Public, `298 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **2** |
| **Deduplicated Brain Data** | **0.66 MB** (`671.5 KB`) |
| **Raw Brain On-Disk Footprint** | 0.85 MB (`866.0 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **11,132** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.81 KB/SLOC` (`13.4 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `2.25x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$5,686** (`4,83,322 INR`, `0.51 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.77% share)** | **$3** (`231 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 96.9 KB | 0.09 MB | 14.4% |
| Steps, Tasks & Messages | 55.9 KB | 0.05 MB | 8.3% |
| Scratch Scripts (`scratch/`) | 76.6 KB | 0.07 MB | 11.4% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 442.0 KB | 0.43 MB | 65.8% |

<!-- END_BRAIN_DATA_ADDENDUM -->
