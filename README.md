# @swc/plugin-macros

SWC plugin scaffold inspired by `babel-plugin-macros`.

## Scope of this initial version

This package establishes a compatible **detection/config baseline** for macro imports:

- detects ESM macro imports (`import x from "something.macro"`)
- detects CJS macro requires (`require("something.macro")`)
- supports configurable macro source matching pattern

Current MVP behavior intentionally stops compilation when macro imports are detected, because full runtime execution parity with `babel-plugin-macros` requires a JS macro-module execution bridge.

## Why this is useful

This creates a production-ready package skeleton and transform entrypoint, so you can incrementally implement:

1. macro module resolution
2. macro module execution
3. reference collection + replacement
4. config loading parity (`babel-plugin-macros` style)

## Install

```bash
npm i -D @swc/plugin-macros
```

## Usage

```json
{
  "jsc": {
    "experimental": {
      "plugins": [
        [
          "@swc/plugin-macros",
          {
            "debug": false,
            "macroPattern": "[./]macro(\\.c?js)?$"
          }
        ]
      ]
    }
  }
}
```

## Options

- `debug` (`boolean`, default: `false`)
  - Print macro detection debug logs.
- `macroPattern` (`string`, default: `[./]macro(\\.c?js)?$`)
  - Regex string used to detect macro module sources.
