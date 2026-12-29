# Shambhala

Rust workspace for festival parking and spatial workflows. It contains a domain model, spatial computations, an ODIN map model, API and UI components, and organelle adapters.

**Status:** development reconstruction, not a recovered byte-identical original or verified production deployment. See [PRESERVATION.md](PRESERVATION.md) for the provenance boundary.

## Build from a clean checkout

The workspace references the public Lucidota organelle host and manifest crates through sibling paths. Check out the exact reviewed dependency revision rather than a moving branch.

```sh
git clone https://github.com/mfspxz/lucidota-shambhala.git shambhala
git clone https://github.com/mfspxz/lucidota-organelles.git organelles
git -C organelles checkout b5a0f4b149e58ec8c37aca15995075768b0c9356
cd shambhala
rustup toolchain install 1.101.0 --profile minimal
cargo +1.101.0 check --workspace --all-targets --locked
cargo +1.101.0 test --locked -p sham_domain -p sham_spatial -p sham_odin -p sham_api -p sham_webui
```

The workspace check and these five package suites (186 tests) were exercised locally against the pinned sibling checkout. They do not establish readiness of the complete UI deployment, live integrations, or all other test suites.

## Workspace orientation

- `sham_domain`: festival parking domain types and mutation receipts
- `sham_spatial`, `sham_odin`: spatial/map computations
- `sham_api`, `sham_webui`: API and embedded UI components
- Other `crates/sham_*` members: offline, routing, layers, services and adapters

The existing [MIT license](LICENSE) applies as recorded in this repository.
