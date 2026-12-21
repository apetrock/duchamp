# duchamp

Zero-dependency, pure-Rust immediate-mode demo contract, per-frame `GeometryLogger`, right-handed `[0, 1]` `OrbitCamera`, parameter descriptors, citations, and shared colormaps powering `vermeer` and `libgaudi` interactive demos.

## Key Types

- `Demo` trait, `Citation`, `CameraHint`, `ParamDesc`, `ParamKind`, `ParamValue`.
- `GeometryLogger`: opaque meshes (smooth or crease normals), transparent triangles, instanced capsule lines, spheres, tori, pixel-width screen lines, deduplicated wireframes, `SliceQuad`, and `BBox`.
- `OrbitCamera`: orbit/zoom camera targeting WebGPU `[0, 1]` depth.

## Usage

```toml
[dependencies]
duchamp = { git = "https://github.com/apetrock/duchamp" }
```

## Part of `libgaudi`

Interactive demos: <https://apetrock.github.io/#/libgaudi>

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
