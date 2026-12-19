A refusal says that the policy or a source said no: a move's signer is not on its list, a version lacks a required claim, or a credential changed on an installation that waits on a yes. The same try gives the same no. So a start whose run ended refused ends, and no timer tries it again. An end of absent goes the same way: the policy at the run's revision does not declare the installation or its target.

The installation starts again only on one of these new facts:

- a move of its channel
- a change of its own entry in a newer policy: its channel, its binding or its address
- a signed move of one of its credentials (`a-changed-credential-reaches-a-waiting-installation-by-a-signed-move`)
- an ask to try again, a member's or a host's, recorded in timber's store

A member asks from the inbox's card of the refusal. The store's object takes a member's ask only from the member whom it names, and only where the member's role carries `boomdrive.rail.answer`. On a host, `timber apply <installation> --again` records the same ask, naming no member. The new start is at try 1.

Breaks it:

- a refused start tried again when a wait ends
- a refused installation started by a new policy that leaves its own entry as it was
- a refused installation started with no ask and no new fact

Does not break it:

- a move of the channel to a newer version, which starts at try 1
- an ask that a refusal names nothing new for, which gets the same refusal once more

Source: a refused bolt launch is never retried by a timer either (`a-refused-bolt-launch-ends-refused-and-asks-retry-or-drop`), and sluice tries a push again only where the remote never judged it (`a-push-is-tried-again-only-with-its-first-lease`). The person, 2026-12-18, agreed to this design on the elaboration's page. The mistake it prevents: a refused version tried again every 4 hours until its channel moved.
