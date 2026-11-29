# Teaching Rails

**A manual for building software with a personal AI**

*Draft — 2026-11-29. Written from the working record of one project, the Emerald Node editor, built in a single day with an AI assistant. Nothing in this manual is theory first: every rule below was written after the failure that taught it.*

*License: CC BY 4.0*
*Author: Elaina (Scarlet1987 on GitHub)*

---

## What this is

This manual is for a personal AI user — someone building their own software with an AI assistant, on their own machine, for their own use. Not a team. Not a company. One person, one assistant, one program.

"Teaching rails" means the guardrails that keep AI-assisted building on track. An AI assistant is fast and willing, and that is exactly the problem: it will build the wrong thing quickly, rebuild it three times, and call each version done. The rails in this manual stop that. They are not about writing better code. They are about making fewer trips — study before building, say the plan back before building it, prove it in a preview before building it for real, and keep a record so no failure is ever hit twice.

Everything here was learned the hard way, in one day, while rebuilding a node editor from the ground up. The numbers in this manual are measured from that day's record, and the sources for each number are listed at the end. Where a number could not be measured, this manual says so plainly instead of guessing.

## Who it is for

You, if you:

- build software with an AI assistant and find yourself re-explaining the same thing, or rebuilding the same feature twice;
- work on your own machine and want the program, the model, and the data to stay there — local-first, no rent, no subscription for the tools you own;
- are willing to study first and build second, because the study is what makes the build fast.

You do not need to know the jargon in this manual to use it. Every term is explained in plain words where it first appears. If a daily user would not know a word, this manual says it in plain words or it does not ship — that rule is in here too.

## What this manual is not

- It is not a programming course. It will not teach you a language. It teaches you how to direct an AI that writes the language for you.
- It is not a list of prompts. Prompts go stale; the method does not.
- It is not a claim that the work it describes is finished. The editor this manual comes from is a working program with open decisions still on it — cycles, duplicate names, size limits — listed honestly in the worked-experience section. A manual that hides its open questions is a manual that will mislead you.

## How the programs in this manual appear

Programs in this manual are screenshots only. No program code is embedded here. Where a program is named or described, the manual points to where it lives — the project repository — and the reader tracks the program down there. A manual that carries the code in it goes stale the moment the code moves; a manual that points at the code stays true.

---

## 1. The method — seven rails

These seven rails are the whole method. Everything else in this manual is detail under one of them.

### Rail 1 — Study first. The spec is the study.

Before building anything new, study it first. A study is a short written record: what the thing is, how the tools that already do it work, what the rules are, and what the traps are. The study is the spec. A build with no spec is a build that gets rebuilt.

The proof from outside this project: a programmer named Dave Plummer wrote a 107-page spec for a task manager, and an AI built the first working version from that spec in about four hours, then spent six weeks refining it. The spec was the work. The build was the easy part.

In our day, six studies were written before the builds that needed them. One study showed the pop-out was dead by design before another round was spent polishing it. One study named the three parts of a drag before the drag was fixed. One study wrote twenty rules for vector art that the next builds could be measured against. Each study cost one round of work. Each one saved the rounds that rebuilding would have cost.

Rule: one research round before building in unfamiliar territory. Study first, build once.

### Rail 2 — Read back what it is FOR, in plain words, before building.

Before any build, say the plan back in plain words — and say what the thing is FOR, not what it does. Then wait for the other person's tap. A gap in the read-back is a question, never something to fill in by guessing. Every misread in our day was an inferred consequence presented as a rule.

The live proof: a snap switch was built twice because the read-back asked what the switch does, not what it is for. "Snap is for lining things up; off is for placing anywhere" would have saved the round. A Master Output feature was built four times across one day because the read-back kept guessing which version was wanted. Saying the FOR back first would have saved three rounds.

Her words on the rule: when a control's purpose is ambiguous, read back what it is FOR, not just what it does.

Read-back is also the explanation. When someone is stuck for words, saying it back in plain words is what makes it click — they can see it, correct it, and direct from it.

### Rail 3 — Preview before building. Nice, not final.

Work it out in the preview before building it for real. Never build the real thing and then tear it apart because it was not previewed first.

A preview is high quality, fast to make, and cheap to run. High quality means it looks right and works for real — the buttons do what they say. Fast to make means it goes up in one pass, not a struggle. Cheap to run means plain, light materials, nothing heavy behind it.

