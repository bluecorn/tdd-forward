---
name: dialogue
description: Settle a unit's design, a plan or a decision with the human before anything is built. What the session can predict it states as assumed, what it cannot it asks as one open question a round, each answer is said back and tested, and ways are laid side by side with a recommendation only for a fork that remains. Use when the human says dialogue, or wants a design, a plan or a decision talked through and tested before the work.
---

# dialogue — a plan's decisions, settled in the human's own words

*It presumes a project under the method, a facts file and a diary. It is linked into a project's
`.claude/skills/` by the init skill's step 5, beside the `tdd-forward` skill, which calls it before the test list
and the brief by the Skill tool, "Call the Skill tool with \"dialogue\"", since a skill named in prose does not
reliably load.*

**What this is for.** A plan is a tree of decisions: one decision, once made, opens the decisions under it. The
dialogue walks that tree with the human until every path is followed to its leaf and no assumption is left
unsaid, and what it settles is what the test list and the brief are made from (`method.md` A5). The session does
not bring answers for the human to pick from. It says what it will assume, asks what it cannot know, and tests
what it is told, so that each decision ends in the human's own statement. Only where a fork remains after that
does it lay the ways side by side and recommend one. In a project under the method the dialogue is the first act
of a unit, before its budget document. It also serves a plan or a decision outside a unit, the same way: a plan
the human brings is walked as answers already given, each said back and tested. And it serves the configuration
dialogue at a project's start, where the configuration template's sections are what it has to cover.

## 1. Before the first question: the pre-read

The session finds the facts, and the human is asked for none. Before the first question, read what the questions will rest on
and record it in the project's facts file, each fact with its path and line, as a dated section, committed as a records commit:
the sources the project names as its design's origin, its canon or its dependency's source, for every feature the unit
touches; the tests those sources carry for those features, since a path they test is an item of the test list or a gap the bounds must
name; the toolchain's own way for anything the unit would build a mechanism for. An API fact comes from source and never
from memory. A fact found during the dialogue is appended as it is found. Read directly where a read suffices; an agent is
launched for a fact only on the human's word, its cost stated first. Where the project's rules do not yet name its design's
source, that is asked before anything else, open, and written in the human's words: the session does not word it.

**The cut: the least, before the opening.** With the facts read and before the map is drawn, the unit's draft is cut to what
its title needs. For each thing the draft holds, a question, a way, an expectation to come, ask whether the unit's claim
needs it. What the claim does not need is left out, and named in one line with where it could be asked later. What works as
built stays as built: it is stated with the map, the human's to object to, and it is not asked. A case that has not happened
in the units run is no question and no way; before a failure is given as the reason for a way, the records are read
for whether it has occurred, and the count is said. A thing the design's source asks and the cut leaves out is said to the
human as left out, with the unit whose dialogue could take it, and never struck in silence. The cut is shown with the opening,
and the human may put back what it took out.

## 2. The opening: the facts, what is assumed, and the map

**Which kind a thing is.** For each thing to be settled, the session asks itself whether it can predict the
human's answer. Where it can, the thing is no question: it is stated as what will be assumed, for the human to
object to. Where it cannot, it is a question, and it is asked open.

One message, then a wait, so that the human sees the terrain whole before any question rests on it. An index, not
the reading, which the facts file holds:

1. what was read, by path, and the facts file's section, each fact in one line with its number, so that a fact
   can be challenged before anything rests on it;
2. what earlier decisions already settle, with their dates, so that it is not asked again;
3. what the session will assume, in one batch, numbered, each with the fact it rests on: what the cut of section
   1 left as built, and every other thing whose answer it can predict; then what the cut left out, a line each;
4. the questions it cannot predict, numbered and titled in the order the walk will take them, each with the
   facts it rests on and with no answer attached; the questions under them stay unlisted, since the answers
   decide them.

The human's answer may object to a thing assumed, reorder the questions, add one, strike one or correct a fact.
A thing objected to becomes a question and is walked as one. A thing not objected to is recorded as assumed and
not objected to, which is not the same as confirmed. Where nothing is left to ask, the opening is the whole
dialogue, and the test list follows the human's word.

## 3. One question a round, said back and tested

Ask **one question a round**, the next chosen by the answer. A question waits while one it rests on is still
open. Questions are plain text in the chat, never a harness's question tool, so that the answer comes in
the human's own words.

**The question.** One message:

