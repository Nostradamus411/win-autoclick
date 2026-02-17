# Tasks: Autoclicker App

**Input**: Design documents from `/specs/001-autoclicker-app/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Minimalistic unit tests included as per constitution quality requirements.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Single project**: `src/`, `tests/` at repository root
- Paths assume desktop app structure from plan.md

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [ ] T001 Create Rust project with Cargo.toml including egui and windows dependencies
- [ ] T002 Setup basic src/main.rs with egui application skeleton
- [ ] T003 Add rust-toolchain.toml for version pinning

## Phase 2: Foundational (Prerequisites for All Stories)

**Purpose**: Core data models and mouse operations

- [ ] T004 Define Configuration and AutoclickerState structs in src/models.rs
- [ ] T005 Implement mouse position monitoring and click simulation in src/mouse.rs
- [ ] T006 Add unit tests for data models in tests/models.rs

## Phase 3: User Story 1 - Configure and Start Autoclicking (P1)

**Purpose**: Core autoclicking functionality with configuration and stationary detection

**Story Goal**: Enable users to configure settings and start autoclicking after stationary delay

**Independent Test Criteria**: App launches, settings configurable, clicking starts after delay when mouse stationary, stops on movement

- [ ] T007 [P] Create GUI components for settings (rate, button, delay) in src/gui.rs
- [ ] T008 [P] Implement autoclicker logic with mouse monitoring and delay timer in src/autoclicker.rs
- [ ] T009 Integrate start button to initiate autoclicking workflow
- [ ] T010 Add integration tests for US1 in tests/autoclicker.rs

## Phase 4: User Story 2 - Stop Autoclicking (P2)

**Purpose**: Stop functionality for safety

**Story Goal**: Allow immediate stopping of autoclicking

**Independent Test Criteria**: Stop button halts clicking immediately

- [ ] T011 Implement stop button functionality in src/gui.rs
- [ ] T012 Add tests for stop behavior in tests/autoclicker.rs

## Phase 5: User Story 3 - Change Settings (P3)

**Purpose**: Settings modification

**Story Goal**: Allow configuration changes when stopped

**Independent Test Criteria**: Settings update correctly and apply on next start

- [ ] T013 Add settings modification UI in src/gui.rs
- [ ] T014 Add tests for settings changes in tests/gui.rs

## Final Phase: Polish & Cross-Cutting Concerns

**Purpose**: CI, documentation, and release preparation

- [ ] T015 Create GitHub Actions workflow for CI testing and releases in .github/workflows/ci.yml
- [ ] T016 Add GPL-3.0 license file and README.md with usage instructions
- [ ] T017 Final integration testing and release verification

## Dependencies

**Story Completion Order**:
1. Setup → Foundational → US1 → US2 → US3 → Polish

**Mermaid Diagram**:
```mermaid
graph TD
    A[Setup] --> B[Foundational]
    B --> C[US1]
    C --> D[US2]
    D --> E[US3]
    E --> F[Polish]
```

## Parallel Execution Examples

**Per Story**:
- **US1**: T007 and T008 can run in parallel (GUI and logic are independent)
- **Other stories**: Sequential within story

**MVP Scope**: Complete US1 for basic autoclicking functionality

## Implementation Strategy

**MVP First**: Focus on US1 for core value, then incrementally add US2, US3, and polish.

**Incremental Delivery**: Each user story delivers testable value independently.