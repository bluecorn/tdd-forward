# What the writers may read

<!-- method.md A6: outside the tree a writer reads only the dependency's source the brief names, and an
     API fact comes from source and never from memory. This file is the list each brief narrows in its bounds to the
     files its test list touches; the host's paths are in harness/project/environment/instance.local.*, gitignored. -->

- <the dependency's source, pinned, by path: a submodule at its tag, a vendored copy; within it, what a brief names
  per feature>
- <the dependency's own tests, by path, read into the pre-read for every feature a unit touches>
- <the language's own sources where a unit needs them: the SDK, the package cache, by path pattern>
- <a specification the project follows, by path>
- this folder; the environment's definition

Excluded by name: <other implementations of the same thing, references and not the source>; the web; <the rest of any
store on the host>; `spikes/`, records and never a unit's input; <a sibling project whose design was adopted and whose
code is never read>.
