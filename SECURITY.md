# Security Policy

## Current Status

AathrixDB is an experimental prototype. It has not had an independent security audit, penetration test, sustained fuzzing campaign, or production-readiness review. **No version is currently supported for production or sensitive data.** The checks and tests in this repository do not establish that the code is free of vulnerabilites.

## Reporting a Vulnerability

Do not disclose exploit details, credentials, or affected private data in a public issue. Once the project owner creates a Github repository and enables private vulnerability reporting, use its Security tab to submit a private report. Until a private channel is configured, ask the owner for a verified private contact method before sharing details.

Include the affected version, platform, a minimal reproduction, impact, and any relevant logs with secrets removed. Do not access systems or data without authorization. The project does not currently promise a response time, a security SLA, or fixes for a particular release.

## Deployment boundaries

- The HTTP server only binds to loopback. It does not implement TLS and must not be exposed to the internet or treated as a production service.
- Static bearer tokens provide tenant and read/write scoping, but there is no independently verified identity system, per-agent authorization, token rotation, or query audit log. Agent owners, group names, and actor labels are caller-supplied. Anyone with local file or embedded API access bypasses the server's token checks.
- Database text, fields, vectors, provenance, and history are plaintext. Only image bytes passed through the encrypted-image helper are encrypted. Image captions and metadata remain plaintext. keys in process environments can be exposed to other processes, diagnostics, or crash dumps.
- Expiration and deletion hide records but do not physically erase history, old images, or backups. There is no secure purge, retention enforcement, of key rotation. Losing an image key makes its images recoverable.
- Use a private directory controlled by the service account. File locks are advisory, and an attacker who can replace database files or parent directories may bypass filesystem checks. Do not open the SQLite file through hard-link aliases or with other tools while AathrixDB is using it.
- Resource limits reduce some denial-of-service risks, but there are no per-tenant quotas, authenticated rate limits, query CPU deadlines, or bounded database size. Untrusted databases and untrusted users remain unsafe.
- Retrieved content and image butes are unstrusted. AathrixDB does not prevent prompt injection, validate image decoders, verify provenance, or establish the truth of a claim.
- The SQLite, OpenSSL, and zlib libraries are system dependencies, not pinned by `Cargo.lock`. Their versions and security updates aer the deployer's responsibility. The Rust-to-C bindings require independent review.
  
See [the security mode](docs/security-model.md) and [production-readiness gates](docs/production-readiness.md)