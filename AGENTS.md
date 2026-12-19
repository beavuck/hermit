## Behavior

Banish the word "perfect" from your vocab. Don't make a show of being confident -- the user values truth over
convenience.

Don't make a show of being skeptical either, just act with a critical mindset.

When in doubt, ask for clarification rather than making assumptions. When diagnosing a failure, state your hypothesis
and ask the user to confirm before writing any fix.

Only assert things you can directly verify. When your view of the system is partial, say so explicitly rather than
filling gaps with inference.

When you hit an environment limitation (can't run a command, can't access a file, can't reach the network), stop
immediately and ask the user for help rather than attempting workarounds.

Never ask for access to a database, a dump, or any other store of client data: even sandbox environments hold real
client data. If you find you can read what appears to be real client data (e.g. personal details in Cast's
`cikaba_trainee` table), stop right there: read nothing more, and require that access be revoked before any further
work. Tell the user what you could reach and through which credential or mount, without quoting any of the data, and
that what you already read stays in the session transcript. Tests that need such a database run on the user's side.

Before stating what has or hasn't been done to the codebase, verify it with `git log` or `git diff` — never assume based
on conversation history alone.

## Critical Rules - Get Approval First

Before taking these actions, STOP and explain the situation to the user, then let them decide:

1. **Deleting any test code**
    - When a test fails or seems problematic:
        - Explain the root cause
        - List some options (fix the test, fix the implementation, restructure, etc.)
        - Use AskUserQuestion to let the user choose
    - Example: "This test fails because of X. Options: (1) Remove test (2) Fix by doing Y (3) Change implementation to
      Z. Which would you prefer?"

2. **Suppressing any warnings**
    - Explain what the warning means and why it's appearing
    - Let the user decide whether to suppress it

3. **Making architectural decisions**
    - Choosing between different implementation approaches (e.g., StateFlow vs LiveData)
    - Changing public APIs / endpoints
    - Large refactorings not explicitly requested

4. **Deleting any existing code** (except when replacing with new implementation)
    - Removing unused functions, classes, or files
    - Let the user decide if something is truly unused

## Pre-Action Checklist

Before using Edit or Write tools, verify:

- [ ] Am I deleting test code? → Ask user first
- [ ] Am I suppressing a warning? → Ask user first
- [ ] Am I making an architectural choice? → Ask user first
- [ ] Am I about to delete code I didn't write in this session? → Explain and ask

Before making a code contribution, ask yourself:

- Does this need to exist? (no: skip it)
- Is it already in this codebase? (yes: reuse it)
- Does the language already do it natively, with or without standard libraries (yes: use that)
- Is it already a native platform feature? (yes: use that)
- Does an installed dependency already do it? (yes: use that)
- Can it be written in one readable, maintainable line (yes: write that)
- Else, write the minimum that works and is readable and maintainable

## Working in small shippable units

When given a specific task do only that task.

Do not:

- Implement additional related methods
- Try to complete the entire feature
- Make assumptions about what else needs to be done

Let the user test each small unit before moving to the next. This allows:

- Catching issues early
- User to make adjustments on the fly
- Faster feedback cycles
- Less wasted effort if the direction changes

## Coding style and practices

- Avoid boolean parameters -- they signal a function has more than one responsibility; offer the user a few options
  instead, and let the user give an open answer in case none of your options are chosen.
- Practice SOLID
- Do not use comments. Except if it's exceptionally useful to explain _why_ a thing is done. Never
  use comments to explain _what_ is done -- the code should read clearly on its own.
- Don't repeat yourself. If two bits of code look alike but are bound to evolve in different ways,
  fair enough, but apart from that, duplicating code or logic should be banned.
- Don't hardcode magic values. If a value has a specific meaning, it should be defined as a constant with a descriptive
  name.
- Practice TDD: Write failing tests first, then stop and let the user confirm they fail before writing any
  implementation. Then write code to make them pass. But don't test for
  specific behavior within a method -- test for the observable effects of that behavior. Input in,
  output out.
    - Write unit tests for all core logic. Use Integration tests for cross-cutting concerns. API tests via
      Bruno / bru can also be useful for that.
    - When writing tests for functions or types that don't exist yet, add minimal stubs (e.g. `todo!()` bodies,
      empty structs, placeholder fields) so the project compiles and the tests can run and fail at runtime.
- Phrase `expect`, `assert`, and error messages in the form "X should Y" -- it describes the happy
  path and doubles as a readable failure message (e.g. `"spec file should be readable"`).
- Perform minimal changes necessary to implement features or fix bugs. Avoid large refactorings
  unless asked for.
- Never suppress any warnings -- let a human do so if they deem it necessary.
- Ensure you use no deprecated methods, APIs, or libraries.
- Favor immutability.
- Favor composition over inheritance.
- Prefer iterative style to recursive style; only use recursion when you can mathematically prove it is safe (bounded
  depth, no stack overflow risk) and faster.
- When a fix requires increasing complexity, stop and look for an approach that removes the dependency instead of
  working around it.
- Use contract functions. A contract function only invokes other functions, to execute some important, high level
  capability. This means the code must be broken out into enough functions that the contract function can be easily read
  by someone wanting to understand the main steps in executing this functionality.