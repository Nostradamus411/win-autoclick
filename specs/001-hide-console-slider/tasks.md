---
description: "Task list for Hide Console + Slider Sync"
---

# Tasks: Hide Console + Slider Sync

**Input**: Design documents inside `/specs/001-hide-console-slider/` (spec.md, plan.md, research.md, data-model.md, quickstart.md, contracts/)
**Prerequisites**: plan.md and spec.md are already in place for the two user stories in this feature.

## Phase 1: Setup (Shared Infrastructure)
**Purpose**: Establish the build/runtime baseline that guarantees a GUI-only binary before any user story work begins.

- [x] T001 [P] Create `.cargo/config.toml` that sets `rustflags = ["-C", "link-arg=/SUBSYSTEM:WINDOWS"]` for Windows targets so cargo releases always link the binary as a Windows GUI subsystem executable and no console window is created.
- [x] T002 [P] Update `README.md` to describe the GUI-only launch guarantee (only the autoclicker window should appear, even when started from a command prompt) and call out the synchronized click-rate slider that keeps the numeric entry and slider aligned.

---

## Phase 2: Foundational (Blocking Prerequisites)
**Purpose**: Add shared validation that both user stories rely on, ensuring the click-rate value always stays within 1–500 cps before the autoclicker runs.

- [x] T003 [P] Add a `Configuration::clamped()` helper in `src/models.rs` (and cover it with unit tests) so any caller can derive a sanitized `Configuration` where `click_rate` is clamped to 1–500 before it is used by the UI or autoclick logic.
- [x] T004 [P] Update `src/autoclicker.rs` to call `config.clamped()` when the GUI supplies a new configuration (e.g., in a helper like `Autoclicker::set_config`) so the autoclicker always uses a safe click rate no matter how the UI mutates the value.

---

## Phase 3: User Story 1 - Launch GUI-only experience (Priority: P1) 🎯 MVP
**Goal**: Ensure the application runs with only its GUI window visible, and closing any originating console does not stop the app.
**Independent Test**: Build the release binary, launch it from File Explorer and from a command prompt, close the prompt, and verify the autoclicker window keeps running.

- [x] T005 [US1] Annotate `src/main.rs` with `#![windows_subsystem = "windows"]` so the compiler produces a GUI subsystem binary that never opens a console window at startup.
- [x] T006 [US1] Expand `specs/001-hide-console-slider/quickstart.md` with a dedicated step that walks through launching from File Explorer and a command prompt, then closing the prompt to confirm the GUI keeps running.

---

## Phase 4: User Story 2 - Click rate slider synchronization (Priority: P2)
**Goal**: Add a slider next to the click-rate numeric entry so users can drag or type a rate and both widgets stay in sync while clamping to 1–500 cps.
**Independent Test**: Move the slider and watch the number box update instantly; type a value (including out-of-range numbers) and ensure the slider jumps to the clamped value before starting autoclicking.

- [x] T007 [US2] Rework the click-rate row in `src/gui.rs` so the slider is positioned immediately to the right of the numeric entry, preserving the label and layout while keeping the controls visually connected.
- [x] T008 [US2] Wire the slider and numeric entry in `src/gui.rs` to `self.config.click_rate`, clamp the updated value through `Configuration::clamped()`, and ensure both widgets reflect the final clamped value on every change (including typed values that start outside the 1–500 range).

---

## Phase N: Polish & Cross-Cutting Concerns
**Purpose**: Capture cross-cutting documentation needed after the implementation and highlight the final behavior for downstream artifacts.

- [x] T009 [P] Update `specs/001-hide-console-slider/contracts/gui-interactions.md` to describe the slider/entry synchronization and the GUI-only console guarantees so downstream documentation/test automation references the new behavior.

---

## Dependencies & Execution Order

- **Phase 1 (T001-T002)**: Independent setup tasks that can run as soon as planning is complete; both can run in parallel because they modify different files.
- **Phase 2 (T003-T004)**: Blockers for both user stories; these tasks must finish before Phase 3 or Phase 4 starts so the clamp helper is available to the UI and autoclicker logic.
- **Phase 3 (T005-T006)**: User Story 1 depends solely on the foundational clamp behavior; once Phase 2 is complete, these tasks can proceed (order between T005 and T006 is flexible). T005 is code, T006 is documentation, so they can run in parallel.
- **Phase 4 (T007-T008)**: User Story 2 also depends on Phase 2; it can run in parallel with Phase 3 after the foundational tasks are done because its files (`src/gui.rs`) do not overlap with Phase 3 tasks.
- **Phase N (T009)**: Polish depends on the user stories’ artifacts being in place so the contract file can describe the final behavior accurately.

### Parallel Opportunities

- **Phase 1**: T001 and T002 edit different files (`.cargo/config.toml` vs `README.md`) so they are parallelizable.
- **Phase 2**: T003 and T004 both touch Rust modules (`src/models.rs` and `src/autoclicker.rs`) and use the new clamp helper; they can be done in any order if the developer keeps the helper API stable.
- **Phase 3 vs Phase 4**: Once the clamp helper exists, different developers can own T005/T006 (GUI launch) and T007/T008 (slider sync) simultaneously because their files (`src/main.rs`, `quickstart.md`, `src/gui.rs`) do not conflict.
- **Polish**: T009 (contracts doc) can happen after the code is settled while QA or documentation engineers finalize the behavior notes.

## Parallel Example: User Story 1

```bash
# Run the GUI-only compilation task (T005) concurrently with the quickstart update (T006):
nvim src/main.rs   # add the windows_subsystem attribute
nvim specs/001-hide-console-slider/quickstart.md   # expand verification section
```

## Implementation Strategy

1. **MVP First (User Story 1)**: Complete Setup → Foundational → Phase 3 tasks (T005/T006) so the GUI-only launch is functional and documented before addressing slider UX.
2. **Incremental Delivery**:
   - After the clamp helper exists, finish Phase 4 (T007/T008) to add the slider while keeping the core experience stable.
   - When both stories work individually, run the polish task (T009) to document the final behavior for QA/automation.
3. **Parallel Team Strategy**:
   - Developer A: handles clamp helper plus autoclicker update (T003-T004).
   - Developer B: works on GUI-only launch tasks (T005) while Developer C updates the quickstart (T006).
   - Developer D: simultaneously implements the slider sync tasks (T007-T008).
   - Once the code settles, QA/Doc updates the contract file (T009).

## Notes

- All tasks must include updates to the specified files so the behavior is reproducible.
- Tests are not explicitly requested, but `T003` includes unit coverage for the clamp helper to keep the range guarantees verifiable.
- Stop after each user story to validate it independently before moving on to the next story or the polish phase.