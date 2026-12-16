# The testing configuration of <project>

<!-- method.md A6: what is available in this project for writing and running tests, in the project's own words for
     the writers and in one fenced block of six lines. Filled at the project's start by the configuration dialogue,
     the dialogue skill with these four sections as what it covers, after the init skill and before the first
     unit's dialogue, and again when the toolchain or the tools change. The seven questions common to any project
     stand at the head of their sections in angle brackets; each is answered from the tree or the host and shown
     by path, or put to the human with the toolchain's own way stated as what is assumed; the answers to questions
     1, 5 and 6 go to the environment's definition and its instance file and are pointed at from here. Nothing is
     invented; a line to confirm says so. The writers read this file first and run four of the block's six
     lines; the keeper reads the other two, where the tests are, and nothing else of the file. -->

## 1. The layout

<Question 1, the language and the toolchain: which language, which toolchain, pinned to what version and reached
how; found in the manifests and on the host, asked only in an empty folder. The answer is the environment's first
content, `harness/project/environment/environment.md`, pointed at here by path.>

<Question 2, the layout: where code and tests live; the workspace form, if the language has one, and the root the
lines run from; how a test file is named; how a test is named inside it; where a new test goes; the declaration
the keeper needs, the test paths as prefixes from the root and, for tests inside code files, the marker line from
which to the file's end the lines are a test's; found in the tree, the toolchain's convention offered first in
an empty folder.>

- <the packages and their manifests; the root the lines run from>
- <the code under <path>; the tests under <path>; a test file's name <form>; tests inside code files <where, and the
  marker line, or none>>
- A test file carries one line pointing at its budget document, never a copy of the test list.
- A new test goes at the end of its file; a test whose claim stands and whose body changes stays where it is; a test
  whose claim changes is a new test at the end, the old one removed, the test writer's rule (`agents/test-writer.md`).

## 2. Writing a test

<Question 3, writing a test: the runner and the assertion library, at what versions; how a test states its claim as
its name, since it is by that name that the code writer is sent the test; the project's design rules, fakes or
mocks, the assertion forms it rejects as a test's only assertion, the kinds it labels and what each proves; found in the
existing tests, else asked with the core's own testing configuration, `harness/core/harness/project/testing/
configuration.md`, the worked example, as what is assumed; and, on the human's ask, the practices for testing the
project's kind of object, read from the framework's own guide and more than one example and never recalled, each with
its source into the facts file, returned as ways grounded or labelled, the human deciding.>

- **The runner and the assertions.** <the runner and its version as the lock binds it; the assertion library>
- **The claim is the test's name.** <the form: the item's sentence verbatim as the test's string name, or an
  identifier derived from it by a stated rule; how the runner prints a failed test's name, read from one run, so that
  the test writer reports the name as printed>
- **A red.** <what the runner reports for a failed assertion and for a throw; the stubs a test is written against
  answer a neutral value rather than throw, so that the test fails on its claim (`method.md` A2 point 1)>
- **The design rules.** <fakes or mocks, and how; what is asserted; the kinds the project labels, if any, and what
  each proves; the checks the project places and where, beside the fake an item names>
- **Rejected as a test's only assertion.** <the language's forms: a non-null, a type, a no-throw, "returns a list", a
  file written where its content is the claim, output that echoes the input, an expected value computed from the
  code under test>
- **The practices for this kind of object.** <project-wide, on the human's ask, with their sources; an object's own
  are read at its unit's dialogue and recorded there>

## 3. Running

<Question 4, running: the lines in the project's own tools, each run from the root; found in the scripts, the build
files, the CI and the toolchain's own way; how the runner names a failed test, read from one run of the suite and not
asked.>

The six lines, in one fenced block with these keys and no other, each from the project's root. The keeper reads
the first two, where the tests are. The other four are the commands a writer runs in its turn:

```
tests: <where test files live, path prefixes from the root, separated by spaces>
test-region: <the marker line from which to the file's end the lines are a test's, for tests inside code files; none>
one-file: <the line that runs one test file, {file} the path from the root>
suite: <the line that runs the whole suite in one process>
format: <the line that exits 0 when nothing would change>
analyze: <the line that exits 0 when the analyzer is clean>
```

- **How the runner names a failed test**: <read from one run: the line's form for a failed assertion and for a throw;
  what a file that does not build prints, no run, which is no red>
- **Build**: <no step of its own, or the line a run needs first, folded into the lines above>
- **Durations**: <the suite's and one file's on this host, so that the cost of a cycle is known>
- **Before a run** in a fresh checkout: <the environment's provisioning, once, named here so that a writer finds it>
- <a project whose tests sit in a code file with no marker to the end says here that the keeper leaves it unchecked
  there>

## 4. What the loop does not cover

<Question 5, the dependencies and the resources: how a test reaches the real dependency, what an instance owns and
how it reaches the code; found in the tests and the environment, else asked. The answer is the environment's third
and fourth contents, pointed at here.>

<Question 6, the host and the identity: the host-local values into `instance.local.*`; the keeper commits under
the author git is configured with, as the human and the session do, so git must have one on this host. The
answer is the environment's second content and its instance file, pointed at here.>

<Question 7, what runs outside the loop: the hardware leg, the tools run by hand, what is known and untested; asked.>

- The end-to-end run by hand: <what, through what; the environment's hardware leg>
- Mutation testing: <the tool and its line, run by hand on a unit's diff before the gate; or none, the break
  unguarded, said in each acceptance>
- A repeated run of the suite: <where the tests start a process or wait on one, the line and how many times,
  run by hand before the gate, its count and its failures into the acceptance; or none>
- <what is known and untested, by name>
