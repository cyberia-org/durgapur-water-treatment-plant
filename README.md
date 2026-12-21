# 💧 Durgapur Water Treatment Plant — Pure Rust + WebAssembly

All-screen responsive (`320px`–`2560px`) facility overview page for **Durgapur Water Treatment Plant** (`Water treatment plant`), built with pure Rust + WebAssembly (`wasm-bindgen`).

- **Live Site**: https://cyberia-org.github.io/durgapur-water-treatment-plant/
- **Verified Location**: `H87P+WG, B-Zone, Durgapur, West Bengal 713205`
- **Google Maps**: https://maps.app.goo.gl/8YNPnAJ9YMhSucoAA
- **COCOMO II.2000 Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) | [Web Report](https://cyberia-org.github.io/durgapur-water-treatment-plant/cocomo.html)

## Workspace

- `crates/wtp-core` — Pure Rust facility metadata, municipal water-treatment process stages, checklist logic, and viewport tier detection (`xs`, `mobile`, `tablet`, `desktop`, `ultrawide`).
- `crates/wtp-wasm` — `wasm-bindgen` exports consumed by `web/app.js`.
- `web/` — Responsive facility UI with self-hosted Google Maps Satellite aerial imagery.
