<!--
Copyright (c) 2024-2026 OptiFi Organization and Authorized Contributors. All Rights Reserved.
Proprietary and Confidential. Restricted to OptiFi Organization and authorized contributors only.
External AI/ML training, scraping, or model ingestion is strictly prohibited. See LICENSE.
-->
# OptiFi Documentation Protocol

This standard defines the structure, tone, and maintenance rules for technical documentation across all OptiFi repositories (`core/engine`, `app/react-tauri`, `app/rust`, `firmware/esp32-s3`).

---

## 1. Core Documentation Principles

1. **Modular Concern Separation**: Documentation must mirror the modularity of the codebase. Separate system overview, IPC protocols, module references, pending improvements, and change logs into dedicated files under `docs/`.
2. **Design Rationale First**: Every implemented module, struct, trait, and function group must explain:
   - **Core Understanding**: The underlying IPC, concurrency, state-management, or GPU-rendering concept it implements.
   - **Why It Was Implemented**: The specific performance, memory, or architecture problem it solves.
   - **Implementation & Usage**: Exact symbol signatures, parameters, internal state behavior, and call sites.
3. **Separate Implementation From Pending Work**: Implementation reference docs (`overview.md`, `protocols/*`, `modules/*`) describe **what is implemented today**. All open technical debt, unimplemented stubs, and future optimization tasks belong exclusively in `docs/pending_improvements.md`.
4. **Ground-Truth Accuracy**: Reference only verified file paths, symbol names, constants, and build/test commands present in the repository.
5. **Cross-Repo Naming**: Always refer to sibling repositories by their hierarchical project names (`core/engine`, `app/react-tauri`, `app/rust`, `firmware/esp32-s3`).
6. **Co-Evolution With Code**: Any refactor, new constant, protocol change, or bug fix must update the corresponding `docs/` file, `docs/pending_improvements.md` if applicable, and `docs/changelog.md`.

---

## 2. Standard `docs/` Folder Hierarchy (`app/rust`)

```text
docs/
├── DOC_PROTOCOL.md              # Documentation standard
├── overview.md                  # Native egui/eframe + Tokio architecture
├── pending_improvements.md      # Deferred fixes and future enhancements
├── changelog.md                 # Implementation history and verification status
├── protocols/
│   └── ipc_and_events.md        # Host IPC contract and Tokio select loop
├── modules/
│   ├── ipc_and_worker.md        # Constants, IPC protocol parser, bridges, async worker
│   └── ui_and_state.md          # DashboardState, theme, widgets, OptiFiApp, main
├── ARCH.md                      # Arch Linux setup guide
├── UBUNTU.md                    # Ubuntu/Debian setup guide
└── WINDOWS.md                   # Windows setup guide
```

---

## 3. Formatting & Linking Rules

- **Relative Links**: Use relative markdown links inside `docs/`.
- **Exact Symbol Casing**: `PascalCase` for Rust structs/enums/traits; `SCREAMING_SNAKE_CASE` for constants; `snake_case` for functions and files.
- **Mermaid Diagrams**: Use `flowchart LR`, `flowchart TD`, `sequenceDiagram`, or `stateDiagram-v2`. Quote node labels containing parentheses, slashes, or special characters, and avoid HTML tags inside labels.
