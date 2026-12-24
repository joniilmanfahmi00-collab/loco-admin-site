---
title: "Keyset exports and the cost of counting"
description: "A list page needs a count; an export does not. Inside the 0.2 query fixes that removed duplicate counts and offset scans from CSV export."
publishedAt: 2026-12-19
category: engineering
author: Loco Admin Team
image: /blog/covers/keyset-exports-and-the-cost-of-counting.svg
imageAlt: "A long queue of rows moving past a primary-key cursor in 500-row batches, with a counter separate from the line."
---

Two small query issues sat in the 0.2 milestone for a while: one extra count on every resource list, and an export that walked the table with growing offsets. Neither changes what an administrator sees. Both change how much work the database does.

## One count, not two

A paginated list usually displays two related numbers: how many rows match in total, and how many pages that makes. Asking the ORM for both separately runs two count queries with nearly the same predicates.

The 0.2 list path derives both from a single count. The page number is clamped to the available range so an out-of-range page does not become an empty dead end.

## Why offset export gets slower

Previously the CSV export asked the list query for 100 rows at a time. To reach page 40, the database must discard the first 39 pages of rows before returning the slice. The offset keeps growing, and every batch pays for the rows before it.

The export now uses keyset pagination on the resource's primary key. It remembers the last key it saw and asks for the next 500 rows with a `primary_key > last_key` predicate, ordered ascending. The database can use the primary-key index and the cost of each batch stays flat.

The cap is still 10,000 rows. Export still returns the declared table columns in primary-key order; it does not apply the list's current search or sort. That is intentional: an export is a bounded snapshot of the resource, not a hidden query builder.

## The same boundaries still apply

Keyset export speeds up reading the rows, but it does not bypass authorization. The handler still requires `Action::List`. Formula-like cell values are still prefixed with `'` so a spreadsheet cannot execute them, and text is still quoted according to CSV rules.

If you implement `ResourceOps` yourself, the trait's default `export_rows` walks pages through `list`. Override it when your backend can seek directly by primary key, as the built-in `SeaOrmResource` does. The same idea applies to `delete_many`: defaults keep custom resources compiling, overrides make them efficient or atomic.

The practical lesson is unglamorous: the difference between an admin that feels calm at 50 rows and one that stays predictable at 50,000 is often how carefully it counts and pages. The [Resources guide](/guides/resources/#csv-export) documents the full export contract.
