# Spec Delta

## ADDED Requirements

### Requirement: A followed policy reads a renamed key as made

The check SHALL read a key of the publisher's policy file by the name it
had, `bound_to` or `keep_days`, as the key it is now, since a follower
cannot mend the file. Any other key that a policy in force is refused for
SHALL leave the policy unreadable, the new name beside the old one among
them, since no timber that judges keys reads such a file
(`timber-reads-a-renamed-key-as-made-and-refuses-it-where-a-person-writes-it`).

#### Scenario: A publisher whose policy names bound_to

- **WHEN** the newest policy record's file says `stable` is auto with `bound_to = "beta"`, and each channel's move to `0.2.0` is by the timber workflow and satisfies the policy
- **THEN** `stable`'s move counts, and it is refused naming `beta` where no move of `beta` to that version is given

#### Scenario: An unknown key beside it

- **WHEN** the same table also names `aprovers`
- **THEN** the check is unreadable naming `aprovers` alone, and counts no move
