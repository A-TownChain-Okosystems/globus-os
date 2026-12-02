# Build Dependencies

Dokumentiere Rust toolchain, workspace members/exclusions, target triples, features, build scripts, linker scripts, boot image builder, firmware tools, external crates und reproducibility constraints.

Root `Cargo.toml` schließt `modules/atc-shivacore/boot` bewusst aus dem Stable Workspace aus; der Image-Builder benötigt einen separaten Nightly-Buildpfad. Diese Trennung bei Buildänderungen erhalten und CI-Workflows auf exakte Targets abstimmen.