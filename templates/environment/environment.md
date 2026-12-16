# The environment of <project>

<!-- method.md A6: five contents and the provisioning, each "could" and never "has to"; per-machine values in
     instance.local.* beside this file, gitignored, the one place the word "local" belongs. Beside the five:
     the host tools a test spawns; the caches from the first unit; the temporary folder outside every package;
     a toolchain fact from the pinned version; a dependency's release by its hash. The answers to questions
     1, 5 and 6 of the testing configuration's dialogue land here. -->

- **The host and the toolchain**: <the platform>; <the language's toolchain, by its channel or at a pinned version, the
  project's choice, and how it is reached>; <the dependency's release, its archive's name and SHA-256, taken by hash and never built; or the submodule
  it is built from, marked `ignore = dirty` when its build writes into its tree>; <every package at the versions of
  the committed lock>; the core's binary built from `harness/core` into `target/`; <a C compiler, a linker, found
  how>; <the host tools a test spawns, by name>. A container is one way to provision all of it, never required. A fact
  about the toolchain comes from the version in use, never from a newer head.
- **The identity**: the keeper's commits, `setup`, `red-step` and `green-step`, carry the author git is
  configured with, as the commits by the human or the session do, so git has one configured on this host.
- **The resources an instance owns**: a temporary directory per test, made and deleted by the test, outside every
  package of the project's language, <where, by `TMPDIR`>; <a free port per test, taken how>; <the witness programs,
  compiled from where into the checkout's own build folder>. Nothing shared between checkouts but the caches, one per
  user at <path>: <the dependency's archive, fetched once, its hash checked, unpacked once>; <the language's package
  cache>; <a build cache, if anything is built>.
- **How the real dependency is reached in a test**: <in process through the library the build registers>; <peers on
  the loopback, no router or broker in the test runner>; <a witness in a process the test spawns>; <two ends of the
  project in one process>; <discovery or multicast off in every test's configuration>.
- **Provisioning of a fresh checkout**: <`provision.sh` beside this file, run once from the project's root: what it
  populates, resolves, checks and links; or the steps by hand; or nothing beyond the toolchain's own build>.
- **The hardware leg**: <none; or what no provisioning supplies, run by hand on the real device, named as a slot>.
  The end-to-end run by hand, outside the tests: <what, against what, at the path the instance file names>.
