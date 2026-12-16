# Language policy

Date: 2026-12-16.

Action: `N0.A4`.

## Rule

All repository files must be written in international English.

Chat output remains in Brazilian Portuguese.

This rule applies to:

- Markdown documentation;
- Rust source code;
- tests;
- configuration files;
- commit messages;
- release notes, when created;
- comments, identifiers and user-facing documentation.

Proper nouns, product names, hardware names, citation titles and license files
remain unchanged. When a legal or source term must be quoted exactly, quote it
exactly and write the surrounding explanation in English.

## Reasons

- The project starts greenfield and should not depend on a single local language.
- Contributors and users can audit behavior without translation.
- Clean-room provenance and legal records stay readable by a wider audience.
- The repository already uses English commit messages.

## Scope of `N0.A4`

The migration is executed in this action before new implementation work
continues. The action covers documents and future files, not the Git history.

## Exceptions

- Existing Git history remains unchanged.
- Third-party texts keep their own language.
- Legal terms in `LICENSE-*`, `NOTICE` and license documentation keep exactly
  what their licenses require.

## Validation

Before closing `N0.A4`, the repository is checked for common Portuguese
markers in tracked files. The check is advisory: it must confirm that no
author-facing prose remains in Portuguese.
</content>