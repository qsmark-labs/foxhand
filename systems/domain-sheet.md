# Domain sheet — FOX

| Entity | Source of truth | Relationship / states |
|---|---|---|
| Daemon | live singleton + lock/socket | owns all active sessions; running/stopping/stopped |
| Session | daemon registry + atomic metadata | one browser process and profile; starting→ready→closing→closed, failed explicitly; reopen is fresh process |
| Tab | registered browser target | belongs to session; open/closed; one selected tab per session; document generation changes on replacement |
| Snapshot/ref | bounded tab registry | ref bound to session/tab/frame/document/generation; expires on new snapshot/navigation/lease changes or detachment |
| Lease | session actor | AGENT→DRAINING→HUMAN or PAUSED; HUMAN→AGENT or PAUSED; PAUSED→HUMAN or AGENT; monotonic epoch |
| Share/viewer | daemon auth/WS registry | scoped session; view/control, active/revoked/expired; at most one controller |
| Artifact | session artifact metadata + files | pending→in_progress→complete/failed/cancelled; immutable complete bytes |
| Command | typed dispatcher/actor | validated→queued→executing→completed/failed/cancelled; ambiguous outcome noted |

Rules: session names are identifiers, never path components; explicit tab resolves once; no write escapes artifact store; network client never gets raw CDP; no automatic replay of ambiguous actions; session close/reopen does not imply live state recovery. Read permission differs from mutation; view share cannot acquire lease; scoped control can mutate only under current epoch; local operator override separate from ordinary agent. Same-user processes are trusted, no hardened tenant guarantee. See ownership contract for exact transitions.

Persistent metadata is not the live source of truth. Browser retains live DOM, cookies, navigation and input state; daemon owns visibility, references, permissions and artifacts; disk is retained profile and audited metadata. External sites remain their own authoritative data source.
