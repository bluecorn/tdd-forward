# The structure of <project>

<!-- required, a few lines allowed (method.md A6): the parts in build order, the boundary where the real dependency
     is met and how it is met in tests, which pass each part belongs to; which part fakes the one below it, where the
     project's testing configuration has fakes; the test folders as the configuration's layout declares them.
     Written at the install, and changed in place as the units settle it: the structure as it stands, git keeping it
     as it was. -->

<The project in one paragraph: what it is, its dependency and the dependency's pinned version, the shape it follows
and where that is recorded, the workspace form if the language has one.>

The parts, in build order:

1. <the boundary part, the native layer, the client, the driver: how it meets the real dependency in its own tests;
   how every part above reaches it in theirs, a hand-written fake where the project's configuration says so>
2. <the next part>
3. <...>

The boundary where the real dependency is met: <in process, on the loopback, by a witness program, by a broker per
instance; in which tests: the feature test, the boundary part's own tests, a test whose sequence is the dependency's>.
The end-to-end run by hand, outside the tests: <what, through what>.

One pass per unit, the parts in the order above as its test list needs them; a part arrives when a test needs it, never
because an architecture was assumed. The features and their order are in <the plan or the design's source>.

The tests live under <the test folder>, as the testing configuration's layout declares, with <support/> for the
helpers that are not tests.
