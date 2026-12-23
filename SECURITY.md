# Security

## Reporting a problem

Please don't open a public issue for a security problem. Report it privately on
[GitHub](https://github.com/alexxe1/cbit/security/advisories/new) instead, in English or Spanish.
Only the maintainer sees it.

Include the cbit version, the system, and the steps to reproduce it. You'll get an answer as soon as
possible. Once it's fixed and released, the report can be made public, with credit to you if you
want.

## What counts

- **Exam mode:** a way to get out of the exam project, keep other programs open without them being
  closed or logged, read or change the exam log without the passphrase, or change a delivery
  without it showing when grading.
- **Updates:** a way to make cbit install an update that wasn't signed with the project's key.
- **Files:** a project, `.zip` or Code::Blocks file that makes cbit write outside the folder it
  should, or run something when opened.

Exam mode's known limits are described in the
[teacher guide](docs/exam-mode.es.md#anexo-d-alcance-y-límites) (in Spanish): for example, it
can't stop a student's own program from reading files elsewhere on the computer. A report about
one of those is still welcome if you've found a way to close it.

## Supported versions

Only the latest release gets security fixes.
