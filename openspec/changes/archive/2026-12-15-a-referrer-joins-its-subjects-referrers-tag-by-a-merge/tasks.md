# Tasks

Every command runs inside the devenv shell, as written. The decision
the change carries is accepted in Boom already,
`a-referrer-joins-its-subjects-referrers-tag-by-a-merge@c1c3a0ce7d76`,
so it proposes no claim.

## 1. The merge

- [x] 1.1 In `tag_referrer`, where the read back lacks the entry, read the referrers tag again, keep every entry, add the referrer, put the index and read it back, on the store's pace for up to the profile's bound, then answer unreadable in the words of before, and cite `a-referrer-joins-its-subjects-referrers-tag-by-a-merge`. Check: `devenv shell -- cargo test -p timber --lib profiles::store::registry`.
- [x] 1.2 Force the order of two writers in the registry profile's unit tests, the second's put dropping the first's entry and the first listing it again, both entries listed, and run every merge to the bound, answered unreadable in the words of before with the waits of the store's pace. Check: `devenv shell -- cargo test -p timber --lib profiles::store::registry::tests::a_referrers_tag`, which fails on the code before 1.1.
- [x] 1.3 Expect the merge again in the binary tier's test of a referrers tag put over before the read back, against the reference distribution. Check: `devenv shell -- moon run cli:test-files -- --features tools --test end_to_end a_referrers_tag_put_over_before_the_read_back_is_merged_again`.
- [x] 1.4 Say on the site's page on stores how attach lists a referrer. Check: `devenv shell -- moon run site:build`.

## 2. The change

- [x] 2.1 Validate the change. Check: `devenv shell -- openspec validate a-referrer-joins-its-subjects-referrers-tag-by-a-merge --strict` and `devenv shell -- moon run root:changes`.
- [x] 2.2 Archive the change with `openspec archive a-referrer-joins-its-subjects-referrers-tag-by-a-merge`. Check: `devenv shell -- moon run root:specs`.

## 3. The gate

- [x] 3.1 Run the gate's layer and the fast layer over the change. Check: `sluice exec main` and `devenv shell -- moon run ':#check-fast'`.
