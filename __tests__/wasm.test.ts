import { describe, expect, test } from "vitest";
import { transform } from "@swc/core";
import path from "node:path";
import url from "node:url";

const pluginPath = path.join(
  path.dirname(url.fileURLToPath(import.meta.url)),
  "..",
  "swc_plugin_macros.wasm",
);

async function transformCode(
  code: string,
  options: Record<string, unknown> = {},
  filename = "app.tsx",
) {
  return transform(code, {
    jsc: {
      parser: {
        syntax: "typescript",
        tsx: true,
      },
      target: "es2022",
      experimental: {
        plugins: [[pluginPath, options]],
      },
    },
    filename,
  });
}

describe("swc-plugin-macros wasm plugin", () => {
  test("passes through when no macro imports are present", async () => {
    const { code } = await transformCode(`const answer = 42;`);
    expect(code).toContain("const answer = 42;");
  });

  test("throws when macro import is detected", async () => {
    await expect(
      transformCode(`import evalMacro from "eval.macro";\nevalMacro("1+1");`),
    ).rejects.toThrow(/Found macro imports/);
  });
});
