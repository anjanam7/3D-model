import type { FormaInvariants, FormaObservation } from "forma-3d";

export function summarize(observation: FormaObservation) {
  const parts: FormaInvariants[] = Object.values(observation.parts);
  return {
    diff: observation.diff.toUpperCase(),
    warningCount: observation.warnings.length,
    volume: parts.reduce((total, part) => total + part.volume, 0),
    bounds: parts.map(({ bbox_min: [x, y, z] }) => [x, y, z]),
  };
}
