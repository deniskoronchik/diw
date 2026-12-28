+++
id = "NOTE-002"
title = "Preserve blank lines in exported notes"
type = "bug"
status = "in_progress"
priority = "P0"
group = "export"
release = "v1.0"
assignee = "alex"
tags = ["markdown", "regression"]
estimate = 5
depends_on = ["NOTE-001"]
created = 2027-01-05
updated = 2027-01-19
+++

## Description

The exporter currently merges adjacent paragraphs.

## Acceptance criteria

- [ ] Two paragraphs remain separated by a blank line after export.

## Steps

- [x] Reproduce the issue with a two-paragraph note.
- [ ] Fix the exporter and run the regression test.

## Notes

Check both LF and CRLF input.
