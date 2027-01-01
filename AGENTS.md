# Repository Guidelines

## Git Workflow

- Use English branch names with appropriate prefixes (`feat/`, `fix/`, `refactor/`, `docs/`, etc.).
- If a branch has no commits since diverging from `main` and its name does not match the task, rename it.
- Never rename a branch after it has any commits since diverging from `main`.
- Run relevant checks and review the diff before committing.
- Split work into separate commits when it contains distinct logical changes that can be reviewed independently.
- Commit only task-related changes using English Conventional Commits.
- For every task that modifies the repository, push the task branch before marking the task complete. No additional approval is required.
- Check for pull requests in all states for the current branch using `gh pr list --head <branch> --state all` before creating one.
- Never create a new pull request if the current branch has an open pull request or a pull request closed without merging.
- If the check succeeds and finds no such pull requests, open one using `gh pr create` before marking the task complete. Previously merged pull requests do not block creation.

## Git Restrictions

Unless explicitly instructed, never:

- Modify `main`.
- Merge pull requests.
- Push branches other than the task branch.
- Rewrite Git history.

Use only `gh pr create` to open pull requests.
