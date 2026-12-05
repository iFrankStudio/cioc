// Expand literal Rust fixture includes for the historical independent parsers.
// The graph text is preserved; do not execute Rust or infer PC addresses.
import {readFileSync} from "node:fs";

export function readNativeFixtureSource(url) {
  return readFileSync(url, "utf8").replace(
    /include!\("(fixtures\/c38_r25\/[^"]+\.rs)"\)/g,
    (_, path) => readFileSync(new URL(path, url), "utf8").replace(/\n$/, ""),
  );
}