A preview is not disposable — it is kept, it is tapped, it is the record of what was decided. And it is never the final product. Do not struggle to make it one. No real model behind it, no real files, no real hardware behind it. Make it nice, but do not make it a final product.

Her words, which are the verse for this rail: "all previews need to be high quality fast to make and cheap to run not disposable but still not to a full build strugle make it nice but dont make it a final product". And the amendment: "i can test everything and it works before it goes into final production."

### Rail 4 — One tap at a time.

Decisions come one at a time, never stacked. One question, one tap, then the next. Stacking decisions is how a wrong choice hides inside a batch of right ones — and how a correction costs a full round to untangle.

Taps that are independent can go in one message. Questions that are independent can go in one message. But a decision is one tap.

### Rail 5 — One touch per code per pass.

Her words: "make token analysys use fewer tokens per pass by not correcting or changing the same code twice."

One pass touches each piece of code once. If a piece of code needs correcting again, that is a new pass with a new reason — not a repeat touch inside the same pass. Each re-touch is a full round: a builder re-reading the whole file and re-verifying it. The round is what costs.

The evidence: one feature corrected three times in a day cost four rounds, three of them rework. One switch built twice cost two rounds, one of them rework. Together, 5 of the day's roughly 26 build rounds bought nothing — about one round in five. The feature ended up where the first build should have put it.

### Rail 6 — Save every decision the moment it is made.

A decision that lives only in chat is a decision that will have to be re-made. Conversations get summarised; summaries lose detail; lost detail forces re-decisions, and every re-decision is a round.

Write the decision down the moment it is tapped — in the project's memory file, in the log, wherever the record lives. Not at the end of the session. Later is after the summary.

### Rail 7 — One build round per change. Queue, never stack. Batch the fixes. Verify only what changed.

Three rules that belong together:

- **One build round per change; queue, never stack.** Two builders on one file means one of them builds on a stale copy. The canvas resize waited for save and load to land. The save rule waited for the drag leftovers. Waiting is cheaper than unpicking.
- **Batch fixes into one repair round.** Audit first and find everything, then fix everything in one round. One audit found 17 failures; one repair round fixed 13 of them. Never send a builder to fix one failure when twelve more are known. Collect, then repair.
- **Verify only what changed, plus one invariant sweep.** A verification that re-reads the whole file and re-runs the whole audit after a one-line change costs as much as the build. Verify the changed behaviour with a live gesture, and sweep the invariants that could have broken — nothing more. Full re-audits are for after the dust settles, not after every tap.

---

## 2. The Bible priority checklist

The Bible is the priority checklist run before shipping any code change — yours or a subagent's. The loop under everything: define, then select a course, then test, then implement only if it passes, and cycle back if it does not. A fix that has not passed its test does not ship.

Run the checklist in this order. Do not skip ahead.

### Step 0 — The loop (under every item)

- Defined: what exactly is wrong or being changed, in one sentence.
- Course selected: the smallest fix that addresses the definition.
- Tested: the fix was run — compiled, parsed, tested, previewed — not just reasoned about.
- Pass means implement. Fail means cycle back. Do not ship anyway.

### Step 1 — V: version drift (top priority, always)

Version drift is the first check because it is the most common failure and the hardest to see. Drift means two versions of the same screen surviving in the same build — old code the user can still reach, sitting beside the new code.

- **Grep the markers.** Search for the markers of the old version — old gating words, old titles, old screens with no callers. Zero old markers is the pass.
- **Check the callers.** Is every changed file reachable from the shell, the menu, or the home screen? A file with no callers is dead code — note it, do not chase it. A file with callers that still gates or titles the old way is a survivor.
- **Check the preview against the notes.** Does every field in the approved notes appear, with its header always visible? A field that only appears after finding a "show all" button is old code, no matter what date the file carries.
- **One job, one look.** No second look for the same job. Two different chevrons, paddings, or borders for the same component is drift.
- **Collapsible is current, hidden is previous.** A collapsible header is always visible, with an arrow that shows open or closed, and a tap opens it. That is depth by scrolling and tapping, not concealment. If a field is not listed at all until the user finds and taps "show all", it is hidden, and it fails.
- **Every survivor is migrated, deleted, or marked with an explicit dated deferral.** Never leave a survivor unmarked.

