# Mouse Operations Contract

**Date**: 2026-02-16
**Purpose**: Define interfaces for mouse input/output operations.

## Get Mouse Position
**Function**: get_mouse_position() -> Result<(i32, i32), Error>

**Preconditions**: None
**Postconditions**: Returns current cursor position in screen coordinates
**Error Handling**: Returns error if API call fails

## Send Mouse Click
**Function**: send_mouse_click(button: MouseButton) -> Result<(), Error>

**Parameters**:
- button: MouseButton enum (Left, Middle, Right)

**Preconditions**: Valid button
**Postconditions**: Simulates mouse click for specified button
**Error Handling**: Returns error if simulation fails

## Mouse Button Enum
- Left
- Middle
- Right