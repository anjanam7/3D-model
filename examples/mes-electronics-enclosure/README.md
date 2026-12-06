# MES Example — Electronic Enclosure

This example is a starter Forma-Pipe model for an electronics enclosure. It is intentionally a geometry workflow example, not a production-ready enclosure design.

## Files

- `enclosure.forma` — source model in millimeters.

## Run

```bash
npx -y forma-3d eval --strict \
  --out enclosure.glb \
  --render enclosure.png \
  --draw enclosure.svg \
  enclosure.forma
```

## Design intent

- 80 × 50 × 25 mm nominal external envelope.
- 2 mm shell wall target.
- Open top for a separate lid design.
- Four nominal mounting-hole locations.
- Vertical corner bevels.

Check the actual resulting dimensions and geometry before using this as a manufacturing source. The hole pattern and wall clearances are illustrative and must be adapted to the PCB, connector, screw, and manufacturing requirements.

See [MES AI workflow](../../docs/fa/how-to/ai-workflow.md) and [Forma API reference](../../docs/fa/reference/apis.md).
