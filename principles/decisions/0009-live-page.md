# ADR-0009 — The live page is the same browser, on a local port

**Status:** approved by the owner on 2026-12-31.

**Context:** A takeover opened the dashboard of agent-browser. It shows every session with its tools around, and it has no text field, so a phone opens no keyboard. The owner wants to see the same browser as the agent, with only the human in control, from any device.

**Decision:**

1. fox serves an own page: the picture of the open browser, and the human's mouse, touch and keyboard. The picture and the input are the stream of agent-browser, forwarded unchanged. Reason: the human sees exactly what the agent sees, and whatever renders a web page can show it.
2. A **Done** button gives the page back. Reason: a phone has no terminal.
3. It listens on the local port 4848 and nothing else. Reason: the user redirects a port with the tool they have, so fox needs no code for Tailscale, SSH or a proxy.

**Consequences:**

- The page works under any host name, so the address holds a secret. It is new for every takeover, and without it the port shows nothing.
- An agent that knows the address could press Done. The lock stays cooperative, see ADR-0005.
- For the moment a button of the page works, the lock lets the same kind of command through, also from an agent that calls agent-browser directly. `fox` refuses it.
- The page runs as an own process, for all sessions, and ends when the last page is given back.

**Declined:** the dashboard with a proxy in front, because it does not work on a phone.

**Confirming test:** [live.sh](../../integration/live.sh).
