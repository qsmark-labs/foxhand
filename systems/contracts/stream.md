# Viewport stream

## 12. On-demand viewport streaming

Use CDP `Page.startScreencast`/`Page.screencastFrame` and acknowledge frames promptly through `Page.screencastFrameAck`; stop on last subscriber. If pinned browser lacks screencast capability, use bounded `Page.captureScreenshot` polling only while observed, label fallback in diagnostics, and validate human interaction latency. Standard Chrome baseline must provide actual pixel content.

### 12.1 Stream protocol

- One capture producer per observed tab, shared by authorized viewers of that tab. Viewer connect starts producer; last disconnect stops within 2s. No polling/encoding/stream timers for unobserved tabs.
- Start with JPEG quality 65, maximum encoded 1280×720, target cap 10 fps (configuration 1–20 fps). These are defaults, not throughput guarantees. Idle pages need not emit new frames; send separate connection heartbeat.
- Use binary WS image frames with a small versioned header (or an ordered metadata message immediately followed by one binary frame under a single writer). Include frame sequence, tab ID, CSS viewport dimensions, encoded dimensions, geometry epoch and timestamp. Explicitly document wire encoding in `docs/protocol.md`; the browser frontend must validate message size and type. Default maximum image payload 2 MiB.
- Each viewer has one pending latest frame; overwrite old frames when slow. A bounded control/event queue is separate from droppable images. Never block protocol reader or the producer on a network client. Close excessively slow clients if non-droppable messages exceed the bound.
- Decoder uses `createImageBitmap` or image/blob URL; release old resources. Browser input includes matching geometry epoch. Validate numeric range, rate, size, ownership and currently selected target. Coalesce move events, not key presses, mouse releases or clicks. Rate limit to bounded input events (e.g. 120/s per controller with small burst).
- Client disconnect/cancel must release stuck keys/buttons and clean subscriptions. No continuous screenshot recording. Screenshots are sensitive; do not retain streaming frames on disk or log their bytes.

### 12.2 Input payload example

```json
{
  "type": "input.pointer",
  "lease_epoch": 9,
  "geometry_epoch": 2,
  "frame_seq": 115,
  "tab_id": "t_...",
  "action": "down",
  "x": 415.5,
  "y": 201.0,
  "button": "left",
  "modifiers": []
}
```

Other typed messages: pointer move/up, wheel, key down/up, text input (for IME/Unicode using supported engine APIs), resize request (P1; fixed viewport P0), ping/pong. Reject unknown message types. Validate keyboard modifiers and event transitions. No host OS keyboard/mouse injection. Do not double-dispatch text from both key and text events.