After the fix: grep the markers again and get zero old markers, the analyser clean, the preview showing one look, and no data loss.

One line: one job, one look, everywhere.

### Step 2 — COS G (always, in order)

The four checks, in order. The full list, with every check stated plainly, is section 3 of this manual. In short:

- **C — Crash risks.** Name what can fault, panic, or terminate. The fix handles it or wraps it — not just the happy path.
- **O — Orphans.** Dead code, unreferenced strings, abandoned paths, zombie processes: named, and removal verified not to break dependents. No dangling references left to anything deleted.
- **S — Syntax.** The exact file, line, and character of every error; fix applied; compiled or parsed to verify. When removing an import, check the parent file and every file that takes its symbols from the parent, and every test that imports the file — a removal that only checks the parent will break the rest.
- **G — Ghosts.** No rogue background tasks, leaking daemons, or parasitic listeners left running; vectors secured.

### Step 3 — MDI T and LRR (always)

- **M — Missing dependencies or imports.** Every referenced package, module, and file exists; import paths spelled right; local assets present.
- **D — Linker.** Every declared function has its implementation; build scripts link the libraries. Headers without bodies is a fail.
- **I — Init and types.** No unassigned pointers or objects at boot; types match what startup expects; null checks and defaults where needed.
- **T — Config and environment.** Required keys and settings present and well-formed; config files parse. Validate before shipping.
- **L — Logic.** Bounds, precedence, and state tracking checked — off-by-one, less-than versus less-than-or-equal, stale state.
- **R — Runtime.** Illegal operations guarded — divide by zero, index out of bounds, null use — with defensive handling or validation.
- **R — Resources and interfaces.** Streams and files closed, memory freed, queries sanitised, timeouts handled.

### Step 4 — SCNP, HNSI, DCSR (when the work touches them)

- **SCNP:** security (sanitise inputs, no leaked secrets, access controls), concurrency (races, deadlocks), network (retries, heartbeats, schemas), performance (profile, indexes, caching).
- **HNSI** (hardware work): bus faults, link failures, signal corruption, protocol mismatches.
- **DCSR:** data integrity (transactions, validation, backups), concurrency conflicts (file locks, single-writer), security gaps (debug ports local-only, request validation), regression (tests pass, dependencies pinned).

### Step 5 — TOKENS (when the work touches context)

Tokens are the scarce resource on an ordinary machine. A turn that wastes tokens wastes the turn. The full token rules are in section 5 of this manual; the checklist version is:

- Budget counted before the turn runs. Only the context the job needs is loaded. Entities kept, history summarised. Eviction by summarising with an audit trail, never silent deletion. One source of truth per fact. Cost labelled before load.

### The falloff rule

Human perception is the budget. Past about 75 frames per second, and past about 256 shades per colour channel, the eye cannot tell the difference — so anything outside perception is falloff and gets cut. Build to the limit a person can perceive and no further. Finer than the limit is cut. Coarser than the limit is cut. The boundary is measured, not guessed — and it moves as screens improve.

---

## 3. The COS G list

This is the full COS G list, stated plainly. Each letter is a check with a definition, a course of action, a test, and an implement-or-cycle-back step — the same loop as the checklist. Run them in order: C, then O, then S, then G.

### C — Crash risks

**Define the crash risk.** Identify what condition can cause the application or system to fault, panic, or terminate unexpectedly. Name it concretely: a lookup that finds nothing, a number too big for its type, a division by zero, a string sliced past its end, a file that fails to open.

**Select a course of action.** Determine the right strategy, patch, or error-handling wrapper to prevent the crash. The fix handles the bad case, not just the happy path.

**Test the course of action.** Simulate or execute the patch in a controlled test environment. Write the failing test first: the test must fail before the fix and pass after it. A fix without a failing test first is a claim, not a fix.

**Successful course of action: implement.** Apply the fix. **Unsuccessful: take it back through the cycle.** Return to definition and select a different approach. Do not ship anyway.

The worked rules from our day:

