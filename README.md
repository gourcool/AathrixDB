<p align="center">
  <img src="assets/banner.svg" alt="AathrixDB">
</p>

# AathrixDB

AathrixDB is a experimental database written in Rust. It combines flexible documents, directed relationships, exact vector and keyword retrieval, agent-memory conventions, and encrypted image storage. It an se either its own append-only journal or SQLite for local persistence.

**This is a prototype, not a production or security-ready database.** It does not solve all challenges for this was created. It has no distributed storage, SQL compactibility, build-in LLM, automatic embeddings, comprehensive authorization, or production-grade key management. Its server and encryption integration have not received an independent security review. Do not use it for sensitive data or critical workloads. See [the roadmap](docs/roadmap.md) for the distinction between implemented features and future work.

## What works

- Schema-free documents with text, nested typed fields, one optional embedding, caller-supplied provenance, confidence, and optional expiration.
- Atomic single-tenant batches, a custom checksummed journal or SQLite-backed journal, backups, and explicit recovery for a truncated native journal.
- In-memory lexical and scalar-field indexes, an explainable candidate planner, exact cosine similarity, hybrid ranking, and one-hop graph-constrained search.
- Directed relationships, provenance, document history, and per-document reads at a committed sequence.
- Short- and long-term agent memories, logical expiry, and shared-group conventions. Group names are not per-agent security boundaries.
- Image compression with zlib and authenticated AES-256-GCM encryption through OpenSSL, with an externally supplied key.
- A loopback-only HTTP server with tenant-scoped read/write tokens, plus Rust, Python, Javascript, Go, and Java clients.

These capabilities are deliberately small-scale. State, indexes, and history are kept in memory, opening replays the journal, and each write clones the current state. Vector ranking still scans compatible candidates. Performance and recovery have not been benchmarked or validated against power failures.