## MODIFIED Requirements

### Requirement: A version a served layout lacks is rendered in its checkout on the request

A version the layout lacks SHALL be rendered by the core on the
request, in the checkout that last named the repository, a public
package read or fetched through the pull-through cache as that
checkout's sync would (115).

#### Scenario: A miss through the process

- **WHEN** a checkout's npm layout lacks `@family/widget` 1.3.0, which the policy admits, and the process is asked for it
- **THEN** the core renders 1.3.0 into that checkout's layout on the request, and the process answers the npm projection's response for it

#### Scenario: A public package missed through the process

- **WHEN** a checkout's npm layout lacks `left-pad` 1.3.0, which the registry holds under neither name, the host binds an npm upstream, and the process is asked for its tarball
- **THEN** the core fetches it from that upstream once, keeps it, judges it under the policy for upstream packages and renders it into that checkout's layout, and the process answers its bytes
