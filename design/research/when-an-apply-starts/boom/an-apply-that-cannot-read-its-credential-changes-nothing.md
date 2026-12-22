An apply that runs with part of its credentials can leave a target half changed. So timber reads each credential before the apply changes anything. timber gets each credential through SecretSpec from the installation's store, on a host and in a CI job (`timber-gets-each-credential-through-secretspec`). An apply that cannot read a credential answers unreadable, not refused: a new try can read it once the store answers again (`absent-refused-and-unreadable-are-three-answers`). Its run's end records the answer under its start, and the start keeps its wait (`an-apply-that-could-not-read-is-tried-again-on-a-longer-wait`).

This breaks the invariant:

- An apply that starts its target's tool before it reads every credential that the target names.
- An answer that does not name the credential.
- An answer of refused for a credential that timber could not read.

This does not break it:

- An answer on a host, which names the credential and where SecretSpec read.
- An answer in a CI job, which names the credential and the installation's store.
- A refusal of a credential that timber read and whose fingerprint differs from its last signed move, on an installation that waits on a yes (`a-waiting-installation-takes-a-changed-credential-only-on-a-yes`).
