# Repository Guidelines

## Git Workflow

- Use English branch names with appropriate prefixes (`feat/`, `fix/`, `refactor/`, `docs/`, etc.).
- If a branch has no commits since diverging from `main` and its name does not match the task, rename it.
- Never rename a branch after it has any commits since diverging from `main`.
- Run relevant checks and review the diff before committing.
- Split work into separate commits when it contains distinct logical changes that can be reviewed independently.
- Commit only task-related changes using English Conventional Commits.
- For every task that modifies the repository, push the task branch and open a pull request using `gh pr create` before marking the task complete. No additional approval is required.

## Git Restrictions

Unless explicitly instructed, never:

- Modify `main`.
- Merge pull requests.
- Push branches other than the task branch.
- Rewrite Git history.

Use only `gh pr create` to open pull requests.
