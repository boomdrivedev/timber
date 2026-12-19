Operation shows each installation beside the version that its channel names (`operation-draws-each-repositorys-channels-from-timbers-store`). Where the two differ, the member needs to know why, and what happens next. So Operation reads the installation's newest start and its run's end from timber's store:

- a start that is out: its version, its try, and when its run began or when its next try starts
- an end of unreadable: what timber could not read, in the source's words, and the time of the next try
- an end of refused or absent: the source's words, and that the installation waits for a member

A refused or absent end also raises a card in the drive's inbox, which asks a member to try again or to leave it until the channel moves. An unreadable end raises a card that gives the next try and offers to try now. Each answer is an ask in timber's store (`a-refused-apply-starts-again-only-on-a-new-fact`).

Breaks it:

- an installation shown at an older version with no reason
- a refused or absent end with no card in the inbox
- a card that tries again on its own

Does not break it:

- an installation that runs its channel's version, shown with no start
- a card that a newer start or a move of the channel closes

Source: the mockups of the elaboration of 2026-12-18, which the person agreed to. The mistake it prevents: on 2026-12-18, a deploy that could not read its credential showed nothing on the page or in the inbox.
