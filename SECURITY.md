# Security

Report a vulnerability in private through **Security → Report a vulnerability** in this repository. Only the latest release gets fixes.

## What fox protects

- The kept logins are encrypted with XChaCha20-Poly1305. The key is a random file, `~/.config/fox/key`. A copy of `~/.local/share/fox` alone opens nothing. A copy of the whole home directory opens everything.
- During a takeover fox refuses every command on that session, so an agent does not read or type into the page by mistake.
- Text of a page is shown without control characters, so a page cannot drive your terminal.
- The tools are installed only with the checksums in `tools.tsv`.

## What it does not protect

- **Against programs of the same user.** An agent with a shell is one of them. It can read the key, call agent-browser directly, or give a page back through a pretended terminal. Run an agent you do not trust as another user or in a container.
- **The address of the live page is its password.** Whoever has it controls the page until it is given back. It listens on this machine only. Do not take over on a machine you share, because another user can pretend to be the live page. When you redirect port 4848 elsewhere, use HTTPS or a tunnel, and never a public address.
- **An open browser** keeps its profile and the logins it started with as readable files, for your user only, until it closes.
- **An open browser listens on a port without a password**, on this machine only. Every user of the machine who finds the port can read its pages and logins. Do not use kept logins on a machine you share.
- **Prompt injection.** Text on a page can still try to give orders to an agent.
