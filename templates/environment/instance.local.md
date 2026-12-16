# This host, <date> (gitignored; the per-machine values of environment.md)

- the store or the vendored sources: <path>, read-only, synced by its own script
- <the language's toolchain>: <path>, <version>, <how it is reached>
- <a second toolchain, if any>: <its state>
- the package cache: <path>
- the core's binary: target/release/tdd-forward, built from harness/core
- <the dependency's release>: the archive <path>, SHA-256 <hash>, unpacked into <path> and linked from the checkout's
  <path> by <the provisioning>
- <the end-to-end run's binary, a router or a device>: <path, or "not yet", its path here when it is>
- the C compiler and the linker: <what, which version>
- <a tool a test spawns>: <path, version>
- the runtime of the writers' sessions: claude <version>