- **Never unwrap a lookup.** An unknown endpoint skips and is noted, never panics. Test: a layout naming a block that does not exist.
- **Do arithmetic in a type bigger than the inputs.** Row percents sum in a 64-bit number; coordinates in 64-bit, clamped. Test: two cells of 3,000,000,000 percent.
- **Never subtract-then-absolute.** Use an absolute-difference operation that cannot overflow. Test: a percent of 2,147,483,648.
- **Never slice a string by position without a length check.** Use a safe read with a fallback. Test: a two-character colour code.
- **A zero divisor is "no unit", never a divide.** Test: a unit of zero.
- **Never return a partial run order.** If the order is shorter than the node count, fail and name the cycle. Test: A runs B, B runs A.
- **Check the slug after it is made.** Two different labels can collapse to one slug — "A B" and "A-B" are the same slug. Collide loudly or suffix deterministically. Test: both labels on one board.
- **Declare the limit, reject over it.** Never silently clamp. A limit that is not declared is not a limit. Test: a height above the declared rows.

### O — Orphans

**Define the type of orphan.** Dead code, abandoned file paths, unreferenced strings, zombie processes lingering in the system. Name each one.

**Select a course of action.** Decide whether to archive, clean up, re-link, or purge the orphaned asset.

**Test the course of action.** Verify that removing or modifying the orphan does not break dependent references. Search the whole project for the deleted symbol before removing it — a name can be referenced from a file you did not open.

**Successful: implement.** Clean up the repository, file tree, or process table. **Unsuccessful: cycle back.**

The worked rules from our day:

- **Labels are not ids.** Two blocks may share words, never an id. Reject duplicates loudly. Test: two blocks named the same thing.
- **A staged copy is an orphan waiting to happen.** A copy made for installing goes stale the moment the source moves. Never install a staged copy you have not re-checked. Test: the staged copy's fingerprint equals the current export's fingerprint. (This one has its own failure in the log: a staged copy went stale, and the fix was to re-export fresh, not to keep the old copy.)
- **Backups are not orphans, but scattered backups are a mess.** One directory, one naming scheme, one manifest — or "which is current" can only be guessed from file dates, which change on copy, restore, and clock skew.

### S — Syntax errors

**Define.** Violations of the grammatical and structural rules of a programming language: missing semicolons, unclosed quotation marks, mismatched parentheses or braces, wrong indentation.

**Where the error occurred.** Isolate the exact file, line number, and character position.

**How to fix.** Apply the correct grammar, delimiter, or keyword adjustment.

**Test the fix.** Compile or parse the code to verify the correction. **Success: implement** — save and commit the corrected syntax. **Unsuccessful: attempt to solve again** — return to troubleshooting and isolation.

Two rules that cost a real day when skipped:

- **Import removals must cover every file that shares the import.** Files that take their symbols from a parent file's imports will break silently if you check only the parent. Grep the parent and every dependent file and every test that imports the file before removing an import. One missed removal broke compilation on two branches.
- **No god files.** No single file over 500 lines. Split, do not add baselines. A file that big cannot be held in one head or one check.

### G — Ghosts (anything parasitic to the host system)

**Define the ghost.** Rogue background tasks, memory-leaking daemons, unauthorised background network listeners, parasitic injections. Audit the vector: who, what, when, where, how.

**Select a course of action.** Quarantine, kill, or isolate the parasitic process.

**Test the course of action.** Monitor system resource usage and activity logs to ensure complete removal.

**Successful: implement.** Secure the system vector to prevent reinfection. **Unsuccessful: cycle back.**

The worked rules from our day:

- **Never copy markup and call it live.** Copying a page's markup carries no wiring and no state. A copied page is a photograph — it can show, it can never work. Test: flip a control in the popped-out window. If it is dead, the rule is broken.
- **Never fetch a font from the web in an offline app.** An offline program that phones home for its letters is not offline. Test: audit with the network off — zero external requests.
- **Label what it really is.** A recorded table is not a live scan; a static line is not a status. Test: read the panel with no machine attached. If it claims a live reading, it is lying.

---

## 4. The worked experience — what we did, with the real numbers

This section is the proof. Everything in it happened on 2026-11-29, in one day, while rebuilding a node editor from the ground up with an AI assistant. The program is the Emerald Node editor. It lives in the author's public repository under the handle Scarlet1987 — track it down there; this manual does not carry the program in it.

### The program

