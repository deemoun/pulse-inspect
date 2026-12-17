# Moving to 1.0

## From 0.9

No API changes are required. Refresh cached indexes and recreate saved record bookmarks because the parser fingerprint includes the package version. The release candidate uses the same inventory and envelope schemas.

## From 0.8

Keep the existing single-APK entry points. The default CLI and library feature selection are unchanged. Pin the minor version when adopting a pre-1.0 release. The minimum toolchain for the default package is Rust 1.89. The optional Lottie renderer requires 1.92.

## Desktop clients

- Continue using `PulseInspect::open`, `flutter(plugins)`, `unity()` and `native()`. Directory-only `summary()` and `capabilities()` work without default features. Capability candidates are hints. A missing debug Kernel does not preclude asset inspection.
- Use `InspectError::code()` for stable categories at the facade boundary. Keep a wildcard for future stage and error variants. Existing low-level APIs retain their error types.
- Pass a shared `deep::Control` through the builder. Batch positions are zero-based. The final batch event reports total completed. Individual reads report their own byte counts. Cancellation is cooperative. A third-party decoder may finish a call before cancellation is observed. Worker callbacks must be thread-safe.
- Use `stream_async` on a Tokio runtime. The sink runs on a blocking worker. Returning false stops further documents. Keep the callback short or use a bounded channel for backpressure. Per-document failures are delivered to the callback.
- Raw queued exports use numbered files in input order. Save the list of virtual paths separately. Existing files are never replaced. Previously completed members remain on cancellation. A writer passed directly to `copy_member` can contain partial bytes after failure.

## Persistence

- The inventory remains schema 3. Index uses its own schema and parser fingerprint. Refresh stale summaries from the APK. Desktop report envelopes use schema 1. Dispatch on kind before decoding data. Legacy CLI payloads remain unwrapped.
- Store bookmarks with the APK identity in your application. Member bookmarks are checked by path and expanded SHA-256. A record also requires the same parser version. A changed ordinal or missing member may require reselection. Never carry object IDs across arbitrary rebuilds.
- Keep all caches in a trusted, application-private directory. The expanded cache holds extracted libraries. Persistent checkpoints use a separate directory named pulse-index-v1. Only the checkpoint cache receives best-effort pruning at 256 MiB. Delete old expanded data according to your own retention policy.

## Parser limits

Use `Kernel::components` for concatenated inputs and `Kernel::types` for a single v60 component. Unsupported revisions preserve bounds only. Class declarations and explicit route tables do not describe runtime widget instances. Unity PPtrs resolve relative to a containing file, and sprite export currently accepts unrotated rectangles. See [validation](VALIDATION-0.9.md).
