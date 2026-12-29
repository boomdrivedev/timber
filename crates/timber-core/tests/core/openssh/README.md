# OpenSSH's published signatures

Three signatures that OpenSSH keeps to test its own reading of an `sshsig`,
each with its public key, and what they sign, `signed-data`, in the namespace
that `namespace` names, `unittest`. They are copied byte for byte from
`regress/unittests/sshsig/testdata/` of
<https://github.com/openssh/openssh-portable> at the tag `V_10_0_P2`, commit
`2593769fb291fe6c542173927698c69e9f9a08b9`. Their private keys are not copied.

| file | key | flags |
|---|---|---|
| `ed25519_sk` | `sk-ssh-ed25519@openssh.com` | `0x01`, user present |
| `ecdsa_sk` | `sk-ecdsa-sha2-nistp256@openssh.com` | `0x01`, user present |
| `ecdsa_sk_webauthn` | the same type, a passkey's form | `0x01`, user present |

They show that timber reads a signature and its mark of a touch, and not that
a person touched a key: the counter of the first two, `0x12345678`, is the one
that OpenSSH's software key `sk-dummy` writes. timber signs nothing with it.
They show nothing of timber's own namespaces, in which none of them is signed.

License: OpenSSH's `LICENCE` puts each of its components "under a BSD licence,
or a licence more free than that". The files hold no notice of their own, and
`regress/unittests/sshsig/tests.c`, which reads them, is "Placed in the public
domain".