The editor is a node workspace: boxes on a canvas, wired together, run in order, with a watchdog that refuses to open the preview if the graph is wrong. It has three tabs: Mechanics (all of the nodes), Face (the layout board, the organisation for the pretty face), and Log (every log item, in one place). Its Master Output is a button that opens the whole render as its own separate live window, at 80 percent quality — highly detailed yet unfinished, every element clickable — so the placements can be seen nearly finished while small fixes still live in the editor.

The stack is the standing method: an HTML face with a Rust shell, the same language to the same language, no browser in the sandwich. The face is a single file. The shell is a small native program that carries its own web view.

The numbers, measured:

- **The face is one file, 240,509 bytes**, at the version installed on 2026-11-29. (The live preview has since grown with the Log tab; the numbers here are the installed version, and the manifest in the project states which build is current.)
- **The installed program is about 9 MB.** Most programs people meet are a hundred megabytes or more because they ship a whole browser each. This one borrows the system web view, so the method keeps programs small — the same face, a different shell, ten to twenty times smaller.
- **The engine is a small Rust crate with 20 tests, all passing, linter clean, zero crash paths in non-test code.** Every crash fix started with a failing test. The end-to-end output is byte-identical to the stored fixture.
- **The study compliance audit graded 126 rules against the editor: 46 passing, 72 failing, 5 unproven, 3 open decisions.** Read honestly: most of the failures are features not yet built — wire gestures, three-layer snapping, a real minimap, a database store — not defects in what exists. The audit measures; it does not flatter.
- **The failure log holds 41 entries, and all 41 are fixed.** Each entry is broken down the same way: who, what, when, where, why, how. The log is the record, and the record is what stops a failure being hit twice.
- **About 26 build rounds ran in the day, and 5 of them bought nothing** — roughly one round in five, all misreads. One repair round, run after a full audit, fixed 13 failures in a single round. That is the model: find everything, fix everything, one round.

### The failure log — the pattern, and the most teachable failures

Every failure in the log follows the same six questions: who, what, when, where, why, how. A failure is only useful when it is named, dated, and turned into a rule with a test. The rule it wrote is the closing line of the study that collected them: a failure you cannot name is a failure you will hit twice.

The most teachable failures, in plain words:

- **The same feature misread three times.** The Master Output direction was misread twice in a row — first as "remove the tab", then as "the tab stays and pops out" — and corrected twice, on the author's own words. Four rounds for one feature. Rule it wrote: read back before rebuilding; never infer an unstated consequence.
- **The snap rule misread.** The snap switch was built as a grid-snap off switch when it meant alignment for straight lines, and free positioning when off. Two rounds for one switch. Rule it wrote: when a control's purpose is ambiguous, read back what it is FOR, not just what it does.
- **The staged copy went stale.** The copy made for installing was an old version; the preview had gained the pop-out, the drag ghost, the render window, pinning, and the snap toggle after it. Rule it wrote: never install a staged copy you have not re-checked — re-export first.
- **The labels that lied.** A "scan" button showed hardcoded hardware strings on a timer — no scan. A log line said a service was ready — it was a fixed string. A font was fetched from the web in an offline app. Rule it wrote: label what it really is.
- **Empty and missing are different data.** A deliberately saved empty board was treated as "no graph" and the example board reloaded, because the loader read a count of zero and could not tell saved-empty from never-saved. Rule it wrote: carry empty as data, in an envelope with a version, a time, and an explicit state — never as a bare zero.
- **The newest truth lives in the write-ahead log.** A live store held a fresh board while the backups held an older graph, and a read that looked at the main database file alone saw only the last checkpoint. Rule it wrote: read through the database, never around it — the newest committed state lives in the log, not in the main file.
- **The pop-out that died.** A popped-out tab's controls were dead because copying a page's markup cannot carry button wiring or drag state. Rule it wrote: move the live node, or boot the same app again from shared state. A copy is a photograph.
- **The drag that lost the box.** The drag handler collapsed the box in place and only the drop marker moved, so the box seemed to vanish until the drop. Rule it wrote: a drag is three things — the source stays dimmed holding its space, a ghost follows the pointer, the landing is marked.
- **The handles that shrank.** Handles sized in world units showed 18 pixels at one zoom and 4 pixels at another — too small to see, let alone grab. Rule it wrote: hit size is wanted screen size divided by zoom.

