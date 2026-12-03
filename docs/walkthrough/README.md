# Forma Architecture Walkthrough

This directory contains the versioned isometric architecture walkthrough for `wrong-nebula/forma` (`v0.4.2`), rendered with Isodia from the checked-in source model.

## Views

| Step | View | Card | Focus |
| --- | --- | --- | --- |
| 1 | System Overview | [overview.png](cards/overview.png) | Callers, four runtime surfaces, shared pure-Rust core, and verified 3D/2D outputs. |
| 2 | Kernel and Invariant Gate | [kernel.png](cards/kernel.png) | Parsing, `O(1)` `Arc<PolyMesh>` snapshotting, BVH CSG, `MeshInvariants` gate, and auto-rollback. |
| 3 | Core vs Opt-In Crates | [surfaces.png](cards/surfaces.png) | Four Cargo `default-members` vs opt-in `forma-wasm` and `forma-server` (`scratch` image). |
| 4 | Transactional Agent Loop | [transactions.png](cards/transactions.png) | Four MCP tools (`789` `o200k` tokens), on-demand `inspect(topic)` Tier-1 specs, and `tx` checkpoints. |

### 1. System Overview

![System overview](cards/overview.png)

### 2. Kernel and Invariant Gate

![Kernel and invariant gate](cards/kernel.png)

### 3. Core vs Opt-In Crates

![Core vs opt-in crates](cards/surfaces.png)

### 4. Transactional Agent Loop

![Transactional agent loop](cards/transactions.png)

## Files and integrity check

- [`forma.isoflow.json`](forma.isoflow.json): Editable multi-view Isoflow diagram source with embedded bundled icons.
- [`forma.walkthrough.json`](forma.walkthrough.json): Walkthrough narrative manifest mapping steps to views and focal components.
- [`forma-v1.json`](forma-v1.json): Trimmed, publication-ready walkthrough snapshot.
- [`SHA256SUMS`](SHA256SUMS): SHA-256 checksums covering all JSON artifacts and rendered PNG cards.

Verify checksums locally:

```bash
cd docs/walkthrough && sha256sum -c SHA256SUMS
```

Read the accompanying architectural explanation in [Architecture](../explanation/architecture.md).
