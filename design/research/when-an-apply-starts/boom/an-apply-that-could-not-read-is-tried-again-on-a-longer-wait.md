timber answers unreadable where an apply could not read a credential, reach its target or its store, or where the target's own program failed. A new try can pass: the vault answers again, the network comes back. So a start whose run ended unreadable keeps its wait, and the next try starts when the wait ends. A start that lapsed, with no run's begin by its wait's end or no end an hour after its begin, goes the same way.

The wait of try n is 15 minutes × 2^(n−1), and never more than 4 hours. A new version or a new fact starts again at try 1.

| Try | 1 | 2 | 3 | 4 | 5 and after |
|---|---|---|---|---|---|
| Wait | 15 min | 30 min | 1 h | 2 h | 4 h |

Breaks it:

- an unreadable end that ends its start with no next try
- a next try before the wait ends, with no ask and no new fact
- a wait of more than 4 hours

Does not break it:

- a member's ask, which tries at once
- a move of the channel, which starts the new version at try 1 at once

Source: `absent-refused-and-unreadable-are-three-answers` gives the three answers that this claim tells apart. The waits are those that boomdrive-cloud's main ran on 2026-12-18.
