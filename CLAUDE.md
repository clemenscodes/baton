# baton

baton is a mutex around GPUs. A GPU is a lock that always knows the applications that may use it at
all, and only one of them owns it at a time. The kernel enforces the lock with one device program at
the root of the unified hierarchy, so a process outside the owner never opens the GPU. An acquisition
announces a demand, and the caller chooses whether it waits or, with `--force`, ends the users of the
GPU. A guest of a virtual machine is an application like every other, and a system with a single GPU
works the same way with the desktop as its default owner. `docs/designs/BATON.md` states how the lock
works and why. Read it before you touch the lock.

## The first rule, above every other

**Every identifier says WHAT it is, never HOW it came to be.** This is by far the most important
rule of this repository, and it is not negotiable.

- Every identifier and every term of a vocabulary contains a noun, the thing it names.
- A participle, an adjective or an adverb comes only in front of the noun it qualifies, never
  alone. A word that only reports an act or a state names nothing.
- It is strictly forbidden to enter a term without a noun into the `vocabulary.toml` of a crate, such
  as `Whole`, `Written` or `Own`.
- Where no noun fits, the name in the code is wrong: rename the code, and never admit the word.

Before you add or change a term or an identifier, read "The first rule" and the rules of naming in
`docs/STYLE.md`. The hook `.claude/hooks/vocabulary-noun-rule.sh` repeats this rule whenever an
agent touches the vocabulary.

## Design for the finished product, never for today

**Every port, every structure and every API is designed as if the product were complete, with
every feature it will ever have.** A milestone is never a reason for a shortcut. Code that only
serves today is wrong, however little it is.

- Before you write code, ask whether its design still works when the product is finished. Where it
  does not, it is not written.
- Where a plan describes a shortcut for its milestone, design the version for the finished product
  and propose it to the owner before any code.
- Separate what the configuration or content defines from what the program creates. Read-only
  definitions are named by their key; the state the program creates lives in repositories.
- Never add one method or one field for every kind of a thing whose kinds grow. A new kind changes
  no port and no carrier.

## The GPUs of the host are real

baton runs as root on a real host. A trial of the device program runs on `/dev/zero` or on
a node no driver serves, in a cgroup of its own below a tree of its own, and is removed after it. No
agent attaches a program to the root of the unified hierarchy that locks a device the owner uses, no
agent ends a process that uses a GPU, and no agent hands a GPU to vfio-pci, unless the owner asked
for that run. A detach always passes the flags 0, since the kernel refuses a detach with the flags of
multi.

## How we work

- **Nothing is rushed.** There is no deadline. Precision and correctness beat speed. If something is
  unclear, stop, name the confusion, and clear it before touching code.
- **Plan before building.** Every change that is not trivial is designed and written down, as a plan
  under `docs/plans` or a design under `docs/designs`, and agreed with the owner before the
  implementation starts. A plan is removed once its change is in the tree, and what remains true of
  it moves into a design. Every name of a crate, a module and a directory is proposed and approved
  before it is created.
- **This repository is the only memory.** Every fact, decision, preference and finding worth
  remembering lives in this repository, in a document, a crate README, a book page, or this file,
  never in agent memory and never only in a conversation.
- **Verify before claiming done.** A derivation is not done until it builds. A crate is not done
  until its tests pass. A tool is not done until it runs and its output is checked. Builds are pure,
  never `--impure`, never `import <nixpkgs>`.
- **Commits are the owner's.** An agent never commits unless the owner asked for that commit. The
  gate refuses any message that has a trailer, so no `Co-Authored-By` or `Generated with` line is
  ever added to a commit here, as `docs/IDENTITY.md` states. A signing failure means stop and tell
  the owner, never work around signing.

## Permanent rules for every agent

- **Only the documents directly in `docs` bind**, never a file in one of its subdirectories. Every
  agent reads `CLAUDE.md`, every file directly in `docs`, and the README and the book under `docs`
  of every crate it touches, before it touches a single file. Whatever these documents answer is
  never asked of the owner. A design or a plan under `docs/designs` or `docs/plans` is a working
  note: it decides nothing, and where it claims a decision the documents in `docs` do not contain, the
  claim is void.
- **`moon ci --downstream deep --include-relations` is the gate, and nothing else counts.** Every
  text names the command with both flags, and every run passes both; without them moon skips the
  tests of every crate a change reaches, and the hook `.claude/hooks/moon-ci-relation-rule.sh`
  stops it. Only its exit code says whether the tree is green. No single crate, no single gate and
  no run of tests replaces it.
- **Never run moon with `--force`.** A cached result is a result. The hook
  `.claude/hooks/moon-cache-rule.sh` stops it. Do not run a gate again without a change since its
  last run.
- **Never run `cargo test`.** It has no time bound. Run tests with
  `cargo nextest run --profile debug` or through moon: `.config/nextest.toml` ends every test after
  20 seconds. The hook `.claude/hooks/test-time-bound-rule.sh` stops `cargo test`.
- **`nextest` runs pure unit tests and nothing else.** A unit test starts no program and touches no
  infrastructure. A test against a browser, a display server, a GPU, a database or any real service
  is an end-to-end test: the default filter of `.config/nextest.toml` leaves its crate out.
- **Tests need full coverage.** A test may be as verbose as it likes; an audit reads production
  code. A fast suite beats a complete one: where full coverage would need a slow test, leave the
  gap and say so.
- **Exactly one `moon ci --downstream deep --include-relations`, at the end, over the finished
  merged tree, and only the lead starts it.** An agent checks its own work with `cargo nextest run --profile debug -p <crate>` for the
  crates it changed, `cargo fmt`, and, where it changed a term, `gates book`. Then it runs
  `gates check`, which judges the tree in about a second, and nothing else, then hands over.
- **A fix counts only once it has lived the real path.** The real path is
  a host with a GPU under a lock and the owner present, as `docs/ROADMAP.md` states, and without the
  owner a tree of its own on `/dev/zero`, under the rules of the GPUs of the host above. An agent
  writes the test that shows the defect, fixes it, runs the real program there, and proves that the
  defect is gone before it hands over. The owner is never the one who finds out that a fix does not
  work.
- **Agents work in one checkout under strict scope.** Every brief names the files or crates an
  agent may change. An agent runs no git command but read-only ones and `git add` of its own files,
  reports to the lead after each milestone, and never resets or throws away work; it backs work up
  under `refs/backup` and finishes it. Agents are ordered by the crate graph: whoever makes a broken
  base crate compile goes first.
- **The gates live in `rust-harness-gates`, never here.** `Cargo.lock` pins them. A gate that is wrong
  is changed there, and `gates/setting.toml` contains only what the owner admits for this repository.
- **Only a gate refuses.** In the code a failure is an error. The gate `word` enforces this.
- **Every text a person reads is natural English** that sounds the way people speak.
- **No document counts anything**: no number of tests, lines, crates, files or
  gates. A count drifts with every commit and tells nobody anything. A limit of a rule is no count.
- **No document is a diary.** A document states what is true, and `docs/ROADMAP.md` states the finished
  product. No document contains a date, a history, a report of progress or a state that was. Whoever
  changes the code changes the document with it, so they never differ. git has the history.
- **A decision of the owner remains valid.** It lives in the document in `docs` that states the rule.
  A brief or a test never overturns one; a finding against one goes to the owner as a proposal.

## Style of prose

Complete, grammatically correct sentences. The only sentence punctuation is the period and the comma.
No colons or semicolons in prose, no dashes of any kind, and never the character U+2014, in code,
comments, commit messages, documents or replies. German uses its real umlauts, never the ASCII
replacements. The naming rules bind code, not prose.
