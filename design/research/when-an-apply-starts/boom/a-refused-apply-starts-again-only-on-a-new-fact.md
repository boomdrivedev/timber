A refusal says that the policy or a source said no: a move's signer is not on its list, a version lacks a required claim, or a credential changed on an installation that waits on a yes. The same try gives the same no. So a start whose run ended refused ends, and no timer tries it again. An end of absent goes the same way: the policy at the run's revision does not declare the installation or its target.

The installation starts again only on one of these new facts:

- a move of its channel
- a change of its own entry, or of its channel's entry, in a newer policy
- a signed move of one of its credentials (`a-changed-credential-reaches-a-waiting-installation-by-a-signed-move`)
- an ask to try again: a member's, from the inbox, or a person's, at a host's command line

A start on a new fact is at try 1. An ask names the ended start, and the store keeps it as an event.

Breaks it:

- a refused start tried again when a wait ends
- a refused installation started by a new policy that changes neither its entry nor its channel's
- a refused installation started with no ask and no new fact

Does not break it:

- a move of the channel to a newer version, which starts at try 1
- an ask that names nothing new, which gets the same refusal once more

Source: a refused bolt launch is never tried again by a timer either (`a-refused-bolt-launch-ends-refused-and-asks-retry-or-drop`), and sluice tries a push again only where the remote never judged it (`a-push-is-tried-again-only-with-its-first-lease`). The person agreed to this design on the elaboration's page of 2026-12-18. The mistake it prevents: a refused version tried again every 4 hours until its channel moved.