### Run refreshes the log

The log is not a dead file. When a fix is made and Run is pressed, the full check runs, and the check itself tells the log to update. What passes moves to fixed; what fails shows up open, right then. The Log tab is where the log items live — it saves space on the main screen, and it is a convenient place to copy a failure out and paste it into an AI of the user's choosing, for the fix. Every entry carries a copy button; copy-all takes the visible log as clean plain text.

### What is still open — said plainly

These decisions were left open on purpose, because they are the author's call, not the method's to make:

- Cycles in a graph: refuse with an error, or note them and carry on? The engine currently returns a short run order silently — the one behaviour the graph study says never to do.
- Duplicate labels: reject them loudly, or allow them with builder-assigned ids? Two studies in the library disagree on this, and the disagreement is recorded, not hidden.
- Size limits: declare the bound in the format and reject over it, or keep clamping? No standard exists for the number; any number picked is the author's own documented choice.
- One link per input: reject a second wire, or replace the first?
- Wire shapes: curves only, or a cycle of curve, straight, and step?
- Zero-size blocks: reject them, or clamp them to zero?
- Hit size at low zoom: the cap that stops rings overlapping also drops the ring below the 24-pixel floor at 20 percent zoom. Which trade-off wins?
- Opening a file: should it overwrite the live autosave copy, or not?
- Board-handle arrow keys: keys and drag disagree on two of the four handles. Which direction is right?

A manual that lists its open questions is more useful than one that pretends they are settled.

### The honest limits of the proof

- Every "live" verdict in the audits was code-read only. No live click-through was performed by the auditors. A code read is unproven until a gesture changes visible state. The author's own tap is the test.
- The compliance audit's passing grades for the pop-out, the drag ghost, the autosave, and the row settling are code-mechanism passes, not gesture-proven passes.
- The token numbers in this manual are counted in rounds, not in tokens. No token meter was visible, so no token number is invented. If a meter becomes visible, the analysis should be re-run against real numbers.

---

## 5. The library — store knowledge in the library

The one goal: store knowledge in the library.

The library is what makes the speed possible. An AI that takes a library can learn at a speed that was formerly unheard of — a whole editor, rebuilt from the ground up in a day, because the AI learned from the library instead of guessing. Without the library, the AI guesses and rewrites. With it, the AI takes the whole library at once and builds it right.

### What the library is

Three things, kept separate:

- **Studies.** Short written records, one per topic, kept separate and never merged. This project's library holds 30 studies: art and design studies, then the method studies — how the pool leans, pop-outs that stay live, drags that don't lose the box, the graph engine's hard edges, saving state, all the code failures and successes, vector art for the tools, token usage, and one standalone study on the practical applications of fashion in cosplay. Each study ends with rules and a test for each rule.
- **The failure log.** Every failure, named, dated, and turned into a rule. The log is the library's memory of what not to do twice.
- **The reference library.** For image work: the style lives in reference images, not in words. A generation attaches the reference and the prompt carries only the new subject.

### How the reference library works — the measured version

Before the library, every image prompt restated the whole style in words — the palette, the finish, the framing — about 18 words of style on top of the subject, every single time. And words are a guess: the model interprets a description its own way, so a generation could come back wrong and have to be redone. A redo costs a whole second generation. That is where the real cost went.

With the library, the style lives in the reference image. The call attaches the image and the prompt carries only the new subject, 4 to 9 words. The model sees the palette, the finish, and the framing instead of guessing them.

Measured, from the library's own index:

- A stage image: about 37 words of prompt before, about 9 words plus one reference image after.
- A background image: 47 words before, 4 words plus one reference image after.
- The bigger saving is the redo: one failed generation costs a full second prompt and a full second image. The reference image is what stops the redo.

The honest limit: the index itself is about 1,200 words, so reading the whole library costs more than one long prompt. The saving comes from reuse — read once, then every generation after it is short — and from fewer redos. One image alone does not pay for the library; the second one starts to, and the tenth has paid for it many times over.

The library compounds: every approved new image joins it, and the next generation gets cheaper. Every study, every log entry, every reference — the same rule. Learn from every encounter, and the turnaround gets faster each time.

### The token rules — twelve, highest leverage first

