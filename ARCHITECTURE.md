# swc-plugin-macros Architecture (MVP)

This plugin is a staged implementation of `babel-plugin-macros` for SWC.

## Goals

- Keep source-level macro import convention (`*.macro`, `*/macro(.cjs|.js)`)
- Provide a stable SWC plugin package + config surface
- Prepare infrastructure for full macro runtime execution parity

## Current Compile Flow

```mermaid
flowchart TD
    A[SWC Program transform starts] --> B[Read plugin config]
    B --> C[Build macro source regex]
    C --> D[Scan module imports + require calls]
    D --> E{Any macro sources found?}
    E -->|No| F[Return unchanged AST]
    E -->|Yes| G[Optional debug logs]
    G --> H[Stop with explicit MVP error]
```

## Why stop on detection?

`babel-plugin-macros` executes userland JS macro modules during compilation.
In SWC wasm plugin mode, this needs an explicit JS execution bridge (module resolution + runtime sandbox + reference marshalling). This MVP creates the package and detection layer first so the execution bridge can be added safely next.

## Next Implementation Phases

1. **Resolution bridge**
   - Resolve macro source path from filename context.
2. **Execution bridge**
   - Execute macro module function and enforce macro contract.
3. **Reference API parity**
   - Build `references` map by import binding name.
4. **Config parity**
   - Support macro-level config discovery and merge behavior.
