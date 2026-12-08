# `sculta-tex` — Opt-In Pure-Rust Procedural PBR & Geometry Map Baking Plugin

`sculta-tex` is an optional companion crate, CLI binary, and stdio MCP server for [Sculta](../../README.md) (following the same opt-in workspace pattern as [`sculta-print`](../sculta-print/) and [`sculta-cad`](../sculta-cad/)). It is **excluded from `workspace.default-members`**, so core `sculta`, `sculta-mcp`, and `sculta.wasm` incur **0 bytes** of binary overhead, **0 tokens** of core MCP schema overhead, and **0 new external crates**.

## Architecture

| Module | Capability |
|---|---|
| `tangent` | Pure-Rust MikkTSpace-style per-corner tangent generator (`TANGENT` `VEC4<f32>`, angle-weighted, seam-split, right-handed glTF 2.0 convention). |
| `baker` | UV-space geometry map baker rasterizing object-space `position`, smooth `normal`, `tangent`, BVH hemisphere-raytraced Ambient Occlusion (`ao`), exact 3D feature-edge distance `edge_wear` & `cavity`, normalized `height_z`, plus multi-pass UV island margin dilation. |
| `noise` | Deterministic 3D object-space Perlin gradient, FBM, ridged multifractal, domain-warped FBM, 3D Worley/Voronoi cellular, anisotropic brushed grain, and micro-scratches (zero UV seams). |
| `materials` | 10 composable geometry-aware PBR smart material presets (`rusted_steel`, `painted_metal`, `brushed_steel`, `weathered_copper`, `anodized_aluminum`, `rally_paint`, `cast_iron`, `concrete`, `oak_wood`, `rubber_tire`) synthesizing sRGB Albedo, packed glTF ORM (`R=AO, G=Roughness, B=Metallic`), and finite-difference tangent-space Normal maps. |
| `export_glb` | Self-contained multi-node glTF 2.0 `.glb` exporter (Y-up metres) with `POSITION`, `NORMAL`, `TEXCOORD_0`, `TANGENT`, `baseColorTexture`, shared ORM (`occlusionTexture` + `metallicRoughnessTexture`), and `normalTexture`. |
| `preview` | Zero-GPU Cook-Torrance GGX microfacet BRDF + studio hemisphere softbox IBL + tangent-space normal-mapped software preview renderer (`quad`, `iso`, `front`, `back`, `left`, `right`, `top`) with ACES filmic tonemapping. |

---

## Build & Run

```bash
cargo build --release -p sculta-tex
```

### CLI Examples

```bash
# List all built-in procedural PBR presets
sculta-tex presets

# Bake a heavily rusted steel part with edge wear, GLB + individual PNG maps + GGX preview
sculta-tex bake flange.sculta --preset rusted_steel --rust 0.7 --wear 0.5 \
  --res 512 --out flange_rusted.glb --maps-dir ./flange_maps --preview flange_pbr.png

# Bake a multi-part scene with automatic per-part preset inference (and overrides)
sculta-tex bake car.glb --preset auto --part body=rally_paint --part rims=brushed_steel \
  --res 512 --out car_pbr.glb --preview car_pbr_quad.png --view quad
```

### Opt-In MCP Server (`sculta-tex --mcp`)

```json
{
  "mcpServers": {
    "sculta-tex": {
      "command": "/path/to/sculta-tex",
      "args": ["--mcp"]
    }
  }
}
```

Exposes 3 focused tools (`tex_bake`, `tex_presets`, `tex_inspect`) and supports `--root DIR` / `SCULTA_MCP_ROOT` sandboxing.