Tokens are spent in rounds, not in words. Every time a builder re-reads the file and re-verifies it, that is a round, and a round is the unit that costs. The day's record: about 26 build rounds, 5 of them misreads, 2 full audit passes, 0 re-decisions.

1. **Read back the FOR before building.** Say back in plain words what the thing is FOR, not what it does, and wait for the tap. Saves the misread rounds — 5 in the day. A read-back costs one short message; a misread costs a full build round plus a correction round.
2. **Spec-first for anything with more than one moving part.** Write the spec first — what it is for, the parts, the rules, what done looks like — get the tap on the spec, then build once. A build that starts from a frozen spec does not drift mid-build.
3. **One build round per change; queue, never stack.** Two builders on one file means one of them builds on a stale copy.
4. **Batch fixes into one repair round.** Audit finds everything; one round fixes everything. Never send a builder to fix one failure when twelve more are known.
5. **Verify only what changed, plus one invariant sweep.** A verification that re-reads the whole file after a one-line change costs as much as the build. Verify the changed behaviour with a live gesture, and sweep the invariants that could have broken — nothing more.
6. **Small verifiable rounds.** One small round that can be checked beats a large batch that has to be unpicked.
7. **Study-first for new areas, not new code first.** One research round before building in unfamiliar territory. Study first, build once.
8. **Batch the taps and the questions.** One tap at a time is the rule for decisions — but independent taps go in one message, and questions go in one message too. A question asked three turns apart costs three turns of context.
9. **Save every decision the moment it is made.** Every decision that lives only in chat is a decision that will have to be re-made after the next summary.
10. **Keep topics in their own chats.** A topic that lives in the wrong chat drags its whole context with it, and the context is what costs.
11. **Fan out only for genuinely parallel work.** Four agents reading one file is four times the reading. Parallel means different places, not the same source four times.
12. **Keep the failure log current.** The log exists so a failure is hit once. A failure you cannot name is a failure you will hit twice — and hitting it twice is two rounds.

Measure with proxies, counted per session: build rounds, misread rounds, re-read rounds, re-decisions. A good session is misread rounds 0, re-read rounds 1 (the final sweep only), re-decisions 0. A weekly check: look at the week's rounds the same way, and ask whether the misread count is falling.

Her standard, which sits above all twelve: "write so tokens are used most efficiently, as few errors as possible; both of us will miss one or two things, and that's fine — the point is not burning tokens needlessly."

What NOT to do: do not re-run a full audit after every small change. Do not stack edits on the same file. Do not let a coordinator fan out to re-read the same file. Do not build from a sketch or a direction without a read-back. Do not save a decision "later". Do not present a summary as verification — a passing check is not a live gesture, and a live gesture is what closes an item.

### The proposal — fifteen checks before committing to a build

Before committing to a build, write a proposal. One proposal per idea. The verdict goes at the bottom, in one line, with the reason. The fifteen checks, in plain words:

1. **The idea, in plain words.** What it is. One or two sentences, no jargon.
2. **What it is FOR.** Not what it does — what it is for. The "for" version cannot be misread.
3. **Who it is for.** The audience, in plain words. One audience per proposal — if there are two, write two proposals.
4. **The problem.** What breaks today without it? What does the person do now, and what does it cost them?
5. **The edge.** What makes it better than what is already out there? Name the edge in one line.
6. **Does it fit the fight?** Local-first, own your machine, no rent, never a subscription. If the idea needs the cloud to own the model and the user to rent it, it fails this check.
7. **The business model.** One-time purchase, never rent. What is the price, and when does charging start?
8. **The downside number.** How much is out if it does not work — money and time — before any spend. Give the honest exposure first, then wait for the tap. Never let enthusiasm skip this step.
9. **Test before money.** What test proves it before anything is committed? Run the test the way it was named — both options, separately, against the hardest case — before asking anyone to commit anything.
10. **Preview-first.** Can it be worked out in a preview before building it for real? Never build the real thing then tear it apart because it was not previewed first.
11. **Study-first.** What is the study — the spec? The spec is the study. Write it before the build, test-first where the build can fail.
12. **Does it run on the baseline?** Name one real machine as the baseline — the weakest machine the program must run well on — and test on it. In our project the baseline is a machine with 8 GB of video memory, and the author is that baseline.
13. **Does it fit the standing method?** HTML face with a Rust shell, the same language to the same language, no browser in the sandwich. If it needs a browser in the sandwich, it does not fit.
14. **What does "done" look like?** The program is finished: the done-list is done, everything ships working, no placeholders, and the author is happy to charge. Write the done-list before starting.
15. **The 80/20 check.** 80 percent chasing meaning, 20 percent work. Does this idea chase meaning, or is it just work?