```
Q<n> — <the decision, in a title>

<the facts that bear on it, by their numbers: what happens today, and a concrete case where the decision shows>

<the one question, open>
```

It carries no answer: no ways to pick from, no recommendation, and no wording that holds the answer in it. A
question that turns on a fact gets the fact first, and is asked in the terms of the thing being decided: an open
question with no ground under it reads as vague. A question that talking cannot settle, how a thing should look
or run, gets a spike, kept as a record (`method.md` A4), and is answered in a line after it. A question the human
asks to have restated as steps is put again as a list, one step a line.

**The answer said back.** The next message opens with the answer in one sentence, in the session's words, for
the human to correct. A correction is said back again before anything rests on it.

**The answer tested.** Then one test of the answer, one a round, until none is left that the facts give:

- a consequence drawn from the facts, what else becomes true if the answer holds;
- a case at an edge, where the answer may not say what happens;
- a conflict with a decision already recorded, named with its date.

A contradiction is named plainly and not smoothed over. A test is not an argument for an answer the session
holds: where the session would have answered otherwise, it says so once, as its own view, and goes on. An answer
that is in neither the facts nor the earlier decisions is not refused for being ungrounded: the sources are read
for it and the facts appended, and where it diverges from the design's source the divergence is named, with the
criterion it would need.

**The walk is recursive, and depth first.** An answer opens the questions under it; each of those is
asked before the next question beside the one answered, and each of their answers may open questions of its
own, as deep as the tree goes. Each path is followed to its leaf. A leaf is an outcome, and it may or may not be
a failure: which it is, is found there and is not known before. A sub-question takes its parent's number, a dot
and its order, Q4, Q4.1, Q4.1.2, so that the tree is readable in the chat and in the diary; a question the
human opens, "I have not finished with question 4", reopens that path at its number.

**The walk ends** when no path is open, or when a path is agreed upon as a solution: the other paths still open
are then discarded. A discarded path is not walked and is not written into the diary. What is discarded is
another way to the same decision. The paths of the way agreed are still each followed to their leaf, since the
test list is made from them.

**The map restated between paths.** An answer deep in a path can change the top level: a question added, one
struck, one reworded, the order changed. So each time the walk returns to the top level, before the next
question is chosen, the map of the opening is restated in one line a question: settled, with its date; still
open; added by an answer, naming it; struck by one, naming it; discarded on an agreed solution.

**Ways laid side by side, only for a fork that remains.** This is the one part of the skill in which the session
brings answers, and it is entered in three cases alone: for a fork that remains after the human has said what
they want, and that the sources hold in more than one way; when there is an agreement on a path that is agreed
upon as a solution; or when the human asks for the ways. The fork is then put in one message:

```
Q<n> — <the fork, in a title>

<the mechanism in plain words: what happens today, what the choice changes, a concrete case where it shows>

1. <a way, grounded in the design's source by path and line, or labelled with its divergence and the criterion for it>
2. <a way, the same>

<one line on how each way fares against what the human said they want>

Recommended: <one way and its reason, resting on that line; the human's "yes" takes it>
```

The ways are an enumerated list, never embedded in a paragraph, as many as the sources give and never padded,
each stated as its best case. A way is grounded in the design's source, the project's canon, the dependency's
own tests or the language's own guide and more than one example of it, or it carries its label: a divergence and
the criterion that allows it. No way is made from another by changing a detail, and none is a mix of two
sources' ways called either one. A way that is in neither the facts nor the earlier answers, whoever proposes
it, is not listed until the sources are read for it and the facts appended; where only trying can tell, it gets
a spike. When the human asks to compare and contrast, the ways were not each grounded: re-ground them, and
change the recommendation when the comparison says so. The human takes one, by "yes" or by its number, or none
and gives their own.

**A thread ends in the human's own statement.** When the tests leave an answer standing, the session quotes the
human's statement as it will be recorded, in their words, and records it the same round, a line of the diary
(section 6). Where the human's last word was a "yes" to the session's wording, or to a recommendation, the line
says that it was.

**Either may question.** The human questions what the session puts in front of them, a draft, a list, a
drawing, a thing assumed, in the same way. The session answers from the facts, changes the draft where the
question shows its fault, and says what changed.

## 4. What a unit's dialogue covers

For a unit of work the dialogue is not done until it has covered, for the feature, within what the cut of section 1 left:

- the happy path, end to end, each step with the design's sources side by side, the step the project follows and its
  criterion where it is not the shape's;
