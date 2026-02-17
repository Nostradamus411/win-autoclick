# Feature Specification: Hide Console + Slider Sync

**Feature Branch**: `001-hide-console-slider`  
**Created**: 2026-02-17  
**Status**: Draft  
**Input**: User description: "When launching the application and running it there should be ONLY the application GUI window open, currently the app also opens a command prompt window and if the user closes it the app closes as well. Also we need to add a slider to the right of the value entry for click rate, the user should be able to use the slider and see the number change in the box to the left or put a number in the box and the slider should move to match."

## Clarifications

### Session 2026-02-17

- Q: How should we ensure closing a console doesn’t exit the app? → A: Compile/run the executable as a Windows GUI subsystem binary so no console window is created and closing shells cannot terminate the GUI.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Launch GUI-only experience (Priority: P1)

As a Windows user, I want the autoclicker to open with only its GUI so that closing unrelated consoles cannot accidentally exit the app.

**Why this priority**: Accidentally closing a console should never terminate the tool, otherwise the autoclicking session stops before the user can start clicking.

**Independent Test**: Launch the executable from File Explorer and from an existing command prompt, then observe that only the application window appears and that terminating any shell does not kill the GUI.

**Acceptance Scenarios**:

1. **Given** the user launches the app from File Explorer or a desktop shortcut, **When** the process starts, **Then** only the autoclicker GUI window appears with no console window visible.
2. **Given** the app was launched from a command prompt, **When** the user closes or hides the command prompt, **Then** the autoclicker remains running and keeps responding to Start/Stop commands.

---

### User Story 2 - Click rate slider synchronization (Priority: P2)

As a Windows user, I want a slider next to the click rate entry so I can set the rate by dragging or typing and have both controls stay in sync.

**Why this priority**: Numeric typing is precise, while a slider is faster to adjust; keeping them synchronized prevents confusion about the actual value.

**Independent Test**: Move the slider and verify the input box matches the slider position, then type a new rate and verify the slider jumps to the same position.

**Acceptance Scenarios**:

1. **Given** the slider is visible to the right of the click rate entry, **When** the user drags the slider thumb, **Then** the numeric entry updates instantly to match the slider position.
2. **Given** the user enters a new value into the click rate box, **When** the entry loses focus or the value is confirmed, **Then** the slider moves to the new position and both controls continue to represent the same value.
3. **Given** the user tries to set a number outside the allowed range, **When** the value is committed, **Then** both controls clamp to the permitted 1–500 range so that the configuration is valid.

---

### Edge Cases

- What happens when the user launches the app from a command prompt that forces a console window? The console should either stay hidden or the GUI must not terminate if the console is closed.
- What if the user drags the slider while a numeric edit is in progress? The slider must respond and the displayed number must reflect the slider position in the next render frame.
- What if the user types a non-numeric or empty value? The controls should return to the last valid value and keep the slider aligned.
- What if the slider has delayed repainting while the user is still dragging? The final value must still match the slider position, so deferred updates need to catch up before the Start button uses the value.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The application MUST run as a GUI-only experience so no console window appears when the executable starts via Explorer or a shell.
- **FR-002**: The application MUST keep running even if any originating console window is closed while the GUI is still visible.
- **FR-003**: The Click Rate row MUST place a slider control to the right of the numeric entry so both appear together in the layout.
- **FR-004**: The slider and numeric entry MUST read from and write to the same underlying configuration so a change in one is reflected immediately in the other.
- **FR-005**: The combined controls MUST enforce the existing 1–500 clicks-per-second boundary so no invalid configuration can begin auto-clicking.
- **FR-006**: The value displayed in both controls MUST be the one that is used when the user presses Start, regardless of how the value was changed.
- **FR-007**: The GUI MUST expose clear focus and hover states for the slider so that users can see when it is interactive next to the entry field.

### Key Entities *(include if feature involves data)*

- **Application Window**: The single top-level window users interact with after launch, which must be the only visible window (no console).
- **Click Rate Controls**: The numeric entry and slider working together to represent the click rate configuration.
- **Launch Context**: Describes how the application was started (File Explorer shortcut vs. existing command prompt) so we know when console detachment behavior must hold.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a regression harness, at least 20 sequential launches from Explorer and command prompt show only the GUI window and no console pop-up.
- **SC-002**: Closing the console window (if the app was launched from a shell) leaves the GUI running in 100% of tests covering that flow, guaranteeing users do not lose autoclicking by accident.
- **SC-003**: When the slider and numeric entry are changed, the opposite control reflects the new value within one render frame in 95% of interactions.
- **SC-004**: After adjusting the slider or entry and pressing Start, the first 50 clicks measured via automation match the chosen rate within ±5% so the configuration is honored.

## Assumptions

- Bundling the executable can rely on Windows GUI subsystem settings so a console window is not shown by default.
- The existing click rate validation logic is preserved and applied equally to both slider and text entry.
- Automation used for verification can observe window counts and mouse click timing accurately on the target machines.

## Dependencies

- Windows UI subsystem configuration (e.g., linker settings or metadata) that allows building a GUI-only binary.
- Slider widget support from the existing GUI toolkit already available in the project.
- Automated regression harness or manual checklist that can confirm only the GUI window is present after launch.