Verdict: build it, park it, or kill it — one line, with the reason in one line.

---

## 6. How to use it on your own project — a starting sequence

1. **Write your one-goal line.** Ours is: store knowledge in the library. Yours can be different. Write it in one sentence, and let everything else serve it.
2. **Write the proposal.** Fifteen checks, one page, verdict at the bottom. If the verdict is "park it" or "kill it", that is a success — the proposal did its job before any money or time was spent.
3. **Study first.** One study per new area. Read what already exists, write the rules down with a test for each rule, and keep the studies separate — never merged into one mush.
4. **Read back the FOR.** Say the plan back in plain words, what it is for, and wait for the tap. If you are both the director and the builder, write the read-back down and read it back to yourself before building — the gap you spot is the question you would have paid a round to learn.
5. **Preview.** High quality, fast to make, cheap to run. Nice, not final. Tap it. If it proves the shape, it passes.
6. **Build one round.** One build round per change. Queue the next change behind it.
7. **Audit with the checklist.** V first, then COS G, then the rest, then tokens. Write down every failure the audit finds.
8. **Repair in one round.** Batch the fixes. One round, every known failure.
9. **Log every failure.** Who, what, when, where, why, how. The log is the library's memory. A failure you cannot name is a failure you will hit twice.
10. **Measure the rounds.** Count build rounds, misread rounds, re-read rounds, re-decisions, per session. Ask weekly whether the misread count is falling.
11. **Grow the library.** Every study, every log entry, every reference image joins it. The library compounds, and the next build gets cheaper. Learn from every encounter, and the turnaround gets faster each time.

---

## 7. Decisions

- **License.** Creative Commons Attribution (CC BY 4.0) — a manual is text, and attribution lets anyone share and adapt it while crediting the author.
- **Where it posts.** Here, in the editor's repository, as TEACHING-RAILS.md — the work and the method live together, and the program is in the same repo the manual points at.
- **Author.** Elaina (Scarlet1987 on GitHub) — the work is already public under that handle and the manual quotes her words as hers.
- **What the manual leaves out.** The full 41-entry failure log, the full 126-rule compliance table, and the 30 studies are not reproduced here. They live with the project, and this manual points at them rather than carrying them.

---

## Sources for the numbers in this manual

Every number above comes from the working record. The record itself is the project; the manual points at it.

- Face one file, 240,509 bytes, installed version — the project's build manifest and the install record, 2026-11-29. The live preview has since grown with the Log tab (measured 256,331 bytes at drafting time); the manual's number is the installed version.
- Installed program about 9 MB — the install record, 2026-11-29 (installed binary 9,352,760 bytes).
- Engine 20 tests, linter clean, zero crash paths in non-test code, end-to-end output byte-identical to the stored fixture — the COS G pass notes, 2026-11-29.
- Compliance audit 126 rules, 46 passing, 72 failing, 5 unproven, 3 open decisions — the study-compliance audit, 2026-11-29.
- Failure log 41 entries, 41 fixed — the failure log, 2026-11-29.
- About 26 build rounds in the day, 5 misread, one repair round fixing 13 of 17 — the token-usage analysis, 2026-11-29.
- Reference library 9 images; background 47 words to 4; stage about 37 words to about 9; style block 18 words; index about 1,200 words — the reference library index, 2026-11-29.
- Dave Plummer, 107-page spec, about four hours to the first scaffold, six weeks refining — the token-usage analysis and Study 27, 2026-11-29.
- Recap cap 0–700 tokens, default window 16,384 tokens, normal turn about 2,400 tokens, one token about 0.75 words — the Programming Bible, Part 5 (Token and Turn Economics).
- 75 frames per second, 256 shades per colour channel, 2K tables 2048 texels — the Programming Bible, Part 6 (The Falloff Point).
- 30 studies — the combined studies file, 2026-11-29.
- The quoted words are the author's own, from the Bible, the studies, and the token analysis, all dated 2026-11-29.