- each path the sources define, followed to its leaf, an outcome that may or may not be a failure: its code, its text, what
  is released on that path and what the dependency's log says of it; an outcome a test can show is an item of the test list,
  one no test can reach is named in the bounds, so that the gate sees the gap;
- each behaviour sorted as the product's feature or the example's plumbing, the product the goal and its examples the means,
  a test of plumbing justified by a feature that needs it;
- for each expectation, the fake its test must rule out where one is plausible, the dumbest code that would pass named
  before any code exists;
- what no behaviour can observe, which stays in the bounds and never on the test list;
- an earlier decision the unit would inherit, copy or work around that diverges from the sources without a criterion that
  still holds: amended by a line of the diary that names what it supersedes, and acted on by dependence, a
  preparatory unit first when the unit depends on it, a line in the plan's revisits when it is independent, refactor
  steps inside the unit when no claim changes.

What the project's own testing configuration adds to this list, its kinds of test and the traces or effects it asks of them,
binds its dialogues beside it.

Each of these is covered by a thing stated as assumed, a question walked to its leaf, or a line of what the cut
left out. A way discarded on an agreed solution is not covered, and need not be; the way agreed is covered whole.

## 5. Reading an answer

A short answer settles the question asked and nothing around it. A "yes" to the answer said back confirms that
sentence and no more. Silence to a thing assumed is not its confirmation. Where ways were laid side by side, a
"yes" takes the recommended way and a number takes that one; the statements that framed the fork are recorded
as stated and are not settled by that word. A word given "for argument's sake" or "for now" is recorded with
those terms, reversible. When the human restates the mechanism in their own words, confirm or correct it
directly before adding anything. "I don't know" is an answer: it opens a fact to find or a spike to build, never
a guess recorded as settled.

## 6. The record

Each thread's end is written as a line of the project's diary, `harness/project/planning/diary.md`, in the same
round, appended at the file's end. The line stands alone: the date; the question's number and the decision in
one sentence, the session's words; the human's name and their statement as typed, whole; `Not adopted:` and the
ways not taken, where ways were laid side by side or one was set aside; `Supersedes:` and what, where the
decision replaces an earlier one. Where the human's word was a "yes" to the session's wording, or to a
recommendation, the line says so. The facts it rests on stay in the facts file, and the line cites one by its
number where it needs it. A line is never edited: a later line supersedes it. A round that settles nothing has
no line.

What the decision changes in the project's documents, its rules, its plan, its structure, is changed in place
in the commit that adds the line, so that each document says what is true now and the diary says how it came to
be. The things assumed and not objected to are one line at the dialogue's end, marked as assumed and not as the
human's word. A path discarded on an agreed solution gets no line. A case met in one dialogue that the human
turns into a rule for every unit is written where every unit's dialogue reads it, the project's rules and this
skill's section 4 among them. A table or trace shown in a reply goes into the facts file the same turn, or the
reply says it stands only in the chat. A dialogue that stops before its end leaves the questions still open in
the plan, in the walk's order with what each rests on and the things assumed so far, so that the next session
resumes at the map and not at the first question; the plan loses them when the dialogue ends.

## 7. The end

The dialogue ends when no path is open: each followed to its leaf, or discarded on a solution the human
agreed to, with no assumption left unsaid. For a unit, the test list is then made from what was settled by its own
skill, "Call the Skill tool with \"test-list\"", and the brief is written with it, the claim, the test list and
the bounds; the human reads and approves it before `setup`. Nothing is built, and no writer is sent a step,
until the human confirms what was settled.

## 8. What not to do

- Never ask the human for a fact; never offer a recommendation in place of one.
- Never put to the human what the unit's claim does not need, and never a question or a way for a case that has
  not happened; never strike in silence what the design's source asks.
- Never put as a question a thing whose answer the session can predict; never attach an answer, a way or a
  recommendation to an open question; never ask a question whose wording holds its answer.
- Never put two questions in one message; never skip the opening; never put every question in one round.
- Never take silence to a thing assumed as its confirmation; never record a "yes" to the session's wording, or
  to a recommendation, as the human's own statement; never record what framed a fork as settled by that "yes".
- Never smooth over a contradiction between an answer and a fact, or an answer and a decision recorded.
- Never lay ways side by side before the human has said what they want or asked for them; never make a way from
  another; never pad the list; never list a way grounded in nothing, and never refuse one before the sources are
  read for it.
- Never write a discarded path into the diary; never edit a line of it.
- Never act on the tree before the human confirms it.
