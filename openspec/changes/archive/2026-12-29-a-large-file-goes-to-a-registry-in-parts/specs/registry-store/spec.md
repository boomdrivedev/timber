# Spec Delta

## MODIFIED Requirements

### Requirement: A file goes in parts only where the registry names a part it exceeds

The registry store SHALL send a blob in one request, whatever its size,
unless the answer that opened its upload, a declined mount's among them,
names an `OCI-Chunk-Max-Length` that the blob exceeds. Where that length is
1 MiB or more, it SHALL then send the blob by the protocol's chunked upload. A
length that is no count of bytes over 0 SHALL be read as none named
(`timber-sends-a-file-over-64-mib-to-a-registry-in-parts`).

#### Scenario: No largest part named

- **WHEN** a blob of any size is put, and the registry opens the upload and names no `OCI-Chunk-Max-Length`, or one that the blob does not exceed
- **THEN** the blob is sent in one request

#### Scenario: A blob over the largest part

- **WHEN** a blob of 2621440 bytes is put, and the registry opens the upload naming an `OCI-Chunk-Max-Length` of 1048576
- **THEN** the store sends the ranges `0-1048575`, `1048576-2097151` and `2097152-2621439`, each to the address that the answer before it gave, and then a request with no bytes that names the digest of the whole blob

#### Scenario: A mount declined

- **WHEN** a registry declines the mount of a blob, and its answer names a largest part of 1 MiB or more that the blob exceeds
- **THEN** the blob's bytes are read from the repository it was mounted from and sent in parts through the upload that the answer opened

#### Scenario: A length that cannot be read

- **WHEN** the registry names an `OCI-Chunk-Max-Length` of `4 MiB`, or of `0`
- **THEN** the blob is sent in one request

## ADDED Requirements

### Requirement: A blob over a largest part of less than 1 MiB is refused

Where the answer that opened a blob's upload, a declined mount's among them,
names an `OCI-Chunk-Max-Length` under 1 MiB that the blob exceeds, the registry
store SHALL refuse the blob and send none of its bytes. The refusal SHALL name
the registry, the largest part that it names, and the blob by its digest and its
size (`timber-sends-a-file-over-64-mib-to-a-registry-in-parts`).

#### Scenario: A largest part one byte under 1 MiB

- **WHEN** a blob of 2621440 bytes is put, and the registry opens the upload naming an `OCI-Chunk-Max-Length` of 1048575
- **THEN** the put is refused naming the registry, 1048575 bytes, the blob's digest and 2621440 bytes, no `PATCH` and no `PUT` is sent, and the registry holds no such blob

#### Scenario: A blob that a small largest part holds

- **WHEN** a blob of 10 bytes is put, and the registry opens the upload naming an `OCI-Chunk-Max-Length` of 10
- **THEN** the blob is sent in one request

#### Scenario: A declined mount with a small largest part

- **WHEN** a registry declines the mount of a blob, and its answer names an `OCI-Chunk-Max-Length` under 1 MiB that the blob exceeds
- **THEN** the mount is refused with the same names, and none of the blob's bytes is sent to the registry
